//! Antics now and then, and hiding at a screen edge.

use super::*;
use crate::behavior::{
    BOTTOM_DEEP, BOTTOM_SHALLOW, FADE, LEAVE_BOTTOM, LEAVE_SIDE, Liveliness, Openings, PUSH_FOR,
    PUSH_PAST, SIDE_DEEP,
};
use crate::creature::Reaction;
use crate::creature::scene::{Antic, HideEdge, HidePhase, SceneActivity};

/// The antics played over `minutes` of its life at `lively`, in order.
fn antics_over(lively: Liveliness, minutes: f64, seed: u64, hush: Option<Reaction>) -> Vec<Antic> {
    let world = room();
    let mut c = Creature::new(400.0, Footprint::jelly(1.0), &Temperament::JELLY, seed);
    c.set_liveliness(lively);
    if let Some(hush) = hush {
        c.react(hush);
    }
    let mut played = Vec::new();
    run_with(&mut c, &world, minutes * 60.0, Attention::default(), |c| {
        if let Some(antic) = c.antic()
            && c.doing_for == 0.0
        {
            played.push(antic);
        }
    });
    played
}

#[test]
fn antics_come_now_and_then_more_when_lively() {
    let minutes = 120.0;
    let count = |lively| {
        (0..4)
            .map(|seed| antics_over(lively, minutes, seed, None).len())
            .sum::<usize>()
    };
    let (calm, lively, very) = (
        count(Liveliness::Calm),
        count(Liveliness::Lively),
        count(Liveliness::VeryLively),
    );
    assert!(calm < lively && lively < very, "{calm} {lively} {very}");
    // Rare: a few an hour when lively, never one a minute.
    let per_hour = lively as f64 / 4.0 / (minutes / 60.0);
    assert!((3.0..=40.0).contains(&per_hour), "{per_hour} an hour");
}

#[test]
fn antics_never_repeat_back_to_back_and_keep_to_calm_ones() {
    for seed in 0..4 {
        let played = antics_over(Liveliness::VeryLively, 90.0, seed, None);
        assert!(played.len() > 3, "{played:?}");
        for pair in played.windows(2) {
            assert_ne!(pair[0], pair[1], "{played:?}");
        }
        // Nobody near, no meeting: no wave, no slow blink, no watch.
        for antic in &played {
            assert!(
                !matches!(antic, Antic::Wave | Antic::SlowBlink | Antic::CheckTime),
                "{antic:?}"
            );
        }
    }
    for antic in antics_over(Liveliness::Calm, 240.0, 3, None) {
        assert!(Liveliness::Calm.allows(antic), "{antic:?}");
    }
}

#[test]
fn no_antic_during_a_call_or_a_focus() {
    for hush in [Reaction::Quiet, Reaction::Focus] {
        let played = antics_over(Liveliness::VeryLively, 60.0, 2, Some(hush));
        assert!(played.is_empty(), "{hush:?}: {played:?}");
    }
}

#[test]
fn an_antic_plays_its_length_then_it_rests() {
    let world = room();
    let mut c = jelly(400.0);
    c.play_antic(Antic::Hop);
    assert_eq!(c.antic(), Some(Antic::Hop));
    let scene = c.scene(Attention::default());
    assert_eq!(scene.activity, SceneActivity::Idle);
    assert_eq!(scene.antic, Some(Antic::Hop));
    run(&mut c, &world, Antic::Hop.seconds() - 0.1);
    assert_eq!(c.antic(), Some(Antic::Hop));
    run(&mut c, &world, 0.2);
    assert_eq!(c.antic(), None);
    assert_eq!(c.activity(), SceneActivity::Idle);
    assert_eq!(c.position().x, 400.0, "an antic plays in place");
}

#[test]
fn the_detail_view_ends_an_antic() {
    let world = room();
    let mut c = jelly(400.0);
    c.play_antic(Antic::Hum);
    let open = Attention {
        panel_open: true,
        ..Attention::default()
    };
    c.tick(TICK, &world, open);
    assert_eq!(c.antic(), None);
}

