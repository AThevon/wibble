//! Now and then the jelly hiccups a clump of soap suds (docs/creature.md, "Mess"),
//! which lands beside it as a pile. The user can scrub it away; left alone,
//! it dries: after [`DRY_AFTER`] untouched, its bubbles pop on their own, one
//! by one, and the last one sparkles as when it is scrubbed clean.

use crate::creature::kind::ToyPlay;
use crate::creature::reaction::Reaction;

use super::doing::{Doing, Next, Rest};
use super::toys::{FOAM_AWAY, FOAM_BUBBLES, HICCUP_SECONDS};
use super::{Creature, Dice, World};

/// Meters of scrubbing that wipe the pile away.
pub const WIPE_METERS: f64 = 1.8;
/// The share one click on the pile wipes, meters.
pub const TAP_SHARE: f64 = WIPE_METERS / 4.0;
/// How long the clean spot glints before the pile is gone, seconds.
pub const GLINT_SECONDS: f64 = 0.8;
/// Half the pile's width, meters: it lands this far in from a screen edge.
const PILE_HALF: f64 = 0.12;
/// Seconds the pile lies untouched before it starts drying.
pub const DRY_AFTER: f64 = 90.0;
/// Drying, seconds between one bubble popping and the next, drawn in this
/// range each time: a calm, uneven rhythm (the pile is gone in about 40 s).
pub const DRY_POP: (f64, f64) = (2.5, 5.0);

/// The suds pile on the floor, where the jelly left it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Foam {
    /// Its middle, screen points.
    x: f64,
    /// How much of it is scrubbed, meters.
    scrubbed: f64,
    /// While the clean spot glints: for how long so far.
    clean_for: Option<f64>,
    /// Its time on the floor, seconds.
    age: f64,
    /// Seconds since it landed or the user last touched it, until it dries.
    untouched: f64,
    /// Drying: seconds until the next bubble pops on its own.
    dry_in: Option<f64>,
}

impl Foam {
    fn new(x: f64) -> Self {
        Self {
            x,
            scrubbed: 0.0,
            clean_for: None,
            age: 0.0,
            untouched: 0.0,
            dry_in: None,
        }
    }

    /// The foam bubbles left, before it is clean.
    fn left(&self) -> u8 {
        let bubbles = f64::from(FOAM_BUBBLES);
        // A hair under, so a pop that lands exactly on a bubble's share
        // counts it gone.
        ((1.0 - self.scrubbed / WIPE_METERS) * bubbles - 1e-9)
            .ceil()
            .clamp(1.0, bubbles) as u8
    }

    /// Wipes `meters`; whether that cleaned it.
    fn wipe(&mut self, meters: f64) -> bool {
        self.scrubbed += meters;
        if self.scrubbed < WIPE_METERS {
            return false;
        }
        self.clean_for = Some(0.0);
        true
    }

    /// One more bubble pops as it dries: the scrubbing that takes exactly
    /// one away. Whether that was the last.
    fn pop(&mut self) -> bool {
        let gone = FOAM_BUBBLES - self.left() + 1;
        let to = if gone >= FOAM_BUBBLES {
            WIPE_METERS
        } else {
            WIPE_METERS * f64::from(gone) / f64::from(FOAM_BUBBLES)
        };
        self.wipe((to - self.scrubbed).max(0.0))
    }

    /// `dt` more seconds on the floor: untouched long enough, it dries a
    /// bubble at a time.
    fn dry(&mut self, dt: f64, dice: &mut Dice) {
        let mut t = dt;
        let mut next = match self.dry_in {
            Some(next) => next,
            None => {
                let wait = DRY_AFTER - self.untouched;
                self.untouched += dt;
                if t < wait {
                    return;
                }
                t -= wait;
                0.0
            }
        };
        // Several pops in one long tick, as many as the time holds.
        while t >= next {
            t -= next;
            if self.pop() {
                self.dry_in = None;
                return;
            }
            next = dice.between(DRY_POP.0, DRY_POP.1);
        }
        self.dry_in = Some(next - t);
    }
}

