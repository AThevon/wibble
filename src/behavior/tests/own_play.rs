//! A kind's own play with its toys (`creature::play`): the beats in turn,
//! the toy held and let go on their cues, a toss landing, the jelly's
//! scripts where a kind declares nothing.

use super::*;
use crate::behavior::own_play::{Stage, Which};
use crate::behavior::toys::{MARBLE_RADIUS, MarblePhase, ToyOut};
use crate::creature::kind::{JELLY, MELOW};
use crate::creature::physics::GRAVITY;
use crate::creature::play::{self, Plays};
use crate::creature::scene::{SceneActivity, ToyKind, ToyLook};

fn wide() -> World {
    World::for_area(0.0, 1600.0, 800.0, &Footprint::jelly(1.0))
}

const META: &str = r#"{
    "clips": [
        { "name": "glasses_peek", "frames": 54 },
        { "name": "shaka", "frames": 60 },
        { "name": "lazy_high_five", "frames": 40, "events": { "high_five": 20 } },
        { "name": "finger_guns", "frames": 40 },
        { "name": "remark_cool", "frames": 36 },
        { "name": "sip_juice", "frames": 90, "events": { "sip": 26 } }
    ]
}"#;

/// A ball held on a hand (spun), then batted away from the held hand;
/// its juice sipped a box at a time.
const PLAY: &str = r#"{ "toys": {
    "beach_ball": {
        "notice": { "clip": "glasses_peek" },
        "approach": { "stand_m": 0.4 },
        "acts": [
            { "name": "spin", "clip": "shaka", "needs": "free",
              "cues": [ { "frame": 4, "hold": "socket_hand_L", "spin_rad_s": 14,
                          "at_m": [0.38, 0.44, 0.1] } ] },
            { "name": "bat", "clip": "lazy_high_five", "needs": "held",
              "cues": [ { "frame": 0, "hold": "socket_hand_L", "at_m": [0.39, 0.34, 0.09] },
                        { "event": "high_five", "release_m_s": [1.3, 1.9],
                          "at_m": [0.41, 0.65, 0.06] } ] }
        ],
        "rounds": [4, 4],
        "finish": { "clip": "finger_guns" },
        "give_up": { "clip": "remark_cool" }
    },
    "juice": {
        "approach": { "stand_m": 0.45 },
        "acts": [ { "name": "sip", "clip": "sip_juice",
                    "cues": [ { "frame": 10, "hold": "socket_hand_R" },
                              { "frame": 80, "eat": true } ] } ],
        "rounds": [5, 5]
    }
} }"#;

fn plays() -> &'static Plays {
    Box::leak(Box::new(Plays::parse(PLAY, Some(META)).unwrap()))
}

/// A melow-like creature (the jelly's body, Melow's toys) with `PLAY`.
fn player(x: f64) -> Creature {
    let mut c = jelly(x);
    c.set_toys(MELOW.toys);
    c.set_own_play(plays());
    c
}

fn ball(c: &Creature) -> Option<crate::behavior::toys::Marble> {
    match c.toy {
        Some(ToyOut::Marble(m)) => Some(m),
        _ => None,
    }
}

/// Done, it rests on (no second toy in the test).
fn rests(c: &mut Creature) -> bool {
    if let Doing::Rest(rest) = &mut c.doing {
        rest.left = 1000.0;
        return true;
    }
    false
}

/// The beat it is in, by name, with the toy held or not.
fn beat_now(c: &Creature) -> Option<(String, bool)> {
    let toy = c.scene(Attention::default()).toy?;
    let beat = toy.beat?;
    Some((beat.beat.name.clone(), beat.hold.is_some()))
}

