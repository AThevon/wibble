//! Backstage while the welcome runs, the peeks, and the arrival after it.

use super::*;
use crate::behavior::{Arrival, PEEK_SECONDS, arrival_of, peek_reach};
use crate::creature::Reaction;
use crate::creature::kind::KINDS;
use crate::creature::scene::{Antic, HideEdge, SceneActivity};

/// A wide display, as the welcome shows on.
fn screen() -> World {
    World::for_area(0.0, 1440.0, 811.0, &Footprint::jelly(1.0))
}

fn backstage(x: f64) -> (Creature, World) {
    let world = screen();
    let mut c = jelly(400.0);
    c.tick(TICK, &world, Attention::default());
    c.go_backstage(x, peek_reach("jelly"), false, false);
    (c, world)
}

#[test]
fn backstage_it_is_unseen_deaf_and_waits_at_its_spot() {
    let (mut c, world) = backstage(620.0);
    run(&mut c, &world, 1.0);
    assert!(c.is_backstage());
    assert_eq!(c.opacity(), 0.0);
    assert_eq!(c.position(), DVec2::new(620.0, 0.0));
    assert_eq!(c.activity(), SceneActivity::Hiding);
    // No reaction is heard, no antic plays.
    c.react(Reaction::Delighted);
    run(&mut c, &world, 0.5);
    assert!(c.scene(Attention::default()).reaction.is_none());
    assert!(c.antic().is_none());
    // Its display is its spot's.
    assert!((c.home_point().x - (620.0 + c.footprint().body.center_x())).abs() < 1e-9);
    c.set_backstage_home(900.0);
    run(&mut c, &world, TICK);
    assert_eq!(c.position().x, 900.0);
}

#[test]
fn run_again_it_burrows_away_first() {
    let world = screen();
    let mut c = jelly(400.0);
    c.tick(TICK, &world, Attention::default());
    c.go_backstage(700.0, 0.7, true, false);
    assert_eq!(c.opacity(), 1.0, "seen as it goes");
    assert_eq!(c.cut_edge(), Some(HideEdge::Bottom));
    run(&mut c, &world, 1.2);
    assert_eq!(c.opacity(), 0.0);
    assert_eq!(c.position(), DVec2::new(700.0, 0.0));
}

/// How much of its body shows over (or round) `edge` at its position,
/// a share of its height (the bottom and the top) or its width (a side).
fn shown(c: &Creature, edge: HideEdge, world: &World) -> f64 {
    let fp = c.footprint();
    let at = c.position();
    let body = fp.body;
    match edge {
        HideEdge::Bottom => ((at.y + body.top()).max(0.0) / body.height).min(1.0),
        HideEdge::Top => {
            // Upside down about the middle of its window.
            let pivot = crate::behavior::top_pivot(fp);
            let lowest = at.y + 2.0 * pivot - body.top();
            let edge = world.top + fp.ceiling.y;
            ((edge - lowest).max(0.0) / body.height).min(1.0)
        }
        HideEdge::Left => {
            let edge = world.left + fp.wall_left.x;
            ((at.x + body.right() - edge).max(0.0) / body.width).min(1.0)
        }
        HideEdge::Right => {
            let edge = world.right + fp.wall_right.x;
            ((edge - (at.x + body.x)).max(0.0) / body.width).min(1.0)
        }
    }
}

#[test]
fn a_peek_shows_a_bit_of_it_and_goes_back_out_of_sight() {
    for (edge, along) in [
        (HideEdge::Bottom, 1000.0),
        (HideEdge::Left, 300.0),
        (HideEdge::Right, 260.0),
        (HideEdge::Top, 150.0),
    ] {
        let (mut c, world) = backstage(620.0);
        assert!(c.peek_from(edge, along, false));
        assert!(!c.peek_from(HideEdge::Bottom, 10.0, false), "one at a time");
        assert_eq!(c.cut_edge(), Some(edge));
        let mut most: f64 = 0.0;
        run_with(
            &mut c,
            &world,
            PEEK_SECONDS - 0.05,
            Attention::default(),
            |c| {
                most = most.max(shown(c, edge, &world));
                assert_eq!(c.opacity(), 1.0);
            },
        );
        assert!(most > 0.0, "{edge:?}: something shows");
        assert!(most <= 0.36, "{edge:?}: at most about a third, {most}");
        run(&mut c, &world, 0.2);
        assert!(!c.is_peeking(), "{edge:?}");
        assert_eq!(c.opacity(), 0.0);
        assert_eq!(c.position(), DVec2::new(620.0, 0.0));
    }
}

