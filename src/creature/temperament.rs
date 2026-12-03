//! How one kind of creature moves and plays, in meters and seconds.
//!
//! The behaviour reads every number it tunes from here, converted to points
//! with the footprint's points per meter (which already holds the size), so
//! another kind of wibble is a second `Temperament` and no code change: each
//! kind names its own (`Kind::temperament`).

/// The tuning of one kind of creature. Distances in meters, speeds in
/// meters per second, times in seconds, ranges as `(least, most)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Temperament {
    /// Waddle pace.
    pub stroll_speed: f64,
    /// Seconds a stroll takes to reach that pace from a standstill (0: at
    /// once): the weight it has to get going.
    pub stroll_start: f64,
    /// How far the next stroll goes.
    pub stroll_leg: (f64, f64),
    /// How long a rest lasts.
    pub rest: (f64, f64),
    /// How long a nap lasts.
    pub doze: (f64, f64),
    /// What a finished rest leads to, by weight.
    pub next: Picks,
    /// Release speed, at most.
    pub throw_cap: f64,
    /// A throw faster than this sideways turns it toward the throw.
    pub throw_face: f64,
    /// Time constant of the carried velocity estimate.
    pub carry_follow: f64,
    /// The carried pendulum: natural frequency (Hz) and damping ratio.
    pub swing_freq: f64,
    pub swing_damping: f64,
    /// Lean against the carry velocity, radians per m/s, and at most.
    pub swing_lean: f64,
    pub swing_lean_most: f64,
    /// The swing never goes past this, radians.
    pub swing_limit: f64,
    /// The feet kick this long after a lift.
    pub kick: f64,
    /// Share of the speed a wall gives back.
    pub rebound: f64,
    /// Least speed into an edge, and least height above the floor, to hang on it.
    pub hang_speed: f64,
    pub hang_height: f64,
    /// How long it hangs before letting go.
    pub hang: (f64, f64),
    /// How it lets go of a wall.
    pub hang_exit: HangExit,
    /// Down a wall.
    pub slide: Slide,
    /// Off a wall: sideways and up.
    pub hop: (f64, f64),
    /// The rest after landing.
    pub land_rest: (f64, f64),
    /// A landing at this speed or faster (m/s) is a hard one: it rests
    /// `hard_land_rest` after it, so the landing plays out whole.
    pub hard_landing: f64,
    pub hard_land_rest: (f64, f64),
    /// Meters of rubbing that start a glow.
    pub warmth_glow: f64,
    /// Meters of rubbing forgotten per second.
    pub warmth_fade: f64,
    /// Seconds it glows after the last rub that reached the glow.
    pub glow: f64,
    /// Time constant of the petting the scene shows.
    pub glow_ease: f64,
    /// Seconds to turn round.
    pub turn: f64,
    /// The jiggle detector: the pointer history it looks at, the least path
    /// in it, and the most its net displacement may be of that path.
    pub jiggle_window: f64,
    pub jiggle_path: f64,
    pub jiggle_straightness: f64,
    /// How far from its middle a jiggle is noticed: sideways and up.
    pub notice: (f64, f64),
    /// The startled look before a chase (the `!`).
    pub startle: f64,
    /// Run toward the pointer.
    pub hunt_speed: f64,
    /// Hand to pointer distance, sideways, that starts a pounce.
    pub pounce_at: f64,
    /// The least rise of the hand in a pounce, and the highest its apex goes
    /// above the floor.
    pub pounce_rise: f64,
    pub pounce_apex: f64,
    /// Hand to pointer distance that catches it (`PointerPlay::Catch` only).
    pub catch_reach: f64,
    /// Seconds it holds a caught pointer.
    pub hold_pointer: f64,
    /// Seconds without a jiggle that end a hunt.
    pub hunt_patience: f64,
    /// Seconds after a catch before the next hunt.
    pub hunt_rest: f64,
    /// A cat's stalk before the pounce (`None`: it runs and pounces at once).
    pub stalk: Option<Stalk>,
    /// A pointer this near ends a sad droop.
    pub cheer_reach: f64,
    /// The pebble over its head, frames per second.
    pub overhead_rates: Rates,
}

/// What a finished rest leads to, by weight. The hoop leap has its own
/// rate (`hoop::HOOP_RATE`) and a stroll may start as a roll (`roll::roll_of`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Picks {
    pub stroll: f64,
    pub rest: f64,
    pub doze: f64,
    pub dish: f64,
    pub marble: f64,
    pub hiccup: f64,
}