#[test]
fn a_kind_without_a_play_plays_as_the_jelly() {
    let world = wide();
    // The jelly: nothing of its own.
    assert!(JELLY.own_play().is_empty());
    let mut c = jelly(600.0);
    assert!(c.roll_marble(&world));
    assert!(matches!(c.doing, Doing::Chase(_)));
    // Melow's toys, no play: the jelly's dish and marble scripts.
    let mut c = jelly(600.0);
    c.set_toys(MELOW.toys);
    c.set_own_play(&play::NONE);
    assert!(c.roll_ball(&world, ToyLook::BeachBall));
    assert!(matches!(c.doing, Doing::Chase(_)));
    let mut c = jelly(600.0);
    c.set_toys(MELOW.toys);
    c.set_own_play(&play::NONE);
    assert!(c.serve_dish(&world));
    assert!(matches!(c.doing, Doing::Eat(_)));
    // A play for another toy only: this one still the jelly's way.
    let only_juice = Plays::parse(
        r#"{"toys":{"juice":{"acts":[{"clip":"sip_juice"}]}}}"#,
        Some(META),
    )
    .unwrap();
    let mut c = jelly(600.0);
    c.set_toys(MELOW.toys);
    c.set_own_play(Box::leak(Box::new(only_juice)));
    assert!(c.roll_ball(&world, ToyLook::BeachBall));
    assert!(matches!(c.doing, Doing::Chase(_)));
}

#[test]
fn its_own_play_goes_through_its_beats() {
    let world = wide();
    let mut c = player(600.0);
    assert!(c.roll_ball(&world, ToyLook::BeachBall));
    assert!(matches!(c.doing, Doing::Own(_)));
    // First the notice, standing there, turned to the ball rolling in.
    c.tick(TICK, &world, Attention::default());
    assert_eq!(beat_now(&c), Some(("notice".into(), false)));
    let m = ball(&c).unwrap();
    assert_eq!(
        c.body.side,
        crate::behavior::Side::of(m.x - c.body.middle())
    );
    assert_eq!(c.activity(), SceneActivity::Playing);
    let mut seen: Vec<(String, bool)> = Vec::new();
    let mut activities = Vec::new();
    let mut serials = Vec::new();
    let mut done = false;
    run_with(&mut c, &world, 60.0, Attention::default(), |c| {
        done |= rests(c);
        if let Some(now) = beat_now(c)
            && seen.last() != Some(&now)
        {
            seen.push(now);
        }
        if activities.last() != Some(&c.activity()) {
            activities.push(c.activity());
        }
        if let Some(beat) = c.scene(Attention::default()).toy.and_then(|t| t.beat)
            && serials.last() != Some(&beat.serial)
        {
            serials.push(beat.serial);
        }
    });
    let names: Vec<(&str, bool)> = seen.iter().map(|(n, h)| (n.as_str(), *h)).collect();
    assert_eq!(
        names,
        [
            ("notice", false),
            // On the ground until its hand takes it at frame 4, then
            // held to the end of the act and into the bat, let go at
            // its high five.
            ("spin", false),
            ("spin", true),
            ("bat", true),
            ("bat", false),
            ("spin", false),
            ("spin", true),
            ("bat", true),
            ("bat", false),
            ("finish", false),
        ]
    );
    // It goes after the ball between the bats; each beat a new one.
    assert!(activities.contains(&SceneActivity::Chasing));
    assert_eq!(serials, [1, 2, 3, 4, 5, 6]);
    // Done: it rests, the ball lies still and goes.
    assert!(done);
    assert!(ball(&c).is_none_or(|m| !matches!(m.phase, MarblePhase::Loose)));
}

#[test]
fn held_the_ball_follows_the_hold_not_its_physics() {
    let world = wide();
    let mut c = player(600.0);
    assert!(c.roll_ball(&world, ToyLook::BeachBall));
    // Until the spin's hold.
    for _ in 0..2000 {
        c.tick(TICK, &world, Attention::default());
        if ball(&c).is_some_and(|m| m.hold.is_some()) {
            break;
        }
    }
    let held = ball(&c).unwrap();
    assert!(held.hold.is_some());
    let toy = c.scene(Attention::default()).toy.unwrap();
    assert!(toy.held, "the creature's window draws it");
    // Where the cue says, from its origin, the way it faces.
    let r = c.meters(MARBLE_RADIUS);
    let side = c.body.side.sign();
    let ppm = c.body.ppm();
    assert!((held.x - (c.body.origin().x + side * 0.38 * ppm)).abs() < 1e-6);
    assert!((held.y - (0.44 * ppm - r)).abs() < 1e-6);
    // In the air in its hand, it does not fall.
    run(&mut c, &world, 0.5);
    let still = ball(&c).unwrap();
    assert_eq!((still.x, still.y), (held.x, held.y));
    assert!(still.hold.unwrap().since > 0.4);
    // Taken away mid-act: let go, it drops.
    c.lift();
    c.tick(TICK, &world, Attention::default());
    let dropped = ball(&c).unwrap();
    assert!(dropped.hold.is_none());
    assert!(matches!(dropped.phase, MarblePhase::Resting(_)));
    run(&mut c, &world, 1.0);
    assert_eq!(ball(&c).map(|m| m.y), Some(0.0), "on the floor");
}

