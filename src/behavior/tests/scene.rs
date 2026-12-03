//! The scene handed to the animator, reactions, and the jelly's footprint.

use glam::Vec2;

use super::*;
use crate::behavior::Side;
use crate::behavior::doing::Stroll;
use crate::creature::Reaction;
use crate::creature::scene::{ClingSide, SceneActivity};

#[test]
fn the_scene_puts_the_origin_between_the_feet() {
    let c = Creature::new(100.0, Footprint::jelly(1.0), &Temperament::JELLY, 1);
    let scene = c.scene(Attention::default());
    assert_eq!(scene.position, Vec2::new(100.0 + 90.0, 0.0));
    assert_eq!(scene.size, 1.0);
    assert_eq!(scene.activity, SceneActivity::Idle);
    assert_eq!(scene.facing, 1.0);
    assert_eq!(scene.roll, 0.0, "the motion engine spins it itself");
}

#[test]
fn the_scene_counts_time_in_an_activity_and_moves() {
    let world = room();
    let mut c = jelly(100.0);
    c.go(Doing::Stroll(Stroll::to(900.0)));
    run(&mut c, &world, 1.0);
    let scene = c.scene(Attention::default());
    assert_eq!(scene.activity, SceneActivity::Walking);
    assert!(
        (scene.activity_time - 1.0).abs() < 0.05,
        "{}",
        scene.activity_time
    );
    let pace = (Temperament::JELLY.stroll_speed * 150.0) as f32;
    assert!((scene.velocity.x - pace).abs() < 1e-3, "{}", scene.velocity);
    assert_eq!(scene.tick, 30);
    c.lift();
    run(&mut c, &world, TICK);
    let scene = c.scene(Attention::default());
    assert_eq!(scene.activity, SceneActivity::Held);
    assert_eq!(scene.activity_time, 0.0);
    assert!(scene.held.unwrap().kicking);
}

#[test]
fn facing_turns_over_its_turn_time() {
    let world = room();
    let mut c = jelly(100.0);
    c.body.side = Side::Left;
    c.tick(0.1, &world, Attention::default());
    let halfway = c.scene(Attention::default()).facing;
    let expected = 1.0 - 0.1 * 2.0 / Temperament::JELLY.turn;
    assert!((f64::from(halfway) - expected).abs() < 1e-6, "{halfway}");
    run(&mut c, &world, 0.2);
    assert_eq!(c.scene(Attention::default()).facing, -1.0);
}

#[test]
fn a_held_jelly_swings_as_an_angle() {
    let world = room();
    let mut c = jelly(400.0);
    c.lift();
    for step in 0..10 {
        c.carry_to(400.0 + step as f64 * 20.0, 300.0);
        c.tick(TICK, &world, Attention::default());
    }
    let held = c.scene(Attention::default()).held.unwrap();
    // Carried right, its feet trail left: a clockwise swing, negative.
    assert!(held.swing < 0.0, "{}", held.swing);
    assert!(held.swing > -std::f32::consts::FRAC_PI_2);
}

#[test]
fn clinging_tells_which_edge() {
    let world = room();
    let mut c = jelly(500.0);
    throw(&mut c, &world, DVec2::new(world.right - 30.0, 300.0), 4);
    run(&mut c, &world, 0.2);
    let cling = c
        .scene(Attention::default())
        .cling
        .expect("clings to the right edge");
    assert_eq!(cling.side, ClingSide::Right);
}

#[test]
fn reactions_reach_the_scene_and_modes_the_mood() {
    let world = room();
    let mut c = jelly(100.0);
    c.react(Reaction::Done);
    c.react(Reaction::Dance { bpm: 128 });
    c.tick(TICK, &world, Attention::default());
    let scene = c.scene(Attention {
        working: true,
        waiting: true,
        panel_open: true,
        night: true,
    });
    assert_eq!(scene.reaction.unwrap().reaction, Reaction::Done);
    assert_eq!(scene.mood.music_bpm, Some(128.0));
    assert!(scene.mood.night);
    assert!(scene.mood.thinking && scene.mood.waiting && scene.mood.panel_open);
    assert!(!scene.mood.background_busy);
    assert_eq!(scene.mood.talking, None);
}

#[test]
fn the_pointer_near_ends_a_droop() {
    let world = room();
    let mut c = jelly(100.0);
    c.react(Reaction::Failed);
    run(&mut c, &world, 2.0);
    assert_eq!(
        c.scene(Attention::default()).reaction.unwrap().reaction,
        Reaction::Failed
    );
    let origin = c.body.origin();
    c.see_pointer(Some(origin + DVec2::new(40.0, 20.0)));
    run(&mut c, &world, TICK);
    assert_eq!(c.scene(Attention::default()).reaction, None);
    // The scene has the pointer, from the origin.
    assert_eq!(
        c.scene(Attention::default()).pointer,
        Some(Vec2::new(40.0, 20.0))
    );
}

#[test]
fn the_jelly_meets_the_walls_with_its_body_not_its_window() {
    let fp = Footprint::jelly(1.0);
    let world = World::for_area(0.0, 1000.0, 800.0, &fp);
    assert!(
        (world.left + fp.body.x).abs() < 1.0,
        "body at the left edge"
    );
    assert!((world.right + fp.body.right() - 1000.0).abs() < 1.0);
}

#[test]
fn a_bigger_jelly_puts_its_dish_farther_out() {
    let mut small = Creature::new(400.0, Footprint::jelly(1.0), &Temperament::JELLY, 1);
    let mut big = Creature::new(400.0, Footprint::jelly(2.0), &Temperament::JELLY, 1);
    for c in [&mut small, &mut big] {
        let world = World::for_area(0.0, 2000.0, 800.0, &c.body.footprint);
        assert!(c.serve_dish(&world));
    }
    let away = |c: &Creature| (c.props()[0].x - c.body.middle()).abs();
    assert!(away(&big) > 1.9 * away(&small));
}