#[test]
fn it_waves_at_a_pointer_near_facing_it() {
    let world = room();
    let mut c = jelly(400.0);
    c.face(crate::behavior::Side::Right);
    c.antics.update(10_000.0);
    // Only a wave or a blink fits better than... set the pointer to its left.
    c.see_pointer(Some(DVec2::new(250.0, 100.0)));
    run(&mut c, &world, 0.1);
    let mut found = false;
    for _ in 0..200 {
        c.antics.update(10_000.0);
        if let Some(Doing::Antic(acting)) = c.offer_antic()
            && matches!(acting.antic, Antic::Wave | Antic::SlowBlink)
        {
            found = true;
            break;
        }
    }
    assert!(found);
    assert!(
        c.body.side == crate::behavior::Side::Left,
        "it faces the pointer"
    );
}

/// The jelly hidden at `edge` and settled into its peek.
fn hidden_at(edge: HideEdge, x: f64) -> (Creature, World) {
    let world = room();
    let mut c = jelly(x);
    c.tick(TICK, &world, Attention::default());
    assert!(c.hide(edge, false));
    run(&mut c, &world, LEAVE_BOTTOM.max(LEAVE_SIDE) + 0.2);
    (c, world)
}

#[test]
fn it_burrows_into_the_bottom_and_peeks_its_antenna() {
    let world = room();
    let mut c = jelly(400.0);
    c.tick(TICK, &world, Attention::default());
    assert!(c.hide(HideEdge::Bottom, false));
    assert!(c.is_hidden());
    assert_eq!(c.activity(), SceneActivity::Hiding);
    // A crouch, a hop up, then down into the floor.
    let mut highest: f64 = 0.0;
    run_with(
        &mut c,
        &world,
        LEAVE_BOTTOM + 0.1,
        Attention::default(),
        |c| {
            highest = highest.max(c.position().y);
        },
    );
    assert!(highest > 10.0, "a hop first: {highest}");
    assert_eq!(c.hiding(), Some((HideEdge::Bottom, HidePhase::Peeking)));
    let y = c.position().y;
    assert!((y + BOTTOM_DEEP * 150.0).abs() < 1.0, "{y}");
    assert_eq!(c.position().x, 400.0, "where it stood");
    let scene = c.scene(Attention::default());
    let hide = scene.hide.expect("the scene shows the hide");
    assert_eq!(
        (hide.edge, hide.phase),
        (HideEdge::Bottom, HidePhase::Peeking)
    );
    assert_eq!(c.opacity(), 1.0);
    // Its display stays the one it hides on.
    assert!(c.home_point().y > 0.0);
}

#[test]
fn the_peek_rises_when_the_pointer_comes_near_and_ducks_back() {
    let (mut c, world) = hidden_at(HideEdge::Bottom, 400.0);
    let middle = c.body.middle();
    c.see_pointer(Some(DVec2::new(middle + 40.0, 30.0)));
    run(&mut c, &world, 1.0);
    let y = c.position().y;
    assert!(y > -BOTTOM_SHALLOW * 150.0 - 6.0, "it rose to look: {y}");
    c.see_pointer(Some(DVec2::new(middle + 700.0, 500.0)));
    run(&mut c, &world, 1.0);
    let y = c.position().y;
    assert!(y < -BOTTOM_DEEP * 150.0 + 6.0, "it ducked back: {y}");
    assert!(c.is_hidden());
}

#[test]
fn it_looks_out_of_its_own_now_and_then() {
    let (mut c, world) = hidden_at(HideEdge::Bottom, 400.0);
    c.see_pointer(None);
    let mut highest = f64::MIN;
    run_with(&mut c, &world, 60.0, Attention::default(), |c| {
        highest = highest.max(c.position().y);
    });
    assert!(highest > -BOTTOM_DEEP * 150.0 + 20.0, "{highest}");
}

#[test]
fn it_comes_back_with_a_jump_and_a_ta_da() {
    let (mut c, world) = hidden_at(HideEdge::Bottom, 400.0);
    c.come_back();
    assert!(!c.is_hidden(), "on its way back");
    assert_eq!(c.hiding(), Some((HideEdge::Bottom, HidePhase::Returning)));
    let mut highest = f64::MIN;
    let mut landed_at = None;
    let mut t = 0.0;
    run_with(&mut c, &world, 3.0, Attention::default(), |c| {
        t += TICK;
        highest = highest.max(c.position().y);
        if landed_at.is_none() && c.hiding().is_none() {
            landed_at = Some(t);
        }
    });
    assert!(highest > 40.0, "it pops out over the floor: {highest}");
    let landed_at = landed_at.expect("it lands");
    assert!(landed_at < 1.6, "{landed_at}");
    assert_eq!(c.position().y, 0.0);
    // The ta-da is over by now, or nearly.
    run(&mut c, &world, Antic::Tada.seconds());
    assert_eq!(c.activity(), SceneActivity::Idle);
    assert!(c.hiding().is_none());
}

