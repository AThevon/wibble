//! The same motion at any tick rate: the app ticks 60 times a second while
//! the creature moves, 30 on Saver, 50 or 25 on some displays, and a throw
//! goes as far, a fall lands as hard, a walk gets as far at each.

use super::*;
use crate::behavior::Overhead;
use crate::behavior::doing::{Doze, Stroll};
use crate::behavior::flight::{Airborne, Launch};
use crate::creature::kind::KINDS;
use crate::creature::scene::SceneActivity;

/// Ticks a second the app may run at.
const RATES: [f64; 5] = [25.0, 30.0, 50.0, 60.0, 120.0];

/// Each kind at `x`, resting, in a room of its own size.
fn each_kind() -> impl Iterator<Item = (Creature, World)> {
    KINDS.iter().map(|kind| {
        let footprint = kind.footprint(1.0);
        let world = World::for_area(0.0, 1000.0, 800.0, &footprint);
        let mut c = Creature::new(400.0, footprint, kind.temperament, 1);
        c.go(Doing::Rest(Rest::for_secs(1000.0)));
        (c, world)
    })
}

/// Thrown from `at` going `vel` (meters, meters per second) and ticked at
/// `hz` until it is out of the air: where it landed, after how long, and
/// how long it rests there.
fn flight(mut c: Creature, world: &World, at: DVec2, vel: DVec2, hz: f64) -> (f64, f64, f64) {
    let ppm = c.body.ppm();
    let height = if at.y < 0.0 {
        world.top + at.y * ppm
    } else {
        at.y * ppm
    };
    c.body.pos = DVec2::new(world.left + at.x * ppm, height);
    c.last_pos = c.body.pos;
    c.body.vel = vel * ppm;
    c.go(Doing::Airborne(Airborne::drop()));
    let mut ticks = 0;
    while c.activity() == SceneActivity::Falling {
        c.tick(1.0 / hz, world, Attention::default());
        ticks += 1;
        assert!(ticks < 100_000, "it never lands");
    }
    let rest = match c.doing {
        Doing::Rest(rest) => rest.left,
        ref other => panic!("it rests after landing: {other:?}"),
    };
    (c.position().x, f64::from(ticks) / hz, rest)
}

/// Whether two flights ended alike: the same spot to half a point, the same
/// moment to one tick of the slower rate, the same kind of landing.
fn alike(a: (f64, f64, f64), b: (f64, f64, f64), tick: f64) -> bool {
    (a.0 - b.0).abs() < 0.5 && (a.1 - b.1).abs() <= tick + 1e-9 && (a.2 - b.2).abs() <= tick + 1e-9
}

#[test]
fn a_throw_lands_at_the_same_spot_at_any_rate() {
    // A lob, a hard low throw into the right wall (a bounce), one into the
    // left wall, one up against the ceiling from 0.3 m under it (a height
    // under 0 is one under the ceiling), and a plain drop.
    let throws = [
        (DVec2::new(1.0, 1.0), DVec2::new(1.5, 3.0)),
        (DVec2::new(4.0, 0.1), DVec2::new(14.0, 0.5)),
        (DVec2::new(1.0, 0.1), DVec2::new(-12.0, 0.5)),
        (DVec2::new(2.0, -0.3), DVec2::new(1.0, 3.4)),
        (DVec2::new(2.0, 3.0), DVec2::ZERO),
    ];
    for (at, vel) in throws {
        for (index, _) in KINDS.iter().enumerate() {
            let fly = |hz: f64| {
                let (c, world) = each_kind().nth(index).unwrap();
                flight(c, &world, at, vel, hz)
            };
            let fine = fly(960.0);
            for hz in RATES {
                let got = fly(hz);
                assert!(
                    alike(got, fine, 1.0 / hz),
                    "{} at {hz} Hz from {at} going {vel}: {got:?} vs {fine:?}",
                    KINDS[index].id
                );
            }
        }
    }
}

#[test]
fn a_hard_throw_hangs_on_the_wall_at_the_same_height_at_any_rate() {
    for (index, kind) in KINDS.iter().enumerate() {
        let hang = |hz: f64| {
            let (mut c, world) = each_kind().nth(index).unwrap();
            let ppm = c.body.ppm();
            c.body.pos = DVec2::new(world.left + 2.0 * ppm, 1.0 * ppm);
            c.last_pos = c.body.pos;
            c.body.vel = DVec2::new(-13.0, 6.0) * ppm;
            c.go(Doing::Airborne(Airborne::drop()));
            let mut ticks = 0;
            while c.activity() == SceneActivity::Falling {
                c.tick(1.0 / hz, &world, Attention::default());
                ticks += 1;
            }
            assert!(
                matches!(c.doing, Doing::Hang(_)),
                "{}: {:?}",
                kind.id,
                c.doing
            );
            (c.position().y, f64::from(ticks) / hz)
        };
        let fine = hang(960.0);
        for hz in RATES {
            let got = hang(hz);
            assert!(
                (got.0 - fine.0).abs() < 0.5 && (got.1 - fine.1).abs() <= 1.0 / hz + 1e-9,
                "{} at {hz} Hz: {got:?} vs {fine:?}",
                kind.id
            );
        }
    }
}