#[test]
fn at_the_top_it_hangs_upside_down() {
    let (mut c, world) = backstage(620.0);
    c.peek_from(HideEdge::Top, 150.0, false);
    run(&mut c, &world, 1.0);
    let scene = c.scene(Attention::default());
    assert!((scene.roll - std::f32::consts::PI).abs() < 1e-6);
    assert_eq!(scene.hide.map(|h| h.edge), Some(HideEdge::Top));
    // Its window never goes over the top edge further than the cut keeps.
    assert!(c.position().y > world.top);
}

#[test]
fn typing_makes_a_peek_duck_back_early() {
    let (mut c, world) = backstage(620.0);
    c.peek_from(HideEdge::Bottom, 1000.0, false);
    run(&mut c, &world, 0.8);
    c.duck();
    run(&mut c, &world, 0.55);
    assert!(!c.is_peeking());
}

#[test]
fn with_reduce_motion_a_peek_fades_where_it_peeks() {
    let (mut c, world) = backstage(620.0);
    c.peek_from(HideEdge::Bottom, 1000.0, true);
    run(&mut c, &world, 0.1);
    let at = c.position();
    assert!(c.opacity() > 0.0 && c.opacity() < 1.0);
    run(&mut c, &world, 1.0);
    assert_eq!(c.position(), at, "no move");
    assert_eq!(c.opacity(), 1.0);
}

#[test]
fn every_kind_has_its_way_in() {
    let ways: Vec<Arrival> = KINDS.iter().map(|kind| arrival_of(kind.id)).collect();
    for (i, way) in ways.iter().enumerate() {
        assert!(!ways[..i].contains(way), "{:?} twice", way);
    }
    assert_eq!(arrival_of("someone new"), Arrival::Bounce);
}

/// The jelly backstage, then on its way in `arrival`'s way to `spot`;
/// the seconds until it was in, and what the scene showed on the way.
fn arrive(arrival: Arrival, spot: f64, reduced: bool) -> (Creature, f64, Vec<SceneActivity>, bool) {
    let (mut c, world) = backstage(spot);
    c.enter(spot, arrival, &world, reduced);
    let mut seen = Vec::new();
    let mut flourish = false;
    let mut t = 0.0;
    while t < 12.0 {
        c.tick(TICK, &world, Attention::default());
        t += TICK;
        let activity = c.activity();
        if seen.last() != Some(&activity) {
            seen.push(activity);
        }
        flourish |= c.antic() == Some(Antic::Arrive);
        if c.just_arrived() {
            return (c, t, seen, flourish);
        }
    }
    panic!("{arrival:?} never arrived");
}

#[test]
fn each_way_in_ends_on_its_spot_with_its_flourish() {
    let world = screen();
    for (arrival, shows) in [
        (Arrival::Bounce, SceneActivity::Idle),
        (Arrival::Roll, SceneActivity::Rolling),
        (Arrival::Bound, SceneActivity::Falling),
        (Arrival::Glide, SceneActivity::Idle),
        (Arrival::Sprout, SceneActivity::Idle),
    ] {
        for spot in [300.0, 620.0, 1100.0] {
            let (c, took, seen, flourish) = arrive(arrival, spot, false);
            assert!(
                (c.position().x - spot).abs() < 1.0 && c.position().y.abs() < 1e-6,
                "{arrival:?}: {:?}",
                c.position()
            );
            assert!(flourish, "{arrival:?}");
            assert!(seen.contains(&shows), "{arrival:?}: {seen:?}");
            // Its way in at most 4 s, then its flourish.
            assert!(
                took <= 4.0 + arrival.flourish() + 1.0,
                "{arrival:?}: {took}"
            );
            assert!(!c.is_arriving() && !c.is_backstage());
            assert_eq!(c.opacity(), 1.0);
            assert!(spot >= world.left && spot <= world.right);
        }
    }
}

#[test]
fn it_comes_from_the_nearer_side_cut_there() {
    let world = screen();
    let (mut c, _) = backstage(300.0);
    c.enter(300.0, Arrival::Roll, &world, false);
    c.tick(TICK, &world, Attention::default());
    assert!(c.position().x < world.left);
    assert_eq!(c.cut_edge(), Some(HideEdge::Left));
    let (mut c, _) = backstage(1100.0);
    c.enter(1100.0, Arrival::Glide, &world, false);
    c.tick(TICK, &world, Attention::default());
    assert!(c.position().x > world.right);
    assert_eq!(c.cut_edge(), Some(HideEdge::Right));
    // Sprig grows up out of the floor, where it arrives.
    let (mut c, _) = backstage(700.0);
    c.enter(700.0, Arrival::Sprout, &world, false);
    c.tick(TICK, &world, Attention::default());
    assert_eq!(c.position().x, 700.0);
    assert!(c.position().y < 0.0);
    assert_eq!(c.cut_edge(), Some(HideEdge::Bottom));
}

