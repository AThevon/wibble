//! The suds hiccup, the pile, scrubbing it and its drying.

use super::*;
use crate::behavior::Side;
use crate::behavior::doing::Doze;
use crate::behavior::foam::{DRY_AFTER, DRY_POP, GLINT_SECONDS, TAP_SHARE, WIPE_METERS};
use crate::behavior::toys::{FOAM_BUBBLES, HICCUP_SECONDS};
use crate::creature::scene::SceneActivity;

/// Sixty ticks a second: the drying is checked finely.
const FINE: f64 = 1.0 / 60.0;

fn screen() -> World {
    room()
}

fn run_fine(c: &mut Creature, seconds: f64) {
    let world = screen();
    for _ in 0..(seconds / FINE).ceil() as usize {
        c.tick(FINE, &world, Attention::default());
    }
}

/// Points of scrubbing that wipe a pile away at size 1.
fn wipe_points() -> f64 {
    WIPE_METERS * 150.0
}

/// The jelly that just left a suds pile on the floor, and stays put.
fn jelly_with_foam(x: f64) -> Creature {
    let mut c = jelly(x);
    assert!(c.hiccup());
    run_fine(&mut c, HICCUP_SECONDS + FINE);
    c.go(Doing::Rest(Rest::for_secs(1000.0)));
    c
}

/// The pile's middle and the foam bubbles left on it.
fn pile(c: &Creature) -> Option<(f64, u8)> {
    c.foam_pile().map(|(x, left, _)| (x, left))
}

/// The bubbles left, `None` once the pile is gone.
fn left(c: &Creature) -> Option<u8> {
    pile(c).map(|(_, left)| left)
}

/// The longest the pile takes to dry, from the first pop to the last.
const DRYING: f64 = (FOAM_BUBBLES - 1) as f64 * DRY_POP.1;

#[test]
fn the_pile_lands_on_the_screen_when_facing_its_edge() {
    let world = screen();
    let half = 0.12 * 150.0;
    let mut c = jelly(world.right);
    c.face(Side::Right);
    assert!(c.hiccup());
    run_fine(&mut c, HICCUP_SECONDS + FINE);
    let (x, _) = pile(&c).unwrap();
    assert!(x + half <= c.display_right(&world) + 0.5, "{x}");

    let mut c = jelly(world.left);
    c.face(Side::Left);
    assert!(c.hiccup());
    run_fine(&mut c, HICCUP_SECONDS + FINE);
    let (x, _) = pile(&c).unwrap();
    assert!(x - half >= c.display_left(&world) - 0.5, "{x}");
}

#[test]
fn one_pile_at_a_time() {
    let mut c = jelly_with_foam(400.0);
    assert!(!c.hiccup());
}

#[test]
fn no_hiccup_while_busy_with_a_toy_or_carried() {
    let mut c = jelly(400.0);
    assert!(c.serve_dish(&screen()));
    assert!(!c.hiccup());
    let mut held = jelly(400.0);
    held.lift();
    assert!(!held.hiccup());
}

#[test]
fn scrubbing_wipes_the_pile_away_a_little_at_a_time() {
    let mut c = jelly_with_foam(400.0);
    let full = pile(&c).unwrap().1;
    c.wipe_suds(wipe_points() * 0.4);
    let (_, fewer) = pile(&c).unwrap();
    assert!(fewer < full && fewer > 0);
    c.wipe_suds(-wipe_points() * 0.6);
    assert_eq!(left(&c), Some(0), "sparkling");
    run_fine(&mut c, GLINT_SECONDS);
    assert_eq!(pile(&c), None);
    assert!(c.hiccup(), "the floor is clean again");
}

#[test]
fn taps_on_the_pile_wipe_it_too() {
    let mut c = jelly_with_foam(400.0);
    let taps = (WIPE_METERS / TAP_SHARE).ceil() as usize;
    for _ in 0..taps - 1 {
        c.tap_suds();
    }
    assert!(left(&c).is_some_and(|left| left > 0));
    c.tap_suds();
    assert_eq!(left(&c), Some(0));
}