/// A cat's way with a hunted pointer: it creeps the last stretch, then
/// waits coiled (its rear wiggling) before it pounces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stalk {
    /// Hand to pointer distance, sideways, under which it creeps.
    pub near: f64,
    /// Its creep.
    pub speed: f64,
    /// How long it waits coiled once in reach, before the pounce.
    pub wiggle: (f64, f64),
}

/// How it leaves a wall it hangs on, by chance: slides down, hops off, or
/// (the rest) drops. The top edge only drops.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HangExit {
    pub slide: f64,
    pub hop: f64,
}

/// A slide down a wall: its first speed, how fast it gains, its top speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slide {
    pub start: f64,
    pub gain: f64,
    pub top: f64,
}

/// Frames per second of the overhead pebbles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rates {
    pub hearts: f64,
    pub sleep: f64,
    pub dots: f64,
}

impl Temperament {
    /// The jelly's.
    pub const JELLY: Temperament = Temperament {
        stroll_speed: 0.21,
        stroll_start: 0.0,
        stroll_leg: (0.5, 2.6),
        rest: (2.2, 6.5),
        doze: (24.0, 75.0),
        next: Picks {
            stroll: 0.60,
            rest: 0.15,
            doze: 0.11,
            dish: 0.05,
            marble: 0.05,
            hiccup: 0.02,
        },
        throw_cap: 15.0,
        throw_face: 0.3,
        carry_follow: 0.05,
        swing_freq: 1.15,
        swing_damping: 0.2,
        swing_lean: 0.11,
        swing_lean_most: 0.6,
        swing_limit: 1.2,
        kick: 0.7,
        rebound: 0.33,
        hang_speed: 1.9,
        hang_height: 0.3,
        hang: (1.0, 2.3),
        hang_exit: HangExit {
            slide: 0.4,
            hop: 0.35,
        },
        slide: Slide {
            start: 0.3,
            gain: 1.15,
            top: 2.2,
        },
        hop: (1.1, 1.7),
        land_rest: (0.6, 1.2),
        hard_landing: 6.0,
        hard_land_rest: (1.6, 2.2),
        warmth_glow: 0.85,
        warmth_fade: 1.3,
        glow: 1.8,
        glow_ease: 0.25,
        turn: 0.22,
        jiggle_window: 0.5,
        jiggle_path: 1.7,
        jiggle_straightness: 0.35,
        notice: (1.8, 1.2),
        startle: 0.5,
        hunt_speed: 0.95,
        pounce_at: 0.5,
        pounce_rise: 0.2,
        pounce_apex: 1.2,
        catch_reach: 0.16,
        hold_pointer: 1.4,
        hunt_patience: 6.0,
        hunt_rest: 18.0,
        stalk: None,
        cheer_reach: 0.8,
        overhead_rates: Rates {
            hearts: 6.0,
            sleep: 2.5,
            dots: 2.5,
        },
    };

    /// Caillou's (docs/caillou.md, "Its weight"): a stone. Slower to get
    /// going and slower on its way, longer rests and naps, a heavy swing
    /// when carried, hardly a bounce off a wall, smaller hops and pounces,
    /// and it lets go of an edge sooner (its jelly numbers otherwise).
    pub const CAILLOU: Temperament = Temperament {
        stroll_speed: 0.17,
        stroll_start: 0.6,
        stroll_leg: (0.4, 2.0),
        rest: (3.5, 9.5),
        doze: (30.0, 90.0),
        next: Picks {
            stroll: 0.52,
            rest: 0.23,
            doze: 0.13,
            dish: 0.05,
            marble: 0.05,
            hiccup: 0.02,
        },
        throw_cap: 12.0,
        throw_face: 0.4,
        carry_follow: 0.07,
        swing_freq: 0.95,
        swing_damping: 0.3,
        swing_lean: 0.08,
        swing_lean_most: 0.45,
        swing_limit: 1.0,
        kick: 0.5,
        rebound: 0.18,
        hang_speed: 2.2,
        hang_height: 0.3,
        hang: (0.8, 1.8),
        hang_exit: HangExit {
            slide: 0.5,
            hop: 0.25,
        },
        slide: Slide {
            start: 0.4,
            gain: 1.5,
            top: 2.6,
        },
        hop: (0.8, 1.2),
        land_rest: (0.9, 1.6),
        turn: 0.3,
        startle: 0.6,
        hunt_speed: 0.75,
        pounce_rise: 0.15,
        pounce_apex: 0.9,
        ..Temperament::JELLY
    };

