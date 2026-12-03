//! Dancing to the music, end to end: the stances the modules hold, the
//! behaviour and the motion engine over simulated time, for every kind,
//! at 30 and 60 ticks a second (docs/creature.md, "Dance").
//!
//! Music starting wakes a nap, while it plays the creature does not lie
//! down for one and dances most of the time, and whatever comes between
//! (a nap, a kind swap, a hide, a carry, the welcome, a call) the dance
//! comes back while the music plays.

use std::path::Path;

use super::*;
use crate::app::stances::Stances;
use crate::behavior::{arrival_of, peek_reach};
use crate::creature::asset::CreatureAsset;
use crate::creature::kind::{self, KINDS, Kind};
use crate::creature::scene::{HideEdge, SceneActivity};
use crate::module::Stance;
use crate::motion::{Animator, Base, ClipId, Rest as Loop};

/// The rates the app ticks at: 30 at rest, 60 once it moves.
const RATES: [f64; 2] = [1.0 / 30.0, 1.0 / 60.0];
/// The seeds each share is measured over.
const SEEDS: [u64; 6] = [1, 2, 3, 5, 8, 13];
/// The share of a two-minute song it dances, at least, for every kind.
const MOST: f64 = 0.6;
/// Seconds after the music starts, or comes back, within which it dances.
const SOON: f64 = 6.0;
/// Seconds after what came between (a swap, a drop, the welcome, a call)
/// within which it dances again: what it does then may be a stroll begun
/// before, a caillou's slow one included.
const BACK: f64 = 20.0;

/// The app's tick, reduced to what the dance goes through: what the
/// modules hold, settled into the creature's reactions, the behaviour,
/// and the motion engine's director.
struct Sim {
    stances: Stances,
    creature: Creature,
    animator: Animator,
    world: World,
    dt: f64,
}

