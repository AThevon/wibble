//! Lifted, carried, let go, thrown: the flight, the walls, the floor.

use super::*;
use crate::behavior::Openings;
use crate::behavior::flight::Airborne;
use crate::creature::scene::SceneActivity;

/// In the air at `at`, going `vel` (points per second).
fn flying(at: DVec2, vel: DVec2) -> Creature {
    let mut c = jelly(at.x);
    c.body.pos = at;
    c.last_pos = at;
    c.body.vel = vel;
    c.go(Doing::Airborne(Airborne::drop()));
    c
}

#[test]
fn lifted_then_dropped_it_falls_to_the_floor_and_rests() {
    let world = room();
    let mut c = jelly(400.0);
    c.lift();
    assert!(c.is_carried());
    c.carry_to(420.0, 300.0);
    run(&mut c, &world, 0.5);
    let scene = c.scene(Attention::default());
    assert_eq!(scene.activity, SceneActivity::Held);
    assert!(scene.held.is_some());
    c.let_go();
    assert!(!c.is_carried());
    assert_eq!(c.activity(), SceneActivity::Falling);
    let mut fell = false;
    for _ in 0..90 {
        c.tick(TICK, &world, Attention::default());
        fell |= c.scene(Attention::default()).velocity.y < -100.0;
        if c.activity() != SceneActivity::Falling {
            break;
        }
    }
    assert!(fell);
    assert!((c.position().x - 420.0).abs() < 0.5, "{}", c.position());
    assert_eq!(c.position().y, 0.0);
    assert_eq!(c.activity(), SceneActivity::Idle);
}

#[test]
fn a_carry_keeps_inside_the_closed_walls_and_ceiling() {
    let world = room();
    let mut c = jelly(400.0);
    c.tick(TICK, &world, Attention::default());
    c.lift();
    c.carry_to(world.right + 500.0, world.top + 500.0);
    assert_eq!(c.position(), DVec2::new(world.right, world.top));
    c.carry_to(world.left - 500.0, -40.0);
    assert_eq!(c.position(), DVec2::new(world.left, 0.0));
}

#[test]
fn a_throw_is_capped() {
    let world = World::for_area(0.0, 100_000.0, 800.0, &Footprint::jelly(1.0));
    let mut c = jelly(400.0);
    // 600 points a tick: 18 000 points a second, 120 m/s.
    throw(&mut c, &world, DVec2::new(400.0 + 600.0 * 12.0, 300.0), 12);
    let cap = Temperament::JELLY.throw_cap * 150.0;
    assert!(c.body.vel.length() <= cap + 1e-6, "{}", c.body.vel);
    assert!(c.body.vel.length() > 0.9 * cap, "{}", c.body.vel);
    assert!(c.facing() > 0.0 || c.body.side == crate::behavior::Side::Right);
}

#[test]
fn a_closed_wall_sends_it_back() {
    let world = room();
    // Low and slow: no hanging on, a bounce.
    let mut c = flying(DVec2::new(world.right - 4.0, 20.0), DVec2::new(200.0, 0.0));
    c.tick(TICK, &world, Attention::default());
    let vx = c.body.vel.x;
    let expected = -200.0 * Temperament::JELLY.rebound;
    assert!((vx - expected).abs() < 1e-6, "{vx}");
    // It touched the wall 4 points on, and came back for the rest of the tick.
    let back = expected * (TICK - 4.0 / 200.0);
    assert!((c.position().x - (world.right + back)).abs() < 1e-6);
    run(&mut c, &world, 1.0);
    assert!(c.position().x < world.right);
    assert_eq!(c.activity(), SceneActivity::Idle);
}

#[test]
fn an_open_side_lets_it_through() {
    let world = room().with_openings(Openings {
        right: true,
        ..Openings::default()
    });
    let mut c = flying(DVec2::new(world.right - 4.0, 30.0), DVec2::new(2000.0, 0.0));
    c.tick(TICK, &world, Attention::default());
    assert!(c.position().x > world.right, "{}", c.position());
    assert!(c.body.vel.x > 0.0);
    assert_eq!(c.activity(), SceneActivity::Falling);
}

#[test]
fn a_closed_ceiling_stops_the_climb() {
    let world = room();
    let mut c = flying(DVec2::new(400.0, world.top - 3.0), DVec2::new(0.0, 200.0));
    c.tick(TICK, &world, Attention::default());
    // It touched the ceiling inside the tick and falls from there.
    assert!(c.position().y <= world.top);
    assert!(c.position().y > world.top - 1.0, "{}", c.position());
    assert!(c.body.vel.y < 0.0);
    assert_eq!(c.activity(), SceneActivity::Falling);
}

#[test]
fn a_new_floor_keeps_it_where_it_is_on_screen() {
    let world = room();
    let mut c = jelly(400.0);
    c.lift();
    c.carry_to(400.0, 300.0);
    c.tick(TICK, &world, Attention::default());
    // The floor rises by 100: the same spot on screen is 100 lower above it.
    c.shift_ground(100.0);
    assert_eq!(c.position().y, 200.0);
    c.tick(TICK, &world, Attention::default());
    let speed = c.scene(Attention::default()).velocity;
    assert!(speed.length() < 1e-3, "no jump in speed: {speed}");
    // On the floor when it drops away under it, it falls to the new one.
    let mut c = jelly(400.0);
    c.shift_ground(-150.0);
    c.tick(TICK, &world, Attention::default());
    assert_eq!(c.activity(), SceneActivity::Falling);
    run(&mut c, &world, 2.0);
    assert_eq!(c.position().y, 0.0);
}

#[test]
fn a_bigger_jelly_resized_keeps_its_middle() {
    let mut c = jelly(400.0);
    let middle = c.body.middle();
    c.resize(Footprint::jelly(2.0));
    assert!((c.body.middle() - middle).abs() < 1e-9);
    assert_eq!(c.footprint().size, 2.0);
}

#[test]
fn a_hard_landing_rests_long_enough_to_play_out() {
    let world = room();
    let t = Temperament::JELLY;
    // From the landing speed (m/s at 150 points a meter), the rest after it.
    let rest_after = |speed: f64| {
        let mut c = flying(DVec2::new(400.0, 1.0), DVec2::new(0.0, -speed * 150.0));
        while c.activity() == SceneActivity::Falling {
            c.tick(TICK, &world, Attention::default());
        }
        match c.doing {
            Doing::Rest(rest) => rest.left,
            _ => panic!("it rests after landing"),
        }
    };
    let soft = rest_after(3.0);
    assert!(
        (t.land_rest.0 - TICK..=t.land_rest.1).contains(&soft),
        "{soft}"
    );
    let hard = rest_after(8.0);
    assert!(
        (t.hard_land_rest.0 - TICK..=t.hard_land_rest.1).contains(&hard),
        "{hard}"
    );
}

/// A swap of kinds waits for it to stand on the floor: not carried, not
/// falling, back on its feet once it has landed.
#[test]
fn it_is_on_the_floor_only_once_it_has_landed() {
    let world = room();
    let mut c = jelly(400.0);
    assert!(c.is_on_floor());
    c.lift();
    c.carry_to(420.0, 300.0);
    assert!(!c.is_on_floor());
    c.let_go();
    assert!(!c.is_on_floor(), "falling");
    for _ in 0..90 {
        c.tick(TICK, &world, Attention::default());
        if c.activity() != SceneActivity::Falling {
            break;
        }
    }
    assert!(c.is_on_floor());
}