    /// Tiggy's (docs/tiggy.md, "In the app"): a lively cub. Off at once
    /// and a little quicker on its way, short rests and catnaps, more
    /// play, a quick turn and a quick startle, a springy swing when
    /// carried, bigger hops off a wall and bigger pounces from farther,
    /// a sure grip on an edge and a cat's landing (its jelly numbers
    /// otherwise).
    pub const TIGGY: Temperament = Temperament {
        stroll_speed: 0.25,
        stroll_start: 0.0,
        stroll_leg: (0.6, 3.0),
        rest: (1.4, 4.2),
        doze: (18.0, 55.0),
        next: Picks {
            stroll: 0.64,
            rest: 0.10,
            doze: 0.09,
            dish: 0.05,
            marble: 0.09,
            hiccup: 0.03,
        },
        throw_face: 0.25,
        carry_follow: 0.04,
        swing_freq: 1.3,
        swing_damping: 0.24,
        swing_lean: 0.12,
        kick: 0.8,
        rebound: 0.28,
        hang_speed: 1.6,
        hang: (1.2, 2.8),
        hang_exit: HangExit {
            slide: 0.25,
            hop: 0.55,
        },
        hop: (1.4, 2.1),
        land_rest: (0.4, 0.9),
        hard_land_rest: (1.8, 2.4),
        turn: 0.16,
        startle: 0.35,
        hunt_speed: 1.05,
        pounce_at: 0.62,
        pounce_rise: 0.26,
        pounce_apex: 1.35,
        catch_reach: 0.18,
        hunt_patience: 8.0,
        hunt_rest: 12.0,
        stalk: Some(Stalk {
            near: 0.85,
            speed: 0.15,
            wiggle: (0.4, 1.2),
        }),
        ..Temperament::JELLY
    };