#[test]
fn a_toss_flies_on_the_toys_physics_and_lands() {
    let world = wide();
    let mut c = player(600.0);
    assert!(c.roll_ball(&world, ToyLook::BeachBall));
    // Until the bat lets go of it.
    let mut was_held = false;
    for _ in 0..3000 {
        c.tick(TICK, &world, Attention::default());
        let m = ball(&c).unwrap();
        if was_held && m.hold.is_none() {
            break;
        }
        was_held = m.hold.is_some();
    }
    let ppm = c.body.ppm();
    let side = c.body.side.sign();
    let r = c.meters(MARBLE_RADIUS);
    let off = ball(&c).unwrap();
    assert!(off.hold.is_none());
    // Off at the cue's velocity, the way it faces; its first tick flown.
    assert!((off.vx - side * 1.3 * ppm).abs() < 1.0, "{}", off.vx);
    let from = (c.body.origin().x + side * 0.41 * ppm, 0.65 * ppm - r);
    // Down where a throw from there lands, under the toy's gravity.
    let (vy, g) = (1.9 * ppm, GRAVITY * ppm);
    let flight = (vy + (vy * vy + 2.0 * g * from.1).sqrt()) / g;
    let expected = from.0 + side * 1.3 * ppm * flight;
    let mut landed = None;
    let mut highest: f64 = 0.0;
    let mut falling = false;
    for i in 0..120 {
        c.tick(TICK, &world, Attention::default());
        let m = ball(&c).unwrap();
        highest = highest.max(m.y);
        // It touches the floor inside a tick: seen as going up after down.
        if m.y <= 0.0 || (falling && m.vy >= 0.0) {
            landed = Some((m.x, f64::from(i + 1) * TICK));
            break;
        }
        falling = m.vy < 0.0;
    }
    let (x, t) = landed.expect("it lands");
    assert!((t - flight).abs() < 0.1, "{t} s, {flight} s");
    assert!((x - expected).abs() < 0.1 * ppm, "lands at {x}, {expected}");
    // Up over the hand first.
    assert!(highest > from.1 + 5.0);
    // It goes after it again.
    run(&mut c, &world, 0.5);
    assert_eq!(c.activity(), SceneActivity::Chasing);
}

#[test]
fn a_dish_is_eaten_a_bite_at_a_time_on_its_cues() {
    let world = wide();
    let mut c = player(600.0);
    assert!(c.serve_dish(&world));
    assert!(matches!(c.doing, Doing::Own(_)));
    assert_eq!(c.activity(), SceneActivity::Walking);
    let mut bites = Vec::new();
    let mut done = false;
    run_with(&mut c, &world, 25.0, Attention::default(), |c| {
        done |= rests(c);
        let Some(toy) = c.scene(Attention::default()).toy else {
            return;
        };
        let ToyKind::Dish { berries } = toy.kind else {
            return;
        };
        let hold = toy.beat.and_then(|b| b.hold).is_some();
        if bites.last() != Some(&(berries, hold)) {
            bites.push((berries, hold));
        }
    });
    // Each box taken into its hand (one fewer on the tray), then drunk;
    // the tray empty, the play is over (before its five rounds).
    assert_eq!(
        bites,
        [
            (3, false),
            (2, true),
            (2, false),
            (1, true),
            (1, false),
            (0, true),
            (0, false),
        ]
    );
    assert!(done);
}

#[test]
fn it_gives_up_on_a_toy_it_cannot_reach() {
    let world = wide();
    let mut c = player(600.0);
    assert!(c.roll_ball(&world, ToyLook::BeachBall));
    // Never there: the ball kept rolling far off.
    let Doing::Own(mut own) = c.doing else {
        panic!("its own play")
    };
    own.stage = Stage::Approach(0.0);
    c.go(Doing::Own(own));
    let mut gave_up = false;
    let mut done = false;
    run_with(&mut c, &world, 40.0, Attention::default(), |c| {
        done |= rests(c);
        if let Some(ToyOut::Marble(m)) = &mut c.toy {
            m.vx = 400.0_f64.copysign(m.vx + 1e-9);
        }
        if let Doing::Own(own) = c.doing
            && matches!(
                own.stage,
                Stage::Beat {
                    which: Which::GiveUp,
                    ..
                }
            )
        {
            gave_up = true;
        }
    });
    assert!(gave_up && done);
}