#[test]
fn the_detail_view_opening_cuts_the_hiccup_short() {
    let mut c = jelly(400.0);
    assert!(c.hiccup());
    let open = Attention {
        panel_open: true,
        ..Attention::default()
    };
    c.tick(FINE, &screen(), open);
    assert_eq!(c.activity(), SceneActivity::Idle);
    run_fine(&mut c, HICCUP_SECONDS + FINE);
    assert_eq!(pile(&c), None);
}

#[test]
fn a_resting_jelly_hiccups_now_and_then() {
    let world = screen();
    let mut c = jelly(400.0);
    let tries = 4000;
    let hiccups = (0..tries)
        .filter(|_| {
            let next = c.choose_next(&world);
            c.toy = None;
            matches!(next, Doing::Hiccup(_))
        })
        .count();
    let next = Temperament::JELLY.next;
    let total = next.stroll + next.rest + next.doze + next.dish + next.marble + next.hiccup;
    let expected = tries as f64 * next.hiccup / total;
    assert!(
        (hiccups as f64 - expected).abs() < expected / 2.0,
        "{hiccups} vs {expected}"
    );
}

#[test]
fn left_alone_the_pile_starts_drying_after_a_while() {
    let mut c = jelly_with_foam(400.0);
    run_fine(&mut c, DRY_AFTER - 1.0);
    assert_eq!(left(&c), Some(FOAM_BUBBLES), "not yet");
    run_fine(&mut c, 1.5);
    assert_eq!(left(&c), Some(FOAM_BUBBLES - 1), "the first one pops");
    // The next one after a calm pause.
    let mut waited = 0.0;
    while left(&c) == Some(FOAM_BUBBLES - 1) {
        c.tick(FINE, &screen(), Attention::default());
        waited += FINE;
    }
    assert_eq!(left(&c), Some(FOAM_BUBBLES - 2));
    assert!(
        waited > DRY_POP.0 - 0.5 - FINE && waited <= DRY_POP.1 + FINE,
        "{waited}"
    );
}

#[test]
fn the_pile_dries_one_bubble_at_a_time_then_sparkles_and_is_gone() {
    let mut c = jelly_with_foam(400.0);
    let mut seen = vec![FOAM_BUBBLES];
    let mut sparkled = false;
    let ticks = ((DRY_AFTER + DRYING + GLINT_SECONDS) / FINE).ceil() as usize + 2;
    for _ in 0..ticks {
        c.tick(FINE, &screen(), Attention::default());
        let Some(now) = left(&c) else { break };
        let was = *seen.last().unwrap();
        assert!(now == was || now + 1 == was, "one by one: {was} to {now}");
        if now != was {
            seen.push(now);
        }
        sparkled |= now == 0;
    }
    assert_eq!(seen.len(), usize::from(FOAM_BUBBLES) + 1, "{seen:?}");
    assert!(sparkled, "the last one sparkles, as when scrubbed");
    assert_eq!(left(&c), None, "the floor is clean");
    assert!(c.hiccup(), "and free for another");
}

#[test]
fn asleep_with_the_user_away_the_suds_dry_all_the_same() {
    let mut c = jelly_with_foam(400.0);
    c.set_away(true);
    c.go(Doing::Doze(Doze { left: 1000.0 }));
    run_fine(&mut c, DRY_AFTER + DRYING + GLINT_SECONDS + 0.5);
    assert_eq!(left(&c), None);
    assert_eq!(c.activity(), SceneActivity::Sleeping, "it slept through it");
}

#[test]
fn a_touch_before_it_dries_makes_it_wait_again() {
    let mut c = jelly_with_foam(400.0);
    run_fine(&mut c, DRY_AFTER - 10.0);
    c.wipe_suds(1.0);
    run_fine(&mut c, 20.0);
    assert_eq!(left(&c), Some(FOAM_BUBBLES), "untouched for 20 s only");
    run_fine(&mut c, DRY_AFTER - 20.0 + 0.5);
    assert_eq!(left(&c), Some(FOAM_BUBBLES - 1));
}