/// The hiccup itself, until the clump lands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hiccup {
    /// Seconds before the pile lands.
    pub(super) left: f64,
}

impl Hiccup {
    /// One tick of the hiccup; at its end the pile lands beside it.
    pub fn step(&mut self, c: &mut Creature, dt: f64, world: &World) -> Next {
        self.left -= dt;
        if self.left > 0.0 {
            return Next::Stay;
        }
        c.foam = Some(Foam::new(c.landing_spot(world)));
        Next::Go(Doing::Rest(Rest::for_secs(2.0)))
    }
}

impl Creature {
    /// Starts the hiccup, unless a pile is already on the floor or it is
    /// busy with something else. Returns whether it started.
    pub fn hiccup(&mut self) -> bool {
        match self.offer_hiccup() {
            Some(doing) => {
                self.go(doing);
                true
            }
            None => false,
        }
    }

    /// The hiccup, if it may hiccup now.
    pub(super) fn offer_hiccup(&self) -> Option<Doing> {
        let busy = !matches!(
            self.doing,
            Doing::Rest(_) | Doing::Stroll(_) | Doing::Doze(_)
        );
        if busy
            || !self.body.grounded()
            || self.foam.is_some()
            || self.toy.is_some()
            || !self.has_toy(ToyPlay::Hiccup)
        {
            return None;
        }
        Some(Doing::Hiccup(Hiccup {
            left: HICCUP_SECONDS,
        }))
    }

    /// Where the pile lands: to the side it faces, clear of its feet, and
    /// whole on the screen.
    fn landing_spot(&self, world: &World) -> f64 {
        let ppm = self.body.ppm();
        let x = self.body.middle() + self.body.side.sign() * FOAM_AWAY * ppm;
        let half = PILE_HALF * ppm;
        x.clamp(
            self.display_left(world) + half,
            self.display_right(world) - half,
        )
    }

    /// Left alone, the pile dries (whatever the jelly does, asleep or with
    /// the user away); the spot glints for a moment once clean, then is gone.
    pub(super) fn age_foam(&mut self, dt: f64) {
        let Some(pile) = &mut self.foam else {
            return;
        };
        pile.age += dt;
        match &mut pile.clean_for {
            None => pile.dry(dt, &mut self.dice),
            Some(glint) => {
                *glint += dt;
                if *glint >= GLINT_SECONDS {
                    self.foam = None;
                }
            }
        }
    }

    /// The user scrubbed `distance` points over the pile.
    pub fn wipe_suds(&mut self, distance: f64) {
        let meters = distance.abs() / self.body.ppm();
        self.wipe_meters(meters, distance != 0.0);
    }

    fn wipe_meters(&mut self, meters: f64, touched: bool) {
        let Some(pile) = &mut self.foam else {
            return;
        };
        if pile.clean_for.is_some() {
            return;
        }
        if touched {
            // Touched: it waits again before it dries, unless it already
            // does (then both clean it).
            pile.untouched = 0.0;
        }
        if pile.wipe(meters) {
            // Proud of the clean floor.
            self.react(Reaction::Done);
        }
    }

    /// The pile lies on the floor, not scrubbed clean yet.
    pub(super) fn foam_waiting(&self) -> bool {
        self.foam.is_some_and(|f| f.clean_for.is_none())
    }

    /// The user clicked the pile.
    pub fn tap_suds(&mut self) {
        self.wipe_meters(TAP_SHARE, true);
    }

    /// The pile: its middle (screen x), the foam bubbles left, and seconds
    /// since it landed. Wiped clean, none are left while the spot sparkles
    /// (the renderer pops them as they go).
    pub(super) fn foam_pile(&self) -> Option<(f64, u8, f64)> {
        let pile = self.foam?;
        let left = match pile.clean_for {
            Some(_) => 0,
            None => pile.left(),
        };
        Some((pile.x, left, pile.age))
    }
}