#[test]
fn it_settles_once_at_the_toy_before_its_first_act() {
    let world = wide();
    let settled = Plays::parse(
        r#"{ "toys": { "juice": {
            "approach": { "stand_m": 0.45 },
            "settle": { "name": "sits", "clip": "remark_cool" },
            "acts": [ { "name": "sip", "clip": "sip_juice",
                        "cues": [ { "frame": 10, "hold": "socket_hand_R" },
                                  { "frame": 80, "eat": true } ] } ],
            "finish": { "name": "up", "clip": "finger_guns" }
        } } }"#,
        Some(META),
    )
    .unwrap();
    let mut c = jelly(600.0);
    c.set_toys(MELOW.toys);
    c.set_own_play(Box::leak(Box::new(settled)));
    assert!(c.serve_dish(&world));
    let mut seen: Vec<String> = Vec::new();
    run_with(&mut c, &world, 30.0, Attention::default(), |c| {
        rests(c);
        if let Some((name, _)) = beat_now(c)
            && seen.last() != Some(&name)
        {
            seen.push(name);
        }
    });
    assert_eq!(seen, ["sits", "sip", "up"], "one sip a box, run together");
    // Its three boxes drunk in one sip beat each, repeated.
    let Some(ToyOut::Dish(dish)) = c.toy else {
        return;
    };
    assert_eq!(dish.berries, 0);
}

#[test]
fn a_let_go_of_nothing_leaves_the_ball_be() {
    let world = wide();
    // A finish that lets go, played with the ball already loose.
    let plays = Plays::parse(
        r#"{ "toys": { "beach_ball": {
            "approach": { "stand_m": 0.4 },
            "acts": [ { "name": "bat", "clip": "lazy_high_five",
                        "cues": [ { "frame": 0, "hold": "socket_hand_L", "at_m": [0.39, 0.34, 0.09] },
                                  { "event": "high_five", "release_m_s": [1.3, 1.9],
                                    "at_m": [0.41, 0.65, 0.06] } ] } ],
            "rounds": [1, 1],
            "finish": { "name": "drop", "clip": "finger_guns",
                        "cues": [ { "frame": 2, "release_m_s": [0.0, 3.0], "at_m": [0.3, 0.5, 0.0] } ] }
        } } }"#,
        Some(META),
    )
    .unwrap();
    let mut c = jelly(600.0);
    c.set_toys(MELOW.toys);
    c.set_own_play(Box::leak(Box::new(plays)));
    assert!(c.roll_ball(&world, ToyLook::BeachBall));
    let mut in_finish = None;
    for _ in 0..6000 {
        c.tick(TICK, &world, Attention::default());
        if beat_now(&c).is_some_and(|(name, _)| name == "drop") {
            in_finish = ball(&c);
            break;
        }
    }
    let before = in_finish.expect("the finish");
    assert!(before.hold.is_none());
    for _ in 0..4 {
        c.tick(TICK, &world, Attention::default());
    }
    let after = ball(&c).unwrap();
    // Not put back at the cue's point, not thrown up.
    assert!(
        (after.x - before.x).abs() < 0.5 * c.body.ppm(),
        "{} {}",
        after.x,
        before.x
    );
    // (It may bounce a little off the floor inside these ticks.)
    assert!(
        after.y <= before.y + 0.1 * c.body.ppm(),
        "{} {}",
        after.y,
        before.y
    );
}