#[test]
fn a_fall_lands_as_hard_at_any_rate() {
    // Just under and just over the hard landing: the step it lands in does
    // not change which one it is.
    for (c, world) in each_kind() {
        let t = c.temperament;
        let ppm = c.body.ppm();
        let g = c.body.gravity() / ppm;
        for (speed, hard) in [
            (t.hard_landing * 0.97, false),
            (t.hard_landing * 1.03, true),
        ] {
            let height = speed * speed / (2.0 * g);
            for hz in RATES {
                let mut c = Creature::new(400.0, c.body.footprint, t, 1);
                c.body.pos = DVec2::new(400.0, height * ppm);
                c.last_pos = c.body.pos;
                c.go(Doing::Airborne(Airborne::drop()));
                while c.activity() == SceneActivity::Falling {
                    c.tick(1.0 / hz, &world, Attention::default());
                }
                let Doing::Rest(rest) = c.doing else {
                    panic!("it rests after landing");
                };
                let range = if hard { t.hard_land_rest } else { t.land_rest };
                assert!(
                    (range.0 - 1.0 / hz..=range.1).contains(&rest.left),
                    "{speed} m/s at {hz} Hz: rests {}",
                    rest.left
                );
            }
        }
    }
}

#[test]
fn a_leap_floats_as_long_at_any_rate() {
    for (c, world) in each_kind() {
        let ppm = c.body.ppm();
        let fly = |hz: f64| {
            let mut c = Creature::new(400.0, c.body.footprint, c.temperament, 1);
            c.body.vel = DVec2::new(0.6, 4.0) * ppm;
            c.go(Doing::Airborne(Airborne::launched(Launch::Leap)));
            let mut ticks = 0;
            while c.activity() == SceneActivity::Falling && ticks < 100_000 {
                c.tick(1.0 / hz, &world, Attention::default());
                ticks += 1;
            }
            (c.position().x, f64::from(ticks) / hz)
        };
        let fine = fly(960.0);
        for hz in RATES {
            let got = fly(hz);
            assert!(
                (got.0 - fine.0).abs() < 0.5 && (got.1 - fine.1).abs() <= 1.0 / hz + 1e-9,
                "at {hz} Hz: {got:?} vs {fine:?}"
            );
        }
    }
}

#[test]
fn a_walk_gets_as_far_at_any_rate() {
    for (c, world) in each_kind() {
        let walk = |hz: f64| {
            let mut c = Creature::new(200.0, c.body.footprint, c.temperament, 1);
            c.go(Doing::Stroll(Stroll::to(900.0)));
            for _ in 0..(3.0 * hz).round() as usize {
                c.tick(1.0 / hz, &world, Attention::default());
            }
            assert_eq!(c.activity(), SceneActivity::Walking);
            c.position().x
        };
        let fine = walk(960.0);
        for hz in RATES {
            assert!((walk(hz) - fine).abs() < 0.1, "{hz} Hz: {}", walk(hz));
        }
    }
}

/// Carried along a line at a steady speed for `seconds`, the pointer read
/// once a tick as the app does: the swing, and the speed it is let go at.
fn carried(c: &Creature, world: &World, speed: DVec2, seconds: f64, hz: f64) -> (f64, DVec2) {
    let mut c = Creature::new(300.0, c.body.footprint, c.temperament, 1);
    c.go(Doing::Rest(Rest::for_secs(1000.0)));
    c.tick(1.0 / hz, world, Attention::default());
    c.lift();
    let from = c.position();
    for i in 1..=(seconds * hz).round() as usize {
        let at = from + speed * (i as f64 / hz);
        c.carry_to(at.x, at.y);
        c.tick(1.0 / hz, world, Attention::default());
    }
    let swing = f64::from(c.scene(Attention::default()).held.expect("held").swing);
    c.let_go();
    (swing, c.body.vel)
}