#[test]
fn scrubbing_while_it_dries_still_cleans_it_and_sooner() {
    let mut c = jelly_with_foam(400.0);
    run_fine(&mut c, DRY_AFTER + 2.0 * DRY_POP.1);
    let drying = left(&c).unwrap();
    assert!(drying < FOAM_BUBBLES - 1, "{drying}");
    c.tap_suds();
    let tapped = left(&c).unwrap();
    assert!(tapped < drying && tapped > 0, "{drying} to {tapped}");
    // It keeps drying meanwhile.
    run_fine(&mut c, DRY_POP.1 + FINE);
    assert!(left(&c).unwrap() < tapped);
    // Fewer taps than on a fresh pile clean it.
    let mut taps = 0;
    while left(&c).is_some_and(|left| left > 0) {
        c.tap_suds();
        taps += 1;
    }
    assert!(taps < (WIPE_METERS / TAP_SHARE).ceil() as usize, "{taps}");
    assert_eq!(left(&c), Some(0), "sparkling");
    run_fine(&mut c, GLINT_SECONDS);
    assert_eq!(left(&c), None);
}

#[test]
fn no_new_hiccup_until_the_drying_pile_is_gone_then_a_fresh_one() {
    let mut c = jelly_with_foam(400.0);
    run_fine(&mut c, DRY_AFTER + DRY_POP.1);
    assert!(left(&c).unwrap() < FOAM_BUBBLES);
    assert!(!c.hiccup(), "one pile at a time, even drying");
    while left(&c).is_some_and(|left| left > 0) {
        c.tick(FINE, &screen(), Attention::default());
    }
    assert_eq!(left(&c), Some(0), "sparkling");
    assert!(!c.hiccup(), "nor while it sparkles");
    run_fine(&mut c, GLINT_SECONDS);
    assert_eq!(left(&c), None);
    c.go(Doing::Rest(Rest::for_secs(1000.0)));
    assert!(c.hiccup());
    run_fine(&mut c, HICCUP_SECONDS + FINE);
    c.go(Doing::Rest(Rest::for_secs(1000.0)));
    assert_eq!(left(&c), Some(FOAM_BUBBLES), "a whole new pile");
    run_fine(&mut c, DRY_AFTER - 1.0);
    assert_eq!(left(&c), Some(FOAM_BUBBLES), "which waits the whole while");
}

#[test]
fn the_drying_keeps_time_whatever_the_frame_rate() {
    // When each bubble pops (and the pile is clean), stepping by `dt`.
    let pops = |dt: f64| {
        let mut c = jelly_with_foam(400.0);
        c.dice = crate::behavior::Dice::new(9);
        let (mut t, mut times) = (0.0, Vec::new());
        let mut was = FOAM_BUBBLES;
        while t < DRY_AFTER + DRYING + 1.0 {
            c.age_foam(dt);
            t += dt;
            let now = left(&c).unwrap_or(0);
            for _ in now..was {
                times.push(t);
            }
            was = now;
        }
        times
    };
    let fine = pops(1.0 / 240.0);
    assert_eq!(fine.len(), usize::from(FOAM_BUBBLES));
    for dt in [1.0 / 60.0, 1.0 / 30.0, 0.1, 3.0] {
        let coarse = pops(dt);
        assert_eq!(coarse.len(), fine.len(), "at {dt} s");
        for (a, b) in fine.iter().zip(&coarse) {
            assert!(
                *b >= *a - 1e-6 && *b - *a < dt + 1.0 / 240.0,
                "at {dt} s: {a} vs {b}"
            );
        }
    }
}

#[test]
fn a_swap_to_a_kind_without_suds_takes_the_pile_with_the_old_kind() {
    use crate::creature::kind::MELOW;
    let world = screen();
    let mut c = jelly_with_foam(600.0);
    assert!(pile(&c).is_some());
    c.set_toys(MELOW.toys);
    assert!(pile(&c).is_none(), "no pile its renderer cannot draw");
    assert!(c.props().is_empty());
    // Free again: it strolls, dozes and plays as before.
    let mut strolls = false;
    for _ in 0..400 {
        c.go(Doing::Rest(Rest::for_secs(1000.0)));
        if matches!(c.choose_next(&world), Doing::Stroll(_) | Doing::Roll(_)) {
            strolls = true;
            break;
        }
    }
    assert!(strolls);
}
