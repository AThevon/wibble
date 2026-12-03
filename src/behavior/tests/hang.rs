//! Hanging on the screen's edges after a hard throw.

use super::*;
use crate::behavior::flight::Airborne;
use crate::behavior::hang::{Edge, Exit, Hang};
use crate::creature::scene::{ClingSide, SceneActivity};

fn flying(at: DVec2, vel: DVec2) -> Creature {
    let mut c = jelly(at.x);
    c.body.pos = at;
    c.last_pos = at;
    c.body.vel = vel;
    c.go(Doing::Airborne(Airborne::drop()));
    c
}

/// Hanging on `edge` where it is, letting go by `exit`.
fn hanging(c: &mut Creature, edge: Edge, exit: Exit) {
    let Doing::Hang(mut hang) = Hang::on(c, edge) else {
        unreachable!()
    };
    hang.exit = exit;
    hang.hold = 1.0;
    c.go(Doing::Hang(hang));
}

#[test]
fn thrown_hard_at_a_wall_it_hangs_on() {
    let world = room();
    let mut c = flying(
        DVec2::new(world.right - 4.0, 300.0),
        DVec2::new(1500.0, 0.0),
    );
    c.tick(TICK, &world, Attention::default());
    let scene = c.scene(Attention::default());
    assert_eq!(scene.activity, SceneActivity::Clinging);
    assert_eq!(scene.cling.unwrap().side, ClingSide::Right);
    assert_eq!(c.position().x, world.right);
    assert!(c.facing() > 0.0, "facing the wall it holds");
    // The left one too.
    let mut c = flying(
        DVec2::new(world.left + 4.0, 300.0),
        DVec2::new(-1500.0, 0.0),
    );
    c.tick(TICK, &world, Attention::default());
    assert_eq!(
        c.scene(Attention::default()).cling.unwrap().side,
        ClingSide::Left
    );
}

#[test]
fn a_slow_throw_bounces_off_and_a_low_one_too() {
    let world = room();
    let slow = 0.9 * Temperament::JELLY.hang_speed * 150.0;
    let mut c = flying(DVec2::new(world.right - 4.0, 300.0), DVec2::new(slow, 0.0));
    c.tick(TICK, &world, Attention::default());
    assert_eq!(c.activity(), SceneActivity::Falling);
    assert!(c.body.vel.x < 0.0);
    let low = 0.5 * Temperament::JELLY.hang_height * 150.0;
    let mut c = flying(DVec2::new(world.right - 4.0, low), DVec2::new(1500.0, 0.0));
    c.tick(TICK, &world, Attention::default());
    assert_eq!(c.activity(), SceneActivity::Falling);
}

#[test]
fn a_slide_down_the_wall_ends_on_the_floor() {
    let world = room();
    let mut c = jelly(world.right);
    c.body.pos.y = 400.0;
    c.last_pos = c.body.pos;
    hanging(&mut c, Edge::Right, Exit::Slide);
    let mut fastest: f32 = 0.0;
    let mut seconds = 0.0;
    while c.activity() == SceneActivity::Clinging && seconds < 10.0 {
        c.tick(TICK, &world, Attention::default());
        seconds += TICK;
        if let Some(cling) = c.scene(Attention::default()).cling {
            fastest = fastest.max(cling.slide_speed);
            assert_eq!(c.position().x, world.right, "down the wall");
        }
    }
    assert!(fastest > 100.0, "it slid, gaining speed: {fastest}");
    assert!(fastest <= (Temperament::JELLY.slide.top * 150.0) as f32 + 1e-3);
    assert_eq!(c.position().y, 0.0);
    assert_eq!(c.activity(), SceneActivity::Idle);
}

#[test]
fn a_hop_leaves_the_wall_up_and_away() {
    let world = room();
    let mut c = jelly(world.left);
    c.body.pos.y = 300.0;
    hanging(&mut c, Edge::Left, Exit::Hop);
    run(&mut c, &world, 1.0 + TICK);
    assert_eq!(c.activity(), SceneActivity::Falling);
    assert!(c.body.vel.x > 0.0 && c.facing() > -1.0);
    run(&mut c, &world, 3.0);
    assert!(c.position().x > world.left && c.position().y == 0.0);
}

#[test]
fn the_top_edge_only_drops() {
    let world = room();
    let mut c = flying(DVec2::new(400.0, world.top - 4.0), DVec2::new(0.0, 900.0));
    c.tick(TICK, &world, Attention::default());
    let Doing::Hang(hang) = c.doing else {
        panic!("it hangs: {:?}", c.doing)
    };
    assert_eq!(hang.edge, Edge::Top);
    assert_eq!(hang.exit, Exit::Fall);
    assert_eq!(hang.cling_side(), ClingSide::Top);
    for _ in 0..200 {
        let Doing::Hang(hang) = Hang::on(&mut c, Edge::Top) else {
            unreachable!()
        };
        assert_eq!(hang.exit, Exit::Fall);
    }
    // And every exit shows up on a wall.
    let exits: Vec<Exit> = (0..300)
        .map(|_| match Hang::on(&mut c, Edge::Left) {
            Doing::Hang(h) => h.exit,
            _ => unreachable!(),
        })
        .collect();
    for exit in [Exit::Fall, Exit::Hop, Exit::Slide] {
        assert!(exits.contains(&exit), "{exit:?}");
    }
}