#[test]
fn it_swings_and_flies_off_the_same_at_any_rate() {
    for (c, world) in each_kind() {
        let limit = c.temperament.swing_limit;
        // Mid swing (a third of a second in) and settled (a second in).
        for seconds in [0.36, 1.0] {
            let speed = DVec2::new(300.0, 40.0);
            let fine = carried(&c, &world, speed, seconds, 960.0);
            for hz in RATES {
                let got = carried(&c, &world, speed, seconds, hz);
                assert!(
                    (got.0 - fine.0).abs() <= 0.01 * limit,
                    "swing after {seconds} s at {hz} Hz: {} vs {}",
                    got.0,
                    fine.0
                );
                assert!(
                    got.1.distance(fine.1) <= 0.01 * speed.length(),
                    "let go at {hz} Hz: {} vs {}",
                    got.1,
                    fine.1
                );
            }
        }
    }
}

#[test]
fn the_same_jiggle_is_one_at_any_rate() {
    // The pointer shaken over 60 points, five times a second, for a second.
    let world = room();
    let shaken = |hz: f64| {
        let mut c = jelly(400.0);
        let mut jiggled = false;
        for i in 0..(hz as usize) {
            let t = i as f64 / hz;
            let x = 600.0 + 30.0 * (std::f64::consts::TAU * 5.0 * t).sin();
            c.see_pointer(Some(DVec2::new(x, 60.0)));
            c.tick(1.0 / hz, &world, Attention::default());
            jiggled |= c.pointer.jiggling();
        }
        jiggled
    };
    // Up to 75 ticks a second, the most the app runs at (`app::cadence`).
    let rates = [25.0, 30.0, 50.0, 60.0, 75.0];
    for hz in rates {
        assert!(shaken(hz), "{hz} Hz");
    }
    // And a pointer that only crosses is none.
    for hz in rates {
        let mut c = jelly(400.0);
        for i in 0..(hz as usize) {
            let x = 300.0 + 400.0 * i as f64 / hz;
            c.see_pointer(Some(DVec2::new(x, 60.0)));
            c.tick(1.0 / hz, &world, Attention::default());
            assert!(!c.pointer.jiggling(), "{hz} Hz");
        }
    }
}

#[test]
fn the_sprites_over_its_head_run_on_the_clock_not_on_ticks() {
    let world = room();
    for seconds in [0.5, 1.3, 2.9, 7.7] {
        let after = |hz: f64| {
            let mut c = jelly(400.0);
            c.go(Doing::Doze(Doze { left: 1000.0 }));
            for _ in 0..(seconds * hz).round() as usize {
                c.tick(1.0 / hz, &world, Attention::default());
            }
            c.overhead(Attention::default())
        };
        assert!(matches!(after(30.0), Overhead::Sleep { .. }));
        assert_eq!(after(30.0), after(60.0), "{seconds} s");
        assert_eq!(after(30.0), after(120.0), "{seconds} s");
    }
}

#[test]
fn a_loose_marble_bounces_and_stops_at_the_same_spot_at_any_rate() {
    use crate::behavior::toys;
    let rolled = |hz: f64| {
        let mut m = toys::test_marble(300.0, 180.0, 260.0);
        for _ in 0..(6.0 * hz).round() as usize {
            toys::roll(&mut m, 1.0 / hz, (20.0, 700.0), 9.0, 300.0, 2400.0);
        }
        assert_eq!(m.y, 0.0, "{hz} Hz: at rest");
        m.x
    };
    let fine = rolled(240.0);
    for hz in RATES {
        assert!((rolled(hz) - fine).abs() < 2.0, "{hz} Hz: {}", rolled(hz));
    }
}

#[test]
fn a_pounce_flies_as_far_in_steps_of_a_tenth_of_a_second() {
    // A tick that came late runs in steps of 0.1 s: a pounce off the right
    // wall and the ceiling then lands where and when it does at any rate,
    // its tries at the pointer taking none of the flight.
    for (index, kind) in KINDS.iter().enumerate() {
        let pounce = |hz: f64| {
            let (mut c, world) = each_kind().nth(index).unwrap();
            let ppm = c.body.ppm();
            c.body.pos = DVec2::new(world.right - 0.4 * ppm, world.top - 0.2 * ppm);
            c.last_pos = c.body.pos;
            c.body.vel = DVec2::new(6.0, 3.0) * ppm;
            c.go(Doing::Airborne(Airborne::launched(Launch::Pounce)));
            let mut ticks = 0;
            while c.activity() == SceneActivity::Falling {
                c.tick(1.0 / hz, &world, Attention::default());
                ticks += 1;
                assert!(ticks < 100_000, "it never lands");
            }
            (c.position().x, f64::from(ticks) / hz)
        };
        let fine = pounce(960.0);
        for hz in [10.0, 25.0, 30.0, 50.0, 60.0, 120.0] {
            let got = pounce(hz);
            assert!(
                (got.0 - fine.0).abs() < 0.5 && (got.1 - fine.1).abs() <= 1.0 / hz + 1e-9,
                "{} at {hz} Hz: {got:?} vs {fine:?}",
                kind.id
            );
        }
    }
}