#[test]
fn it_dives_off_a_side_and_peeks_round_it_facing_in() {
    let world = room();
    let mut c = jelly(world.right);
    c.tick(TICK, &world, Attention::default());
    assert!(c.hide(HideEdge::Right, false));
    run(&mut c, &world, LEAVE_SIDE + 0.1);
    assert_eq!(c.hiding(), Some((HideEdge::Right, HidePhase::Peeking)));
    let edge = world.right + c.footprint().wall_right.x;
    let past = c.body.middle() - edge;
    assert!((past - SIDE_DEEP * 150.0).abs() < 1.0, "{past}");
    assert_eq!(c.body.side, crate::behavior::Side::Left);
    c.come_back();
    run(&mut c, &world, 2.5);
    assert!(c.hiding().is_none());
    assert!(c.position().x <= world.right && c.position().x > world.right - 400.0);
    assert_eq!(c.position().y, 0.0);
}

#[test]
fn a_side_peek_keeps_its_height() {
    let world = room();
    let mut c = jelly(world.left);
    c.go(Doing::Rest(Rest::for_secs(1000.0)));
    c.body.pos.y = 300.0;
    assert!(c.hide(HideEdge::Left, false));
    run(&mut c, &world, LEAVE_SIDE + 0.5);
    assert!((c.position().y - 300.0).abs() < 1e-6);
    let edge = world.left + c.footprint().wall_left.x;
    assert!(c.body.middle() < edge);
}

#[test]
fn dropped_pushed_past_a_closed_edge_it_hides_there() {
    let world = room();
    for (edge, at) in [
        (
            HideEdge::Right,
            DVec2::new(world.right + (PUSH_PAST + 0.1) * 150.0, 200.0),
        ),
        (
            HideEdge::Left,
            DVec2::new(world.left - (PUSH_PAST + 0.1) * 150.0, 200.0),
        ),
        (
            HideEdge::Bottom,
            DVec2::new(400.0, -(PUSH_PAST + 0.1) * 150.0),
        ),
    ] {
        let mut c = jelly(400.0);
        c.tick(TICK, &world, Attention::default());
        c.lift();
        c.carry_to(at.x, at.y);
        c.tick(TICK, &world, Attention::default());
        // Held there a moment, still.
        for _ in 0..((PUSH_FOR + 0.2) / TICK) as usize {
            c.carry_to(at.x, at.y);
            c.tick(TICK, &world, Attention::default());
        }
        c.let_go();
        assert_eq!(c.hiding().map(|h| h.0), Some(edge), "{edge:?}");
    }
}

#[test]
fn a_throw_a_short_push_an_open_side_or_the_setting_off_never_hide() {
    let world = room();
    let past = DVec2::new(world.right + (PUSH_PAST + 0.1) * 150.0, 200.0);
    let hold = |c: &mut Creature, world: &World, at: DVec2, seconds: f64| {
        c.lift();
        for _ in 0..(seconds / TICK) as usize {
            c.carry_to(at.x, at.y);
            c.tick(TICK, world, Attention::default());
        }
        c.let_go();
    };
    // Barely touched the edge.
    let mut c = jelly(400.0);
    c.tick(TICK, &world, Attention::default());
    hold(&mut c, &world, past, 0.05);
    assert!(c.hiding().is_none());
    // Thrown at it.
    let mut c = jelly(200.0);
    c.tick(TICK, &world, Attention::default());
    throw(&mut c, &world, past, 3);
    assert!(c.hiding().is_none());
    // The edge leads on to another display.
    let open = world.with_openings(Openings {
        right: true,
        ..Openings::default()
    });
    let mut c = jelly(400.0);
    c.tick(TICK, &open, Attention::default());
    hold(&mut c, &open, past, 0.5);
    assert!(c.hiding().is_none());
    // Hiding at the edges turned off.
    let mut c = jelly(400.0);
    c.set_edge_hiding(false);
    c.tick(TICK, &world, Attention::default());
    hold(&mut c, &world, past, 0.5);
    assert!(c.hiding().is_none());
}

