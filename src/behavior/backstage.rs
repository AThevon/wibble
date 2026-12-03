//! Backstage: out of sight while the welcome runs (docs/creature.md,
//! "Backstage and arrival").
//!
//! The creature is not on the desktop while the welcome is filled in: it
//! waits out of sight (`Away`: invisible, deaf to reactions but modes, its window at
//! the spot it will arrive at), and now and then the app asks it for a
//! tiny peek at an edge of the welcome's screen (`Peek`): a bit of it
//! comes round the edge, looks a moment and ducks back, never more than
//! about a third of its body. Run again from Settings, it first burrows
//! out of sight (`Leaving`, the hide's burrow). With Reduce Motion a peek
//! fades in and out where it peeks. Which edge, where along it and when
//! are the app's (`app::welcome::peeks`); the window's cut at the edge too.

use glam::DVec2;

use super::doing::{Doing, Next};
use super::entrance::Then;
use super::hide::{Hidden, peek_origin};
use super::{Creature, Side, World};
use crate::creature::footprint::{Footprint, Rect};
use crate::creature::scene::{HideEdge, HidePhase};

/// Seconds of a peek: round the edge, the look, back.
pub const PEEK_RISE: f64 = 0.55;
pub const PEEK_HOLD: f64 = 1.35;
pub const PEEK_DUCK: f64 = 0.5;
pub const PEEK_SECONDS: f64 = PEEK_RISE + PEEK_HOLD + PEEK_DUCK;
/// How far out it comes at the top of a peek at a side, as the hide's
/// peek (0 its least, 1 its eyes over the edge): an eye round the edge.
const PEAK_SIDE: f64 = 0.3;

/// How far out the kind `id` comes at the bottom and the top, as the
/// hide's peek: the bit over its head and its eyes (the jelly's antenna,
/// Caillou's crystals), Tiggy's ears and the top of its eyes, Melow's
/// stem and the top of its glasses, Sprig's leaves and its bud (their
/// peek clip rides them up already). About a third of it at most.
pub fn peek_reach(id: &str) -> f64 {
    match id {
        "melow" => 0.3,
        "sprig" => 0.0,
        "tiggy" => 0.1,
        _ => 0.7,
    }
}
/// Out of sight at the bottom and the top, meters past the edge, beyond
/// what its own clip raises it (a peek clip rides it up to 0.32 m).
const OUT_DEEP: f64 = 0.4;
/// Out of sight past a side, meters from its middle to the edge (its arms
/// and its lean round the edge included).
const OUT_SIDE: f64 = 0.62;
/// A box round what a peek may show, meters: how far into the screen,
/// and how wide along the edge.
const SHOWS_DEEP: f64 = 0.62;
const SHOWS_WIDE: f64 = 0.9;

/// Out of sight while the welcome runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Backstage {
    /// Where it will arrive, its window origin's x: it waits there.
    pub(super) home: f64,
    /// How far out it comes at the bottom and the top (`peek_reach`).
    pub(super) reach: f64,
    pub(super) part: Part,
    /// Its way in, asked for in the middle of a peek: once out of sight.
    pub(super) then: Option<Then>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Part {
    /// Burrowing out of sight first (run again from Settings).
    Leaving(Hidden),
    /// Out of sight.
    Away,
    Peek(Peek),
}

/// A tiny peek at an edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Peek {
    pub(super) edge: HideEdge,
    /// Its origin's x (the bottom, the top) or its height over the floor
    /// (a side), points.
    pub(super) along: f64,
    pub(super) since: f64,
    /// Reduce Motion: it fades in and out where it peeks.
    pub(super) fade: bool,
    /// Asked to duck back early, at this many seconds.
    pub(super) duck_at: Option<f64>,
}