/// The kind's built asset, in git: a missing one fails the test rather
/// than let it pass without measuring anything.
fn asset(kind: &Kind) -> CreatureAsset {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(kind.dev_path());
    CreatureAsset::load(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

impl Sim {
    fn new(kind: &'static Kind, asset: &CreatureAsset, seed: u64, dt: f64) -> Sim {
        let world = World::for_area(0.0, 1440.0, 900.0, &kind.footprint(1.0));
        let mut creature = Creature::new(600.0, kind.footprint(1.0), kind.temperament, seed);
        creature.set_toys(kind.toys);
        creature.set_own_play(kind.own_play());
        Sim {
            stances: Stances::default(),
            creature,
            animator: Animator::new(asset),
            world,
            dt,
        }
    }

    /// The music module holds the dance (`Some`) or lets go.
    fn music(&mut self, bpm: Option<u16>) {
        self.stances
            .hold("music", bpm.map(|bpm| Stance::Dance { bpm }));
    }

    fn tick(&mut self) {
        let change = self.stances.settle();
        for reaction in change.reactions {
            self.creature.react(reaction);
        }
        if let Some(away) = change.away {
            self.creature.set_away(away);
        }
        let attention = Attention::default();
        self.creature.tick(self.dt, &self.world, attention);
        let scene = self.creature.scene(attention);
        self.animator.update(self.dt as f32, &scene);
    }

    /// The director dances: its dance loop, or a melow's slow dance.
    fn dancing(&self) -> bool {
        matches!(
            self.animator.base(),
            Base::Rest(Loop::Dance) | Base::Scene(ClipId::SlowDance)
        )
    }

    /// `seconds` of ticks; the share of them it danced, and of them it slept.
    fn run(&mut self, seconds: f64) -> (f64, f64) {
        let ticks = (seconds / self.dt).round() as usize;
        let (mut danced, mut slept) = (0, 0);
        for _ in 0..ticks {
            self.tick();
            danced += usize::from(self.dancing());
            slept += usize::from(self.creature.activity() == SceneActivity::Sleeping);
        }
        (danced as f64 / ticks as f64, slept as f64 / ticks as f64)
    }

    /// A kind swap (`app::swap`): it leaves the way it hides and comes
    /// back as the kind after `kind`, the same creature. The next kind.
    fn swap_from(&mut self, kind: &'static Kind) -> &'static Kind {
        self.creature.hide(HideEdge::Bottom, false);
        self.run(3.0);
        let at = KINDS.iter().position(|k| k.id == kind.id).unwrap();
        let next = KINDS[(at + 1) % KINDS.len()];
        self.creature.set_temperament(next.temperament);
        self.creature.set_toys(next.toys);
        self.creature.set_own_play(next.own_play());
        self.creature.resize(next.footprint(1.0));
        self.animator = Animator::new(&asset(next));
        self.creature.come_back();
        next
    }

    /// Seconds before it dances, ticking, at most `limit`; `None` when it
    /// does not.
    fn until_dancing(&mut self, limit: f64) -> Option<f64> {
        let ticks = (limit / self.dt).round() as usize;
        for i in 0..ticks {
            self.tick();
            if self.dancing() {
                return Some(i as f64 * self.dt);
            }
        }
        None
    }
}

/// Every kind, at each rate.
fn each_sim(seed: u64, mut test: impl FnMut(&'static Kind, &mut Sim)) {
    for kind in KINDS {
        let asset = asset(kind);
        for dt in RATES {
            let mut sim = Sim::new(kind, &asset, seed, dt);
            test(kind, &mut sim);
        }
    }
}

/// Over two minutes of a song, for each seed at each rate: the share of
/// it `kind` danced, on average, at least [`MOST`], and no nap.
fn dances_most_of_a_song(kind: &'static Kind) {
    let asset = asset(kind);
    let mut short = Vec::new();
    for dt in RATES {
        let (mut danced, mut slept) = (0.0, 0.0);
        for seed in SEEDS {
            let mut sim = Sim::new(kind, &asset, seed, dt);
            sim.music(Some(120));
            let (d, s) = sim.run(120.0);
            danced += d / SEEDS.len() as f64;
            slept += s / SEEDS.len() as f64;
        }
        let line = format!(
            "{} at {:.0} Hz: danced {:.0} %, slept {:.0} %",
            kind.id,
            1.0 / dt,
            danced * 100.0,
            slept * 100.0
        );
        println!("{line}");
        if danced < MOST || slept > 0.0 {
            short.push(line);
        }
    }
    assert!(short.is_empty(), "{short:#?}");
}

#[test]
fn the_jelly_dances_most_of_a_song() {
    dances_most_of_a_song(&kind::JELLY);
}

#[test]
fn a_caillou_dances_most_of_a_song() {
    dances_most_of_a_song(&kind::CAILLOU);
}

#[test]
fn a_melow_dances_most_of_a_song() {
    dances_most_of_a_song(&kind::MELOW);
}

#[test]
fn a_sprig_dances_most_of_a_song() {
    dances_most_of_a_song(&kind::SPRIG);
}

#[test]
fn a_tiggy_dances_most_of_a_song() {
    dances_most_of_a_song(&kind::TIGGY);
}

#[test]
fn every_kind_is_measured() {
    assert_eq!(KINDS.len(), 5, "a new kind needs its share measured here");
}

#[test]
fn the_music_wakes_a_nap_and_it_dances() {
    each_sim(3, |kind, sim| {
        sim.run(1.0);
        sim.creature
            .go(Doing::Doze(super::super::doing::Doze { left: 60.0 }));
        sim.run(2.0);
        assert_eq!(sim.creature.activity(), SceneActivity::Sleeping);
        sim.music(Some(110));
        let woke = sim.until_dancing(SOON);
        assert!(woke.is_some(), "{} slept on through the music", kind.id);
    });
}

#[test]
fn a_nap_begun_while_the_music_plays_ends_for_the_dance() {
    each_sim(5, |kind, sim| {
        sim.music(Some(120));
        sim.run(3.0);
        // Asleep already, the music on: no new dance is said.
        sim.creature
            .go(Doing::Doze(super::super::doing::Doze { left: 60.0 }));
        let woke = sim.until_dancing(SOON);
        assert!(woke.is_some(), "{} slept through the music", kind.id);
    });
}

#[test]
fn a_pause_and_a_new_song_keep_it_dancing() {
    each_sim(8, |kind, sim| {
        sim.music(Some(120));
        assert!(
            sim.until_dancing(SOON).is_some(),
            "{} never danced",
            kind.id
        );
        // A pause shorter than the module's wait, and a next song at the
        // same tempo, say nothing new (the module holds its stance): asleep
        // in between, it still wakes for the dance.
        sim.creature
            .go(Doing::Doze(super::super::doing::Doze { left: 60.0 }));
        sim.run(5.0);
        sim.music(Some(120));
        assert!(
            sim.until_dancing(SOON).is_some(),
            "{} slept on through the same song",
            kind.id
        );
        // A new song at another tempo.
        sim.music(Some(96));
        let (danced, _) = sim.run(30.0);
        assert!(
            danced >= 0.5,
            "{} danced {danced} after a new song",
            kind.id
        );
        // Stopped long enough, then playing again.
        sim.music(None);
        sim.run(10.0);
        assert!(!sim.dancing());
        sim.music(Some(120));
        assert!(
            sim.until_dancing(SOON).is_some(),
            "{} did not dance again",
            kind.id
        );
    });
}

#[test]
fn after_whatever_comes_between_the_dance_comes_back() {
    each_sim(13, |kind, sim| {
        sim.music(Some(120));
        assert!(
            sim.until_dancing(SOON).is_some(),
            "{} never danced",
            kind.id
        );

        let next = sim.swap_from(kind);
        assert!(
            sim.until_dancing(BACK).is_some(),
            "{} as {}: no dance after a swap",
            kind.id,
            next.id
        );
        let kind = next;

        // Carried and dropped.
        sim.creature.lift();
        for i in 0..20 {
            let x = 600.0 + f64::from(i) * 4.0;
            sim.creature.carry_to(x, 120.0);
            sim.tick();
        }
        sim.creature.let_go();
        assert!(
            sim.until_dancing(BACK).is_some(),
            "{}: no dance after a drop",
            kind.id
        );

        // The welcome: backstage, a peek, then its entrance.
        let world = sim.world;
        sim.creature
            .go_backstage(700.0, peek_reach(kind.id), true, false);
        sim.run(3.0);
        sim.creature
            .enter(700.0, arrival_of(kind.id), &world, false);
        assert!(
            sim.until_dancing(BACK).is_some(),
            "{}: no dance after the welcome",
            kind.id
        );

        // A call, then its end.
        sim.stances.hold("calls", Some(Stance::Quiet));
        sim.run(5.0);
        assert!(!sim.dancing(), "{} danced in a call", kind.id);
        sim.stances.hold("calls", None);
        assert!(
            sim.until_dancing(BACK).is_some(),
            "{}: no dance after the call",
            kind.id
        );
    });
}

#[test]
fn away_asleep_it_sleeps_through_the_music_and_dances_once_back() {
    // Seed 31: a melow, slow to get up, once spent its short wake rest on
    // it and strolled off before it danced; a jelly is at a toy as the
    // time to sleep comes.
    each_sim(31, |kind, sim| {
        sim.music(Some(120));
        sim.stances.hold("presence", Some(Stance::Away));
        sim.run(crate::behavior::drowse::AWAY_SLEEP);
        // It lies down once done with what it does (a toy, a stroll).
        let mut waited = 0.0;
        while sim.creature.activity() != SceneActivity::Sleeping {
            assert!(waited < 60.0, "{} kept dancing for no one", kind.id);
            sim.tick();
            waited += sim.dt;
        }
        sim.run(10.0);
        assert_eq!(
            sim.creature.activity(),
            SceneActivity::Sleeping,
            "{} woke for the music with no one there",
            kind.id
        );
        sim.stances.hold("presence", None);
        assert!(
            sim.until_dancing(SOON).is_some(),
            "{}: no dance once the user is back",
            kind.id
        );
    });
}

/// What the owner did: it danced, fell asleep, another kind was chosen
/// while it slept, the music paused a moment, played again, skipped to a
/// song at the same tempo. Through it all, and after, it dances.
#[test]
fn danced_slept_swapped_paused_skipped_it_dances_on() {
    each_sim(7, |kind, sim| {
        sim.music(Some(120));
        assert!(
            sim.until_dancing(SOON).is_some(),
            "{} never danced",
            kind.id
        );
        sim.run(20.0);
        sim.creature
            .go(Doing::Doze(super::super::doing::Doze { left: 60.0 }));
        sim.tick();
        let kind = sim.swap_from(kind);
        sim.run(5.0);
        sim.music(Some(120));
        let (danced, slept) = sim.run(60.0);
        assert!(
            danced >= 0.5 && slept == 0.0,
            "{}: danced {danced}, slept {slept}",
            kind.id
        );
    });
}