/// `kind`'s own play of `look` with only its act `clip`, from its files.
fn only_act(kind: &crate::creature::kind::Kind, look: ToyLook, clip: &str) -> &'static Plays {
    let glb = kind.asset_path().expect("its asset");
    let stem = glb.file_stem().unwrap().to_str().unwrap();
    let read = |ext: &str| std::fs::read_to_string(glb.with_file_name(format!("{stem}.{ext}")));
    let mut file: serde_json::Value = serde_json::from_str(&read("play.json").unwrap()).unwrap();
    let book = &mut file["toys"][look.name()];
    book["acts"]
        .as_array_mut()
        .unwrap()
        .retain(|act| act["clip"] == clip);
    book["rounds"] = serde_json::json!([1, 1]);
    let plays = Plays::parse(&file.to_string(), read("meta.json").ok().as_deref()).unwrap();
    Box::leak(Box::new(plays))
}

#[test]
fn a_ball_at_its_feet_is_pushed_off_without_a_hold() {
    use crate::creature::kind::{CAILLOU, TIGGY};
    let world = wide();
    // A shy poke, a careful roll, the ambush's flick: no hold, the ball
    // lying where the clip touches it.
    for (kind, look, clip) in [
        (&CAILLOU, ToyLook::Pebble, "pebble_poke"),
        (&CAILLOU, ToyLook::Pebble, "pebble_roll"),
        (&TIGGY, ToyLook::Yarn, "yarn_pounce"),
    ] {
        let mut c = jelly(600.0);
        c.set_toys(kind.toys);
        c.set_own_play(only_act(kind, look, clip));
        assert!(c.roll_ball(&world, look));
        let mut at_rest = None;
        let mut pushed = None;
        for _ in 0..6000 {
            c.tick(TICK, &world, Attention::default());
            let Some(m) = ball(&c) else { break };
            let in_act = matches!(
                c.doing,
                Doing::Own(own) if matches!(own.stage, Stage::Beat { which: Which::Act(_), .. })
            );
            if in_act && at_rest.is_none() {
                at_rest = Some(m.x);
            }
            if at_rest.is_some() && m.vx.abs() > 0.0 {
                pushed = Some(m);
                break;
            }
        }
        let from = at_rest.unwrap_or_else(|| panic!("{clip}: no act"));
        let m = pushed.unwrap_or_else(|| panic!("{clip}: the ball never moved"));
        assert!(m.hold.is_none(), "{clip}");
        // Off the way it faces, and it rolls on a good way.
        assert!(m.vx * c.body.side.sign() > 0.0, "{clip}");
        run(&mut c, &world, 1.0);
        let off = ball(&c).map_or(0.0, |b| (b.x - from).abs());
        assert!(off > 0.1 * c.body.ppm(), "{clip}: {off} points");
    }
}

#[test]
fn a_dish_noticed_from_afar_is_drawn_where_it_was_set_down() {
    use crate::creature::kind::CAILLOU;
    let world = wide();
    let mut c = jelly(600.0);
    c.set_toys(CAILLOU.toys);
    c.set_own_play(CAILLOU.own_play());
    assert!(c.serve_dish(&world));
    c.tick(TICK, &world, Attention::default());
    // Its notice, the dish out of its window: the dish's own window has it.
    let toy = c.scene(Attention::default()).toy.unwrap();
    assert!(toy.beat.is_some() && !toy.held);
    assert!(c.props().iter().any(|view| !view.held));
    // At it, eating: drawn with the creature.
    let mut held = false;
    run_with(&mut c, &world, 20.0, Attention::default(), |c| {
        rests(c);
        held |= c.scene(Attention::default()).toy.is_some_and(|t| t.held);
    });
    assert!(held);
}

#[test]
fn a_toss_by_a_wall_is_made_with_its_back_to_it() {
    let world = wide();
    let mut c = player(600.0);
    assert!(c.roll_ball(&world, ToyLook::BeachBall));
    // Until the spin has it in its hand.
    for _ in 0..3000 {
        c.tick(TICK, &world, Attention::default());
        if ball(&c).is_some_and(|m| m.hold.is_some()) {
            break;
        }
    }
    assert!(ball(&c).unwrap().hold.is_some());
    // Against the left edge, facing it.
    c.body.pos.x = world.left;
    c.body.side = crate::behavior::Side::Left;
    let mut turned = None;
    for _ in 0..600 {
        c.tick(TICK, &world, Attention::default());
        if beat_now(&c).is_some_and(|(name, _)| name == "bat") {
            turned = Some(c.body.side);
            break;
        }
    }
    // The bat sends it off the way it faces: away from the wall.
    assert_eq!(turned, Some(crate::behavior::Side::Right));
}