fn smooth(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// What shows over the creature's origin, points: its body's top or what
/// is over its head, the higher.
fn top_of(fp: &Footprint) -> f64 {
    let body = fp.body.y + fp.body.height;
    let over = fp.hit[1].y + fp.hit[1].height;
    body.max(over) - fp.origin.y
}

/// The height of the pivot it turns about to hang upside down at the top,
/// points over its origin: the middle of its window, so all of it stays
/// in its window (the motion engine turns it there, `motion`).
pub fn top_pivot(fp: &Footprint) -> f64 {
    fp.window.y / 2.0
}

/// The visible top edge, points over the floor.
fn top_edge(world: &World, fp: &Footprint) -> f64 {
    world.top + fp.ceiling.y
}

/// Where its window origin is for a peek at `edge`, `along` it, `out`
/// from 0 (out of sight) to 1 (the top of the peek).
/// `reach`: how far out at the bottom and the top (`peek_reach`).
pub fn peek_at(
    edge: HideEdge,
    along: f64,
    out: f64,
    reach: f64,
    world: &World,
    fp: &Footprint,
) -> DVec2 {
    let ppm = fp.points_per_meter;
    let out = out.clamp(0.0, 1.0);
    let lerp = |a: DVec2, b: DVec2| a + (b - a) * out;
    match edge {
        HideEdge::Bottom => {
            let peak = peek_origin(edge, world, fp, reach, along, 0.0);
            let gone = DVec2::new(peak.x, -(top_of(fp) + OUT_DEEP * ppm));
            lerp(gone, peak)
        }
        HideEdge::Left | HideEdge::Right => {
            let peak = peek_origin(edge, world, fp, PEAK_SIDE, 0.0, along);
            let middle = fp.body.center_x();
            let gone_x = match edge {
                HideEdge::Left => world.left + fp.wall_left.x - OUT_SIDE * ppm - middle,
                _ => world.right + fp.wall_right.x + OUT_SIDE * ppm - middle,
            };
            lerp(DVec2::new(gone_x, peak.y), peak)
        }
        HideEdge::Top => {
            // Upside down, its feet over the edge as deep as the bottom's
            // peek is under the floor.
            let bottom = peek_origin(HideEdge::Bottom, world, fp, reach, along, 0.0);
            let feet = top_edge(world, fp) - bottom.y;
            let peak = DVec2::new(bottom.x, feet - 2.0 * top_pivot(fp));
            let gone = DVec2::new(
                bottom.x,
                top_edge(world, fp) + top_of(fp) + OUT_DEEP * ppm - 2.0 * top_pivot(fp),
            );
            lerp(gone, peak)
        }
    }
}

/// The box (x on screen, y over the floor) a peek at `edge`, `along` it,
/// may show anything in: the app keeps it off the welcome's window.
pub fn peek_box(edge: HideEdge, along: f64, world: &World, fp: &Footprint) -> Rect {
    let ppm = fp.points_per_meter;
    let (deep, wide) = (SHOWS_DEEP * ppm, SHOWS_WIDE * ppm);
    let middle = |x: f64| x + fp.body.center_x();
    match edge {
        HideEdge::Bottom => {
            let x = middle(along.clamp(world.left, world.right));
            Rect::new(x - wide / 2.0, 0.0, wide, deep)
        }
        HideEdge::Top => {
            let x = middle(along.clamp(world.left, world.right));
            Rect::new(x - wide / 2.0, top_edge(world, fp) - deep, wide, deep)
        }
        HideEdge::Left => {
            let x = world.left + fp.wall_left.x;
            Rect::new(x, along, deep, top_of(fp))
        }
        HideEdge::Right => {
            let x = world.right + fp.wall_right.x;
            Rect::new(x - deep, along, deep, top_of(fp))
        }
    }
}

impl Peek {
    /// How far out it is now, 0 .. 1.
    fn out(&self) -> f64 {
        let t = self.since;
        let duck = self.duck_at.unwrap_or(PEEK_RISE + PEEK_HOLD);
        let rising = smooth(t / PEEK_RISE);
        if t < duck {
            return rising;
        }
        // Back from wherever it was when it ducked.
        let from = smooth(duck / PEEK_RISE);
        from * (1.0 - smooth((t - duck) / PEEK_DUCK))
    }

    fn over(&self) -> bool {
        let duck = self.duck_at.unwrap_or(PEEK_RISE + PEEK_HOLD);
        self.since >= duck + PEEK_DUCK
    }

    /// How opaque it is, 0 .. 1: fading in and out with Reduce Motion.
    fn opacity(&self) -> f64 {
        if !self.fade {
            return 1.0;
        }
        let duck = self.duck_at.unwrap_or(PEEK_RISE + PEEK_HOLD);
        let t = self.since;
        if t < duck {
            (t / super::hide::FADE).min(1.0)
        } else {
            (1.0 - (t - duck) / super::hide::FADE).max(0.0)
        }
    }
}

impl Backstage {
    pub(super) fn is_peeking(&self) -> bool {
        matches!(self.part, Part::Peek(_))
    }

    pub fn step(&mut self, c: &mut Creature, dt: f64, world: &World) -> Next {
        c.body.vel = DVec2::ZERO;
        c.caught = None;
        let fp = c.body.footprint;
        match &mut self.part {
            Part::Leaving(hidden) => {
                let _ = hidden.step(c, dt, world);
                if hidden.phase != HidePhase::Leaving {
                    self.part = Part::Away;
                    c.body.pos = DVec2::new(self.home, 0.0);
                }
            }
            Part::Away => c.body.pos = DVec2::new(self.home, 0.0),
            Part::Peek(peek) => {
                peek.since += dt;
                if peek.over() {
                    self.part = Part::Away;
                    c.body.pos = DVec2::new(self.home, 0.0);
                    if let Some(then) = self.then {
                        return Next::Go(c.entrance(then.spot, then.arrival, world, then.reduced));
                    }
                    return Next::Stay;
                }
                let out = if peek.fade { 1.0 } else { peek.out() };
                c.body.pos = peek_at(peek.edge, peek.along, out, self.reach, world, &fp);
                c.body.side = match peek.edge {
                    HideEdge::Left => Side::Right,
                    HideEdge::Right => Side::Left,
                    // Toward the middle of the screen.
                    HideEdge::Bottom | HideEdge::Top => {
                        Side::of((world.left + world.right) / 2.0 - c.body.pos.x)
                    }
                };
                c.body.turn = c.body.side.sign();
            }
        }
        Next::Stay
    }

    /// How opaque its window is now, 0 .. 1.
    pub fn opacity(&self) -> f64 {
        match self.part {
            Part::Leaving(hidden) => hidden.opacity(),
            Part::Away => 0.0,
            Part::Peek(peek) => peek.opacity(),
        }
    }

    /// The edge it shows at, how it is there and how far out, for the
    /// scene (out of sight: the bottom, not out at all).
    pub fn scene_hide(&self) -> (HideEdge, HidePhase, f64, f64) {
        match self.part {
            Part::Leaving(hidden) => (hidden.edge, hidden.phase, hidden.since, hidden.peek),
            Part::Away => (HideEdge::Bottom, HidePhase::Peeking, 0.0, 0.0),
            Part::Peek(peek) => {
                let look = smooth((peek.since - PEEK_RISE) / 0.4);
                (
                    peek.edge,
                    HidePhase::Peeking,
                    peek.since,
                    if peek.fade { 1.0 } else { peek.out() * look },
                )
            }
        }
    }

    /// The edge its window is cut at now, if any.
    pub fn cut(&self) -> Option<HideEdge> {
        match self.part {
            Part::Leaving(hidden) => Some(hidden.edge),
            Part::Away => None,
            Part::Peek(peek) => Some(peek.edge),
        }
    }
}

impl Creature {
    /// Out of sight while the welcome runs, waiting at `home` (its window
    /// origin's x, where it will arrive); it peeks as far as `reach`
    /// (`peek_reach` of its kind). `leave`: it is on the desktop and
    /// burrows out of sight first (a fade with `reduced`); otherwise it is
    /// gone at once (a first launch: never seen before it arrives).
    pub fn go_backstage(&mut self, home: f64, reach: f64, leave: bool, reduced: bool) {
        self.caught = None;
        self.hoop.forget();
        self.body.vel = DVec2::ZERO;
        self.just_arrived = false;
        let part = match self.doing {
            Doing::Backstage(b) => b.part,
            // Hiding at an edge already: out of sight from there.
            Doing::Hide(_) => Part::Away,
            _ if leave => {
                let from = self.body.pos;
                Part::Leaving(Hidden::new(HideEdge::Bottom, from, reduced, f64::INFINITY))
            }
            _ => Part::Away,
        };
        if part == Part::Away {
            self.body.pos = DVec2::new(home, 0.0);
            self.last_pos = self.body.pos;
        }
        self.go(Doing::Backstage(Backstage {
            home,
            reach,
            part,
            then: None,
        }));
    }

    /// Where it waits backstage now (another screen, the welcome moved).
    pub fn set_backstage_home(&mut self, home: f64) {
        if let Doing::Backstage(b) = &mut self.doing {
            b.home = home;
        }
    }

    /// A tiny peek at `edge`, `along` it (its origin's x at the bottom
    /// and the top, its height over the floor at a side), with Reduce
    /// Motion a fade: only while it waits out of sight. Whether it peeks.
    pub fn peek_from(&mut self, edge: HideEdge, along: f64, reduced: bool) -> bool {
        let Doing::Backstage(b) = &mut self.doing else {
            return false;
        };
        if b.part != Part::Away {
            return false;
        }
        b.part = Part::Peek(Peek {
            edge,
            along,
            since: 0.0,
            fade: reduced,
            duck_at: None,
        });
        true
    }

    /// The peek under way ducks back now (the user started typing).
    pub fn duck(&mut self) {
        if let Doing::Backstage(Backstage {
            part: Part::Peek(peek),
            ..
        }) = &mut self.doing
            && peek.duck_at.is_none_or(|at| peek.since < at)
        {
            peek.duck_at = Some(peek.since.min(PEEK_RISE + PEEK_HOLD));
        }
    }

    /// Out of sight or peeking while the welcome runs.
    pub fn is_backstage(&self) -> bool {
        matches!(self.doing, Doing::Backstage(_))
    }

    /// Backstage and all out of sight: neither burrowing away first nor
    /// peeking.
    pub fn is_away_backstage(&self) -> bool {
        matches!(
            self.doing,
            Doing::Backstage(Backstage {
                part: Part::Away,
                ..
            })
        )
    }

    /// A peek is under way.
    pub fn is_peeking(&self) -> bool {
        matches!(
            self.doing,
            Doing::Backstage(Backstage {
                part: Part::Peek(_),
                ..
            })
        )
    }
}