    /// Melow's (docs/melow.md, "In the app"): a cool melon. It glides off
    /// smoothly and cruises slowly, rests long and lazily and naps long, a
    /// lazy turn and a slow startle, a slow easy swing when carried and
    /// hardly a kick, low hops off a wall and low pounces, a long rest
    /// after a hard landing so its cool landing plays out whole (its jelly
    /// numbers otherwise).
    pub const MELOW: Temperament = Temperament {
        stroll_speed: 0.18,
        stroll_start: 0.8,
        stroll_leg: (0.6, 2.8),
        rest: (4.0, 11.0),
        doze: (32.0, 95.0),
        next: Picks {
            stroll: 0.50,
            rest: 0.27,
            doze: 0.14,
            dish: 0.05,
            marble: 0.05,
            hiccup: 0.02,
        },
        throw_face: 0.35,
        carry_follow: 0.06,
        swing_freq: 0.95,
        swing_damping: 0.28,
        swing_lean: 0.09,
        kick: 0.4,
        rebound: 0.25,
        hang: (1.4, 3.0),
        hang_exit: HangExit {
            slide: 0.5,
            hop: 0.25,
        },
        slide: Slide {
            start: 0.25,
            gain: 0.9,
            top: 1.8,
        },
        hop: (0.8, 1.2),
        land_rest: (0.8, 1.5),
        hard_land_rest: (1.7, 2.3),
        turn: 0.34,
        startle: 0.7,
        hunt_speed: 0.8,
        pounce_rise: 0.16,
        pounce_apex: 1.0,
        hunt_patience: 5.0,
        hunt_rest: 22.0,
        ..Temperament::JELLY
    };
    /// Sprig's (docs/sprig.md, "In the app"): an earnest little plant. Off
    /// eagerly on short quick little steps, curious (it notices a pointer
    /// from farther and startles quickly), it rests long, basking, a quick
    /// turn, a heavy clay pot's swing when carried, a small bounce off a
    /// wall, quick little hops and low pounces, a rest after a hard landing
    /// long enough for its plop and the pat of its soil, and it perks up at
    /// a pointer from farther (its jelly numbers otherwise).
    pub const SPRIG: Temperament = Temperament {
        stroll_speed: 0.17,
        stroll_start: 0.2,
        stroll_leg: (0.4, 2.2),
        rest: (3.0, 8.5),
        doze: (26.0, 80.0),
        next: Picks {
            stroll: 0.54,
            rest: 0.24,
            doze: 0.11,
            dish: 0.06,
            marble: 0.05,
            hiccup: 0.0,
        },
        throw_face: 0.3,
        carry_follow: 0.06,
        swing_freq: 1.05,
        swing_damping: 0.24,
        swing_lean: 0.1,
        kick: 0.6,
        rebound: 0.22,
        hop: (1.0, 1.4),
        land_rest: (0.6, 1.1),
        hard_land_rest: (1.7, 2.2),
        turn: 0.2,
        notice: (2.1, 1.4),
        startle: 0.4,
        hunt_speed: 0.85,
        pounce_rise: 0.16,
        pounce_apex: 1.0,
        hunt_patience: 7.0,
        cheer_reach: 1.1,
        ..Temperament::JELLY
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_caillou_is_heavier_than_the_jelly() {
        let (j, c) = (Temperament::JELLY, Temperament::CAILLOU);
        assert!(c.stroll_speed < j.stroll_speed && c.stroll_start > j.stroll_start);
        assert!(c.rest.0 > j.rest.0 && c.rest.1 > j.rest.1);
        assert!(c.hop.1 < j.hop.1 && c.pounce_apex < j.pounce_apex);
        assert!(c.rebound < j.rebound);
        // A rest or a nap is a larger share of what follows a rest.
        let still = |p: Picks| (p.rest + p.doze) / (p.stroll + p.rest + p.doze);
        assert!(still(c.next) > still(j.next));
    }

    #[test]
    fn a_tiggy_is_livelier_than_the_jelly() {
        let (j, t) = (Temperament::JELLY, Temperament::TIGGY);
        assert!(t.stroll_speed > j.stroll_speed && t.stroll_start == 0.0);
        assert!(t.rest.0 < j.rest.0 && t.rest.1 < j.rest.1);
        assert!(t.hop.1 > j.hop.1 && t.pounce_apex > j.pounce_apex);
        assert!(t.startle < j.startle && t.turn < j.turn);
        // It stalks before it pounces; the jelly and the caillou do not.
        let stalk = t.stalk.expect("a tiggy stalks");
        assert!(stalk.near > t.pounce_at && stalk.speed < t.stroll_speed);
        assert!(j.stalk.is_none() && Temperament::CAILLOU.stalk.is_none());
        let still = |p: Picks| (p.rest + p.doze) / (p.stroll + p.rest + p.doze);
        assert!(still(t.next) < still(j.next));
    }

    #[test]
    fn a_melow_is_more_laid_back_than_the_jelly() {
        let (j, m) = (Temperament::JELLY, Temperament::MELOW);
        // Slow, with a smooth start.
        assert!(m.stroll_speed < j.stroll_speed && m.stroll_start > j.stroll_start);
        // Long lazy rests and naps.
        assert!(m.rest.0 > j.rest.0 && m.rest.1 > j.rest.1);
        assert!(m.doze.1 > j.doze.1);
        let still = |p: Picks| (p.rest + p.doze) / (p.stroll + p.rest + p.doze);
        assert!(still(m.next) > still(j.next));
        // Low hops and pounces, a lazy turn, unbothered.
        assert!(m.hop.1 < j.hop.1 && m.pounce_apex < j.pounce_apex);
        assert!(m.turn > j.turn && m.startle > j.startle);
        // Its cool landing (1.6 s) plays out whole.
        assert!(m.hard_land_rest.0 >= 1.6);
        assert!(m.stalk.is_none());
    }

    #[test]
    fn a_sprig_is_eager_curious_and_basks_long() {
        let (j, s) = (Temperament::JELLY, Temperament::SPRIG);
        // Short quick steps, off eagerly.
        assert!(s.stroll_speed < j.stroll_speed && s.stroll_start < 0.3);
        // Long rests in the light, more of them.
        assert!(s.rest.0 > j.rest.0 && s.rest.1 > j.rest.1);
        let still = |p: Picks| (p.rest + p.doze) / (p.stroll + p.rest + p.doze);
        assert!(still(s.next) > still(j.next));
        // Curious: it notices from farther, startles quickly, turns quickly.
        assert!(s.notice.0 > j.notice.0 && s.startle < j.startle && s.turn < j.turn);
        // Quick little hops, a clay pot's small bounce.
        assert!(s.hop.1 < j.hop.1 && s.rebound < j.rebound);
        // Its plop (1.6 s) plays out whole; no suds.
        assert!(s.hard_land_rest.0 >= 1.6 && s.next.hiccup == 0.0);
        assert!(s.stalk.is_none());
    }
}