#[test]
fn with_reduce_motion_it_fades_out_and_in_instead() {
    let world = room();
    let mut c = jelly(400.0);
    c.tick(TICK, &world, Attention::default());
    assert!(c.hide(HideEdge::Bottom, true));
    let mut lowest_opacity: f64 = 1.0;
    let mut ys = Vec::new();
    run_with(
        &mut c,
        &world,
        2.0 * FADE + 0.1,
        Attention::default(),
        |c| {
            lowest_opacity = lowest_opacity.min(c.opacity());
            ys.push(c.position().y);
        },
    );
    assert!(lowest_opacity < 0.15, "{lowest_opacity}");
    assert!(
        ys.iter()
            .all(|y| *y == 0.0 || (*y + BOTTOM_DEEP * 150.0).abs() < 1.0),
        "no motion in between: {ys:?}"
    );
    assert_eq!(c.hiding(), Some((HideEdge::Bottom, HidePhase::Peeking)));
    assert_eq!(c.opacity(), 1.0);
    c.come_back();
    run(&mut c, &world, 2.0 * FADE + 0.1);
    assert!(c.hiding().is_none());
    assert_eq!(c.position().y, 0.0);
    assert_eq!(c.opacity(), 1.0);
}

#[test]
fn picked_up_from_its_hiding_place_it_is_carried() {
    let (mut c, world) = hidden_at(HideEdge::Bottom, 400.0);
    c.lift();
    assert!(c.is_carried());
    assert!(c.hiding().is_none());
    c.carry_to(400.0, 100.0);
    c.tick(TICK, &world, Attention::default());
    assert_eq!(c.position().y, 100.0);
}

#[test]
fn a_smaller_display_keeps_the_peek_on_its_edge() {
    let (mut c, _) = hidden_at(HideEdge::Right, 900.0);
    let smaller = World::for_area(0.0, 700.0, 500.0, &Footprint::jelly(1.0));
    run(&mut c, &smaller, 0.5);
    let edge = smaller.right + c.footprint().wall_right.x;
    assert!((c.body.middle() - edge - SIDE_DEEP * 150.0).abs() < 10.0);
    let (mut c, _) = hidden_at(HideEdge::Bottom, 900.0);
    run(&mut c, &smaller, 0.5);
    assert!(c.position().x <= smaller.right);
}

#[test]
fn hiding_twice_or_carried_does_nothing() {
    let (mut c, _) = hidden_at(HideEdge::Bottom, 400.0);
    assert!(!c.hide(HideEdge::Right, false));
    let mut c = jelly(400.0);
    c.lift();
    assert!(!c.hide(HideEdge::Bottom, false));
    c.come_back();
    assert!(c.is_carried(), "nothing to come back from");
}

#[test]
fn back_during_a_call_it_skips_the_ta_da() {
    let (mut c, world) = hidden_at(HideEdge::Bottom, 400.0);
    c.react(Reaction::Quiet);
    run(&mut c, &world, 0.1);
    assert!(c.scene(Attention::default()).hide.is_some_and(|h| h.quiet));
    c.come_back();
    run(&mut c, &world, 2.0);
    assert!(c.hiding().is_none());
    assert_eq!(c.antic(), None);
}

#[test]
fn the_nearest_edge_is_a_closed_side_within_a_meter_else_the_bottom() {
    let world = room();
    assert_eq!(jelly(400.0).nearest_edge(&world), HideEdge::Bottom);
    assert_eq!(
        jelly(world.right - 50.0).nearest_edge(&world),
        HideEdge::Right
    );
    assert_eq!(
        jelly(world.left + 50.0).nearest_edge(&world),
        HideEdge::Left
    );
    let open = world.with_openings(Openings {
        right: true,
        ..Openings::default()
    });
    assert_eq!(
        jelly(world.right - 50.0).nearest_edge(&open),
        HideEdge::Bottom
    );
}

#[test]
fn the_peek_origin_follows_its_edge() {
    let world = room();
    let fp = Footprint::jelly(1.0);
    let low = crate::behavior::peek_origin(HideEdge::Bottom, &world, &fp, 0.0, 5000.0, 0.0);
    assert_eq!(low.x, world.right, "kept on the display");
    assert!((low.y + BOTTOM_DEEP * 150.0).abs() < 1e-9);
    let high = crate::behavior::peek_origin(HideEdge::Bottom, &world, &fp, 1.0, 300.0, 0.0);
    assert!((high.y + BOTTOM_SHALLOW * 150.0).abs() < 1e-9);
    let side = crate::behavior::peek_origin(HideEdge::Left, &world, &fp, 0.0, 0.0, 5000.0);
    assert_eq!(side.y, world.top, "under the top");
}