#[test]
fn with_reduce_motion_it_fades_in_on_its_spot() {
    for arrival in [Arrival::Bounce, Arrival::Roll, Arrival::Sprout] {
        let world = screen();
        let (mut c, _) = backstage(500.0);
        c.enter(500.0, arrival, &world, true);
        let mut faded = false;
        let mut flourish = false;
        for _ in 0..40 {
            c.tick(TICK, &world, Attention::default());
            if c.just_arrived() {
                break;
            }
            assert_eq!(c.position(), DVec2::new(500.0, 0.0), "no move");
            faded |= c.opacity() > 0.0 && c.opacity() < 1.0;
            flourish |= c.antic().is_some();
        }
        assert!(faded && !flourish, "{arrival:?}");
        assert!(!c.is_arriving());
        assert_eq!(c.cut_edge(), None);
    }
}

#[test]
fn a_mode_set_backstage_holds_after_the_arrival() {
    // A call ends during the welcome: it arrives free, not hushed.
    let world = screen();
    let mut c = jelly(400.0);
    c.react(Reaction::Quiet);
    run(&mut c, &world, 0.5);
    assert!(c.is_hushed());
    c.go_backstage(620.0, peek_reach("jelly"), false, false);
    c.react(Reaction::QuietEnd);
    run(&mut c, &world, 0.5);
    c.enter(620.0, Arrival::Bounce, &world, false);
    run(&mut c, &world, 8.0);
    assert!(!c.is_backstage() && !c.is_arriving());
    assert!(!c.is_hushed(), "the call is over");
    // A Focus set on during the welcome holds after it.
    let (mut c, world) = backstage(620.0);
    c.react(Reaction::Focus);
    run(&mut c, &world, 0.5);
    c.enter(620.0, Arrival::Bounce, &world, false);
    run(&mut c, &world, 8.0);
    assert!(!c.is_arriving());
    assert!(c.is_hushed(), "still in Focus");
    // A pulse is not heard backstage.
    let (mut c, world) = backstage(620.0);
    c.react(Reaction::Delighted);
    run(&mut c, &world, 0.2);
    assert!(c.scene(Attention::default()).reaction.is_none());
}

#[test]
fn it_never_comes_out_of_a_side_that_leads_on() {
    use crate::behavior::Openings;
    // A display to the right: from the left, even nearer the right.
    let world = screen().with_openings(Openings {
        right: true,
        ..Openings::default()
    });
    let (mut c, _) = backstage(1100.0);
    c.enter(1100.0, Arrival::Roll, &world, false);
    c.tick(TICK, &world, Attention::default());
    assert!(c.position().x < world.left);
    assert_eq!(c.cut_edge(), Some(HideEdge::Left));
    // Both sides lead on: it fades in on its spot, and plays its flourish.
    let world = screen().with_openings(Openings {
        left: true,
        right: true,
        ..Openings::default()
    });
    let (mut c, _) = backstage(700.0);
    c.enter(700.0, Arrival::Bound, &world, false);
    let mut flourish = false;
    for _ in 0..400 {
        c.tick(TICK, &world, Attention::default());
        assert_eq!(c.position(), DVec2::new(700.0, 0.0));
        assert_eq!(c.cut_edge(), None);
        flourish |= c.antic() == Some(Antic::Arrive);
        if c.just_arrived() {
            break;
        }
    }
    assert!(flourish && !c.is_arriving());
    // Sprig with a display under the floor: the same.
    let world = screen().with_openings(Openings {
        bottom: true,
        ..Openings::default()
    });
    let (mut c, _) = backstage(700.0);
    c.enter(700.0, Arrival::Sprout, &world, false);
    c.tick(TICK, &world, Attention::default());
    assert_eq!(c.position(), DVec2::new(700.0, 0.0));
    assert_eq!(c.cut_edge(), None);
}

#[test]
fn asked_in_mid_peek_it_ducks_back_first() {
    let (mut c, world) = backstage(620.0);
    assert!(c.peek_from(HideEdge::Bottom, 300.0, false));
    run(&mut c, &world, 1.0);
    let seen = c.position();
    c.enter(620.0, Arrival::Roll, &world, false);
    assert!(c.is_arriving(), "on its way, the peek first");
    // No jump: it goes back down where it peeked.
    c.tick(TICK, &world, Attention::default());
    assert!((c.position().x - seen.x).abs() < 1e-6);
    assert!(c.position().y <= seen.y);
    let mut t = 0.0;
    while c.is_backstage() {
        c.tick(TICK, &world, Attention::default());
        t += TICK;
        assert!(t <= PEEK_SECONDS, "it set off");
    }
    assert!(c.is_arriving() && c.position().x < world.left);
    run(&mut c, &world, 8.0);
    assert!(!c.is_arriving());
    assert!((c.position().x - 620.0).abs() < 1.0);
}
