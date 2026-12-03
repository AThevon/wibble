//! What the creature holds, drawn on it: up to three sheets of paper where
//! its kind holds things, the first one showing what it is (a small picture
//! when there is one), and how many it holds on a small paper pebble.
//! Sheets dropped on it fly to it one after the other and land with a small
//! thump, the number counting up. The paper is light whatever the Mac's
//! appearance: it lies on the desktop, not on a surface of the app.
//!
//! Each kind holds its own way ([`Style`]), read from what its asset has:
//! afloat in the window of a jelly's belly, by a corner in a tiggy's jaws,
//! under a melow's arm, between a sprig's leaves, in a caillou's mitten, in
//! the hand of any other. The way the sheets fly in, land and rest follows
//! it, timed on the clip its catch plays (`motion::director::CARRY_CLIPS`).
//! The geometry and the poses are pure (window points, y up, as the
//! footprint); the drawing is Core Graphics, in a view of its own over the
//! creature's Metal drawing ([`HeldView`]).

use std::cell::RefCell;
use std::rc::Rc;

use glam::DVec2;
use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAutoresizingMaskOptions, NSBitmapImageRep, NSGraphicsContext, NSView};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGContext, CGImage, CGLineCap, CGLineJoin, CGMutablePath, CGPath};
use objc2_foundation::{NSData, NSPoint, NSRect};

use crate::creature::footprint::{Footprint, Rect};
use crate::module::carry::Sheet;
use crate::ui::design::color::Rgb;
use crate::ui::design::elevation::Elevation;
use crate::ui::design::palette::{self, Mode, Palette, Token};
use crate::ui::design::pebble::{self, Radii};
use crate::ui::design::thought;

/// A sheet, in meters: a page held by a creature 0.7 m tall.
const SHEET_M: (f64, f64) = (0.19, 0.24);
/// The narrowest a sheet is drawn, points, however small the creature.
const SHEET_MIN: f64 = 16.0;
/// A sheet's width at the usual size (150 points per meter), points: the
/// number's pebble is its full size from there up.
const SHEET_USUAL: f64 = 28.5;
/// The most sheets drawn at rest.
pub const SHEETS: usize = 3;
/// The most sheets drawn flying in; the others come with the last.
pub const FLYING: usize = 8;
/// The least the pointer's target is across, points, and the most of the
/// body's width it takes: the creature itself stays easy to pick up.
pub const TARGET_MIN: f64 = 20.0;
pub const TARGET_MOST: f64 = 0.4;
/// The thump after a landing, seconds.
const POP: f64 = 0.3;
/// A fumbled landing's shiver (a mitten's), seconds.
const SHIVER: f64 = 0.5;
/// The ring a sheet leaves on the window of a belly as it goes in, seconds.
const RING: f64 = 0.42;
/// Coming into sight without a flight, seconds.
const APPEAR: f64 = 0.2;
/// The number's pebble.
const PILL: f64 = 17.0;
/// The largest number written; more reads "99+".
const MOST: usize = 99;

/// What is drawn of what it holds.
#[derive(Clone, Debug)]
pub struct Look {
    pub count: usize,
    pub first: Sheet,
    /// A picture of the first one.
    pub thumb: Option<Retained<CGImage>>,
}

impl Look {
    /// The picture in the PNG at `path`, if it reads.
    pub fn thumb_at(path: &std::path::Path) -> Option<Retained<CGImage>> {
        let bytes = std::fs::read(path).ok()?;
        NSBitmapImageRep::imageRepWithData(&NSData::with_bytes(&bytes))?.CGImage()
    }
}

/// How a kind holds what it is given: read from what its asset has, never
/// from its id (`creature_view::grip_of`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    /// In the hand that leads, a little over it; any kind holds so.
    #[default]
    Hand,
    /// Afloat in the window of its belly (a jelly's `film_center`), small,
    /// rocking slowly; the number sits on the rim like a bubble.
    Belly,
    /// By its top, in its jaws (the `socket_mouth` of a kind with a tail
    /// tip): the sheets hang under its chin and swing as it moves.
    Jaws,
    /// Tucked under its arm, leaning out (the hand of a kind with glasses).
    Arm,
    /// Slipped between its two leaves (`socket_leaf_L` and `_R`), tipping
    /// as they do.
    Leaves,
    /// Clutched in a mitten against its side (`socket_palm_*`).
    Mitten,
}

/// Where it holds this frame, as the motion put it: window points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grip {
    pub style: Style,
    /// The point it holds at (a hand, its mouth, the middle of its window
    /// or of its two leaves).
    pub at: DVec2,
    /// How what holds leans, radians, counter-clockwise (the line of its
    /// two leaves); 0 for a single point.
    pub lean: f64,
    /// Where it catches, when that is not where it then holds: the hand
    /// that leads, for a kind that tucks things under its other arm or
    /// bats them out of the air before it takes them in its jaws.
    pub catch: Option<DVec2>,
}

/// What it holds at rest: the middle of the lot, how big and how turned,
/// and where its number goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rest {
    pub style: Style,
    pub at: DVec2,
    pub scale: f64,
    /// Radians, counter-clockwise.
    pub tilt: f64,
    /// The number's middle, from `at`.
    pub number: DVec2,
    /// Where a sheet that flies in lands, and how turned: `at` and `tilt`
    /// unless it catches with one hand and holds elsewhere.
    pub catch: DVec2,
    pub catch_tilt: f64,
    /// Where several sheets land when that is on the floor before it (a
    /// kind that pounces on the pile, then takes it in its jaws).
    pub pile: Option<DVec2>,
}

fn turned(v: DVec2, angle: f64) -> DVec2 {
    let (sin, cos) = angle.sin_cos();
    DVec2::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
}

/// How what it holds rests for `grip` (none: at its footprint's carry
/// point), facing right (`side` 1) or left (-1), or between the two while
/// it turns round ([`turn`]), `clock` seconds on: afloat, hanging, tucked,
/// as its [`Style`] says. `still` (Reduce Motion, asleep) takes the drift
/// out: it rests where it is.
pub fn rest(footprint: &Footprint, grip: Option<Grip>, side: f64, clock: f64, still: bool) -> Rest {
    let (w, h) = sheet_size(footprint);
    let right = side >= 0.0;
    let live = if still { 0.0 } else { 1.0 };
    let corner = |scale: f64| DVec2::new(w / 2.0 - 1.0, h / 2.0 + 1.0) * scale;
    let Some(grip) = grip else {
        let at = footprint.facing(footprint.carry, right) + DVec2::new(0.0, h * 0.2);
        return Rest {
            style: Style::Hand,
            at,
            scale: 1.0,
            tilt: 0.0,
            number: corner(1.0),
            catch: at,
            catch_tilt: 0.0,
            pile: None,
        };
    };
    // Under an arm on the side `out` (1 right, -1 left): between the arm
    // and the body, leaning out, the hand showing under its low corner.
    let arm = |hand: DVec2, out: f64| (hand + DVec2::new(-out * w * 0.3, h * 0.6), -0.3 * out);
    let mut pile = None;
    let (at, scale, tilt, number) = match grip.style {
        Style::Hand => (grip.at + DVec2::new(0.0, h * 0.2), 1.0, 0.0, corner(1.0)),
        Style::Belly => {
            // It floats in there: a slow bob and a slow rock, never in step.
            let drift = DVec2::new((1.3 * clock).sin() * 1.4, (0.9 * clock + 1.0).sin() * 1.8);
            let rim = DVec2::new(0.112, -0.108) * footprint.points_per_meter;
            (
                grip.at + drift * live,
                0.76,
                0.05 + 0.13 * (0.7 * clock).sin() * live,
                rim - drift * live,
            )
        }
        Style::Jaws => {
            // Held by its top edge: the lot hangs under the mouth, a
            // little askew, and sways.
            let scale = 0.9;
            let tilt = -0.16 * side + 0.045 * (1.7 * clock).sin() * live;
            let hang = turned(DVec2::new(0.0, -h * 0.44 * scale), tilt);
            // Several land on the floor where it pounces.
            let strike = footprint.facing(footprint.strike, right);
            pile = Some(DVec2::new(strike.x, h * 0.5 * scale + 3.0));
            (
                grip.at + hang,
                scale,
                tilt,
                turned(DVec2::new(side * w * 0.5, -h * 0.5) * scale, tilt),
            )
        }
        Style::Arm => {
            // Under the arm that does not lead (its gestures are the
            // other hand's), when it catches with the one that does.
            let scale = 0.95;
            let out = if grip.catch.is_some() { -side } else { side };
            let (at, tilt) = arm(grip.at, out);
            (
                at,
                scale,
                tilt,
                turned(
                    DVec2::new(out * (w / 2.0 - 1.0), h / 2.0 + 1.0) * scale,
                    tilt,
                ),
            )
        }
        Style::Leaves => {
            let scale = 0.8;
            let tilt = grip.lean.clamp(-0.5, 0.5);
            (
                grip.at + DVec2::new(0.0, h * 0.06),
                scale,
                tilt,
                turned(corner(scale), tilt),
            )
        }
        Style::Mitten => {
            // Held up from under, out past its side: the mitten shows
            // below the lot, which stays clear of its face.
            let scale = 0.92;
            let tilt = 0.1 * side;
            (
                grip.at + DVec2::new(side * w * 0.3, h * 0.42),
                scale,
                tilt,
                turned(
                    DVec2::new(side * (w / 2.0 - 1.0), h / 2.0 + 1.0) * scale,
                    tilt,
                ),
            )
        }
    };
    let (catch, catch_tilt) = match (grip.style, grip.catch) {
        // Received on the raised palm, over it.
        (Style::Arm, Some(hand)) => (hand + DVec2::new(-side * w * 0.1, h * 0.42), -0.12 * side),
        // Batted out of the air: on its paw, askew.
        (Style::Jaws, Some(paw)) => (paw + DVec2::new(0.0, h * 0.12), 0.5 * side),
        _ => (at, tilt),
    };
    Rest {
        style: grip.style,
        at,
        scale,
        tilt,
        number,
        catch,
        catch_tilt,
        pile,
    }
}

/// How fast it changes hands as it turns round, per second: what it holds
/// leans and its number changes side over a third of a second, not in
/// one frame.
const TURN: f64 = 6.0;

/// The side it holds on `dt` seconds later, as it faces `right` or left:
/// from `side` (-1 .. 1) toward 1 or -1.
pub fn turn(side: f64, right: bool, dt: f64) -> f64 {
    let wanted = if right { 1.0 } else { -1.0 };
    side + (wanted - side).clamp(-dt.max(0.0) * TURN, dt.max(0.0) * TURN)
}

/// How the sheets of a drop come in: timed on the clip the catch plays
/// (`motion::director::CARRY_CLIPS`), so the first lands as the kind's
/// gesture meets it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timing {
    /// Seconds a sheet waits where it was dropped before it leaves.
    pub wait: f64,
    /// A sheet's flight, seconds, and the gap between two.
    pub fly: f64,
    pub gap: f64,
    /// How hard a landing thumps (the lot swells by this much).
    pub thump: f64,
    /// What was caught away from where it is held stays there this long,
    /// then is brought there in this long, seconds.
    pub shown: f64,
    pub tuck: f64,
}

/// The timing of a drop of one thing, or of `many`, for `style`.
pub fn timing(style: Style, many: bool) -> Timing {
    let (wait, fly, gap, thump, shown, tuck) = match (style, many) {
        // `idle_hop`: caught at the top of its hop; `come_back_tada`.
        (Style::Belly, false) => (0.08, 0.36, 0.06, 0.2, 0.0, 0.0),
        (Style::Belly, true) => (0.0, 0.34, 0.07, 0.2, 0.0, 0.0),
        // `swat` taps at 0.3 s: batted, then snatched; `pounce_catch`:
        // pinned on the floor at once, kept under its paws while it
        // gloats, in its jaws as it sits back up.
        (Style::Jaws, false) => (0.08, 0.22, 0.05, 0.22, 0.12, 0.2),
        (Style::Jaws, true) => (0.0, 0.22, 0.05, 0.22, 1.15, 0.35),
        // `lazy_high_five` meets it at 0.67 s; `finger_guns` fires at
        // 0.47 s: shown in the hand, then brought down and across.
        (Style::Arm, false) => (0.15, 0.52, 0.09, 0.08, 0.2, 0.5),
        (Style::Arm, true) => (0.0, 0.47, 0.09, 0.08, 0.3, 0.5),
        // `leaf_high_five` slaps at 0.63 s; `perk_up` springs up at once.
        (Style::Leaves, false) => (0.08, 0.55, 0.1, 0.1, 0.0, 0.0),
        (Style::Leaves, true) => (0.0, 0.5, 0.1, 0.1, 0.0, 0.0),
        // `delighted_bristle` flashes at 0.23 s; `happy_glow` hugs.
        (Style::Mitten, false) => (0.0, 0.3, 0.07, 0.18, 0.0, 0.0),
        (Style::Mitten, true) => (0.0, 0.34, 0.07, 0.18, 0.0, 0.0),
        (Style::Hand, _) => (0.0, 0.34, 0.06, 0.16, 0.0, 0.0),
    };
    Timing {
        wait,
        fly,
        gap,
        thump,
        shown,
        tuck,
    }
}

/// What moves what it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Anim {
    /// `coming` things dropped at `from` fly to where it holds, `before`
    /// held already; from the time `at`.
    Arrive {
        from: DVec2,
        at: f64,
        before: usize,
        coming: usize,
    },
    /// It comes into sight where it is held.
    Appear { at: f64 },
}

/// One sheet in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fly {
    pub at: DVec2,
    pub scale: f64,
    /// Radians.
    pub turn: f64,
}

/// What is drawn at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// The middle of the sheets at rest.
    pub at: DVec2,
    pub scale: f64,
    /// Radians, counter-clockwise.
    pub tilt: f64,
    pub alpha: f64,
    /// The number written (none under 2), and its middle from `at`.
    pub number: usize,
    pub number_at: DVec2,
    /// The sheets at rest, [`SHEETS`] at most.
    pub resting: usize,
    pub flying: [Option<Fly>; FLYING],
    /// The ring a sheet left going into the window of a belly: how far it
    /// has spread, 0 .. 1.
    pub ring: Option<f64>,
    /// The animation is over.
    pub done: bool,
}

fn smooth(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Where the sheets of a drop land, and how turned: where it catches,
/// which is where it holds for most. `coming` on top of `before`: several
/// land on the floor before a kind that pounces on them, and what joins a
/// lot already held goes straight to it.
fn landing(rest: &Rest, before: usize, coming: usize) -> (DVec2, f64) {
    match rest.pile {
        Some(pile) if coming > 1 => (pile, 0.0),
        _ if before > 0 => (rest.at, rest.tilt),
        _ => (rest.catch, rest.catch_tilt),
    }
}

/// The `i`th sheet `u` of its way from `from` to where it lands (`at`,
/// turned `tilt`), the way of `to`'s style: a tumble into a belly, a snatch
/// into jaws, a lazy lob to an arm, a leaf's fall between leaves, an arc
/// into a hand. It ends there at the lot's size.
fn flight(from: DVec2, to: &Rest, (at, tilt): (DVec2, f64), u: f64, i: usize) -> Fly {
    let to = &Rest { at, tilt, ..*to };
    let u = u.clamp(0.0, 1.0);
    let odd = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
    let span = from.distance(to.at);
    let arc = |e: f64, lift: f64| {
        let control = (from + to.at) / 2.0 + DVec2::new(0.0, lift);
        from * (1.0 - e) * (1.0 - e) + control * 2.0 * e * (1.0 - e) + to.at * e * e
    };
    let grow = |e: f64, big: f64| big + (to.scale - big) * e;
    match to.style {
        Style::Belly => {
            // Up, then down into the window, tumbling, smaller as it goes in.
            let e = smooth(u);
            Fly {
                at: arc(e, 34.0 + 0.25 * span),
                scale: grow(e * e, 1.2),
                turn: to.tilt + odd * 1.9 * (1.0 - e),
            }
        }
        Style::Jaws => {
            // Snatched: slow off the mark, then gone into its jaws.
            let e = u * u * u;
            Fly {
                at: arc(e, 8.0),
                scale: grow(e, 1.2),
                turn: to.tilt + odd * 0.5 * (1.0 - e),
            }
        }
        Style::Arm => {
            // A lazy lob, turning over once on its way.
            let e = smooth(u);
            Fly {
                at: arc(e, 52.0 + 0.3 * span),
                scale: grow(e, 1.2),
                turn: to.tilt + odd * 1.1 * (1.0 - e),
            }
        }
        Style::Leaves => {
            // A leaf's fall: side to side, less and less, tipping with it.
            let e = smooth(u);
            let swing = (3.0 * std::f64::consts::PI * u).sin() * (1.0 - u);
            Fly {
                at: arc(e, 18.0) + DVec2::new(16.0 * swing * odd, 0.0),
                scale: grow(e, 1.15),
                turn: to.tilt * e - 0.45 * swing * odd,
            }
        }
        Style::Hand | Style::Mitten => {
            let e = smooth(u);
            Fly {
                at: arc(e, 30.0 + 0.25 * span),
                scale: grow(e, 1.25),
                turn: to.tilt + odd * 0.42 * (1.0 - e),
            }
        }
    }
}

/// The thump `u` seconds after a landing: up at once by `by`, then settling.
fn thump(u: f64, by: f64) -> f64 {
    if !(0.0..POP).contains(&u) {
        return 1.0;
    }
    1.0 + by * (-9.0 * u).exp() * (20.0 * u).cos()
}

/// A fumbled landing, `u` seconds after it: the lot shivers in a mitten
/// that nearly dropped it. Radians.
fn shiver(u: f64) -> f64 {
    if !(0.0..SHIVER).contains(&u) {
        return 0.0;
    }
    0.16 * (-7.0 * u).exp() * (40.0 * u).sin()
}

/// What is drawn at `now` of `count` things resting as `rest` says, under
/// `anim`. With `reduced` (Reduce Motion) nothing flies: it fades in where
/// it is.
pub fn pose(anim: Option<Anim>, now: f64, rest: &Rest, count: usize, reduced: bool) -> Pose {
    let still = Pose {
        at: rest.at,
        scale: rest.scale,
        tilt: rest.tilt,
        alpha: 1.0,
        number: count,
        number_at: rest.number,
        resting: count.min(SHEETS),
        flying: [None; FLYING],
        ring: None,
        done: true,
    };
    let appear = |at: f64, scaled: bool| {
        let u = ((now - at) / APPEAR).clamp(0.0, 1.0);
        Pose {
            alpha: smooth(u),
            scale: rest.scale * if scaled { 0.8 + 0.2 * smooth(u) } else { 1.0 },
            done: u >= 1.0,
            ..still
        }
    };
    match anim {
        None => still,
        Some(Anim::Appear { at }) => appear(at, !reduced),
        Some(Anim::Arrive { at, .. }) if reduced => appear(at, false),
        Some(Anim::Arrive {
            from,
            at,
            before,
            coming,
        }) => {
            let t = now - at;
            let drawn = coming.clamp(1, FLYING);
            let timing = timing(rest.style, coming > 1);
            let (catch, catch_tilt) = landing(rest, before, coming);
            let tucks = catch != rest.at;
            // The lot `tuck` of its way from where it was caught to where
            // it is held (the same place for most). From a hand held up
            // it comes down that side first, then across, under its face;
            // its number changes side as it goes.
            let between = |tuck: f64| {
                let elbow = if catch.y > rest.at.y {
                    DVec2::new(catch.x, rest.at.y)
                } else {
                    (catch + rest.at) / 2.0
                };
                let (a, b) = (catch.lerp(elbow, tuck), elbow.lerp(rest.at, tuck));
                let mirrored = if tucks && rest.style == Style::Arm {
                    -rest.number.x
                } else {
                    rest.number.x
                };
                Pose {
                    at: a.lerp(b, tuck),
                    tilt: catch_tilt + (rest.tilt - catch_tilt) * tuck,
                    number_at: DVec2::new(
                        mirrored + (rest.number.x - mirrored) * tuck,
                        rest.number.y,
                    ),
                    ..still
                }
            };
            // What a landing `u` seconds ago still does to the lot at rest.
            let landed = |u: f64| {
                let over = POP.max(match rest.style {
                    Style::Mitten => SHIVER,
                    Style::Belly => RING,
                    _ if tucks => timing.shown + timing.tuck,
                    _ => 0.0,
                });
                // Caught, shown a moment where it was, then brought to
                // where it is held.
                let tuck = if tucks {
                    smooth((u - timing.shown) / timing.tuck)
                } else {
                    1.0
                };
                let lot = between(tuck);
                Pose {
                    scale: rest.scale * thump(u, timing.thump),
                    tilt: lot.tilt
                        + if rest.style == Style::Mitten {
                            shiver(u)
                        } else {
                            0.0
                        },
                    ring: (rest.style == Style::Belly && (0.0..RING).contains(&u))
                        .then(|| u / RING),
                    done: u >= over,
                    ..lot
                }
            };
            let leaves = |i: usize| timing.wait + i as f64 * timing.gap;
            let lands = |i: usize| leaves(i) + timing.fly;
            let mut flying = [None; FLYING];
            let mut landed_now = 0;
            let mut last_landing = None;
            for (i, slot) in flying.iter_mut().enumerate().take(drawn) {
                if t >= lands(i) {
                    landed_now += 1;
                    last_landing = Some(lands(i));
                } else if t >= leaves(i) || i == 0 {
                    // The first one shows at once where it fell, the
                    // others as their turn comes.
                    let u = (t - leaves(i)) / timing.fly;
                    *slot = Some(flight(from, rest, (catch, catch_tilt), u, i));
                }
            }
            // The last one drawn brings those that were not.
            let number = if landed_now == drawn {
                before + coming
            } else {
                before + landed_now
            };
            // What it held already goes to where the first one lands, to
            // meet it.
            let meeting = between(1.0 - smooth(t / lands(0)));
            let settling = last_landing.map_or(meeting, |at| landed(t - at));
            Pose {
                number,
                resting: number.min(SHEETS),
                flying,
                done: landed_now == drawn && settling.done,
                ..settling
            }
        }
    }
}

/// `pose` kept in `bounds` (the window, in its points): what rests, its
/// number and each sheet in the air are moved in rather than cut by its
/// edge, and what rests and its number stay over `floor` (the ground: the
/// window goes on under it, off the screen's bottom). `size` is a sheet's.
pub fn kept_in(pose: Pose, size: (f64, f64), bounds: Rect, floor: f64) -> Pose {
    // Half of what a sheet turned by `turn` at `scale` covers, and room
    // for its shadow and its edge.
    let half = |scale: f64, turn: f64| {
        let (sin, cos) = (turn.sin().abs(), turn.cos().abs());
        DVec2::new(
            (size.0 * cos + size.1 * sin) * scale / 2.0 + 2.0,
            (size.0 * sin + size.1 * cos) * scale / 2.0 + 3.0,
        )
    };
    let within = |at: DVec2, half: DVec2, low: f64| {
        let (left, right) = (bounds.x + half.x, bounds.x + bounds.width - half.x);
        let (bottom, top) = (low + half.y, bounds.y + bounds.height - half.y);
        DVec2::new(
            at.x.min(right).max(left.min(right)),
            at.y.min(top).max(bottom.min(top)),
        )
    };
    let low = bounds.y.max(floor);
    let at = within(pose.at, half(pose.scale, pose.tilt), low);
    let pill = DVec2::splat(PILL / 2.0 + 3.0);
    let number_at = within(at + pose.number_at, pill, low) - at;
    let mut flying = pose.flying;
    for fly in flying.iter_mut().flatten() {
        fly.at = within(fly.at, half(fly.scale, fly.turn), bounds.y);
    }
    Pose {
        at,
        number_at,
        flying,
        ..pose
    }
}

/// A sheet's width and height in points for `footprint`.
pub fn sheet_size(footprint: &Footprint) -> (f64, f64) {
    let wide = (SHEET_M.0 * footprint.points_per_meter).max(SHEET_MIN);
    (wide, wide * SHEET_M.1 / SHEET_M.0)
}

/// How fast what it holds catches up with its hand, per second.
const FOLLOW: f64 = 16.0;

/// Where what it holds is `dt` seconds later, held at `at` while its hand
/// went to `target`: it catches up, a little late, and never trails for
/// less than a twentieth of a point.
pub fn follow(at: Option<DVec2>, target: DVec2, dt: f64) -> DVec2 {
    match at {
        Some(at) if at.distance(target) > 0.05 => {
            at + (target - at) * (1.0 - (-dt.max(0.0) * FOLLOW).exp())
        }
        _ => target,
    }
}

/// What it holds as it is carried about: `rest` moved to `at` (where it
/// has caught up to, [`follow`]), swung by how far it trails (`lag`, to
/// where it should be), and held out `offer` of the way (0 .. 1) to the
/// pointer that comes for it. In its jaws it is not held out: it is
/// gripped a little tighter.
pub fn carried(rest: &Rest, at: DVec2, lag: DVec2, offer: f64) -> Rest {
    // What hangs swings more than what is held.
    let loose = match rest.style {
        Style::Jaws => 0.035,
        Style::Belly => 0.0,
        _ => 0.012,
    };
    let swing = (lag.x * loose).clamp(-0.5, 0.5);
    let (lift, swell) = match rest.style {
        Style::Jaws => (-1.0, 1.0),
        _ => (3.0, 1.05),
    };
    Rest {
        at: at + DVec2::new(0.0, lift * offer),
        scale: rest.scale * (1.0 + (swell - 1.0) * offer),
        tilt: rest.tilt + swing,
        catch: rest.catch + (at - rest.at),
        catch_tilt: rest.catch_tilt + swing,
        ..*rest
    }
}

/// What the pointer takes as "what it holds", around `at`: the sheets as
/// they are drawn (`scale`) and a little round them, [`TARGET_MIN`] across
/// at least, but never more than [`TARGET_MOST`] of a body `body` wide:
/// held on its belly or under its chin, it leaves most of the creature
/// to be picked up by.
pub fn target(at: DVec2, sheet: (f64, f64), scale: f64, body: f64) -> Rect {
    let most = (body * TARGET_MOST).max(12.0);
    let wide = (sheet.0 * scale + 6.0).max(TARGET_MIN).min(most);
    let high = (sheet.1 * scale + 6.0).max(TARGET_MIN).min(most * 1.25);
    Rect::new(at.x - wide / 2.0, at.y - high / 2.0, wide, high)
}

/// The paper's colours: the creature's theme, always in its light
/// appearance. What it holds lies on the desktop, where dark paper on a
/// dark wallpaper would not read as paper.
pub fn paper_palette() -> Palette {
    palette::worn(Mode::Light)
}

/// The `i`th sheet at rest, from the middle of the lot: each one behind
/// peeks out a little further, askew.
fn fan(i: usize) -> (DVec2, f64) {
    match i {
        0 => (DVec2::ZERO, -0.03),
        1 => (DVec2::new(3.5, 2.5), 0.10),
        _ => (DVec2::new(-3.0, 4.0), -0.14),
    }
}

/// The number as written: "99+" past 99.
pub fn figure(number: usize) -> String {
    if number > MOST {
        format!("{MOST}+")
    } else {
        number.to_string()
    }
}

fn unit(c: u8) -> f64 {
    f64::from(c) / 255.0
}

fn fill_color(ctx: &CGContext, color: Rgb, alpha: f64) {
    CGContext::set_rgb_fill_color(
        Some(ctx),
        unit(color.r),
        unit(color.g),
        unit(color.b),
        alpha,
    );
}

fn stroke_color(ctx: &CGContext, color: Rgb, alpha: f64) {
    CGContext::set_rgb_stroke_color(
        Some(ctx),
        unit(color.r),
        unit(color.g),
        unit(color.b),
        alpha,
    );
}

fn fill_path(ctx: &CGContext, path: &CGPath) {
    CGContext::begin_path(Some(ctx));
    CGContext::add_path(Some(ctx), Some(path));
    CGContext::fill_path(Some(ctx));
}

fn stroke_path(ctx: &CGContext, path: &CGPath) {
    CGContext::begin_path(Some(ctx));
    CGContext::add_path(Some(ctx), Some(path));
    CGContext::stroke_path(Some(ctx));
}

/// A closed shape through `points`, its corners rounded by `radius`
/// (0 keeps a corner sharp).
fn shape(points: &[(f64, f64, f64)]) -> CFRetained<CGPath> {
    let path = CGMutablePath::new();
    let null = std::ptr::null();
    let n = points.len();
    let mid = |a: (f64, f64, f64), b: (f64, f64, f64)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let start = mid(points[n - 1], points[0]);
    // SAFETY: a null transform is the identity; the path is new and mutable.
    unsafe {
        CGMutablePath::move_to_point(Some(&path), null, start.0, start.1);
        for i in 0..n {
            let (corner, next) = (points[i], points[(i + 1) % n]);
            let toward = mid(corner, next);
            CGMutablePath::add_arc_to_point(
                Some(&path),
                null,
                corner.0,
                corner.1,
                toward.0,
                toward.1,
                corner.2,
            );
        }
    }
    CGMutablePath::close_subpath(Some(&path));
    CFRetained::from(&*path as &CGPath)
}

/// A page `w` by `h` about the origin, its top right corner folded.
fn page(w: f64, h: f64) -> CFRetained<CGPath> {
    let (x, y, r) = (-w / 2.0, -h / 2.0, (w * 0.1).min(3.0));
    let fold = w * 0.28;
    shape(&[
        (x, y, r),
        (x + w, y, r),
        (x + w, y + h - fold, 0.0),
        (x + w - fold, y + h, 0.0),
        (x, y + h, r),
    ])
}

/// A folder `w` by `h` about the origin: a body with a tab on its top left.
fn folder(w: f64, h: f64) -> CFRetained<CGPath> {
    let (x, y, r) = (-w / 2.0, -h / 2.0, (w * 0.1).min(3.0));
    let top = y + h * 0.84;
    let tab = y + h * 0.98;
    shape(&[
        (x, y, r),
        (x + w, y, r),
        (x + w, top, r),
        (x + w * 0.52, top, 1.0),
        (x + w * 0.42, tab, 1.5),
        (x, tab, r),
    ])
}

/// What makes the paper stand out on any wallpaper: its crisp shadow
/// under it, then its fill, then a thin edge.
fn paper(ctx: &CGContext, outline: &CGPath, palette: &Palette, fill: Token) {
    let c = Some(ctx);
    if let Some(shadow) = Elevation::Floating.shadow(palette.mode) {
        CGContext::save_g_state(c);
        CGContext::translate_ctm(c, 0.0, -shadow.offset.min(2.0));
        fill_color(ctx, palette.rgb(shadow.color), 1.0);
        fill_path(ctx, outline);
        CGContext::restore_g_state(c);
    }
    fill_color(ctx, palette.rgb(fill), 1.0);
    fill_path(ctx, outline);
    let edge = if palette.mode == Mode::Dark { 0.5 } else { 0.3 };
    stroke_color(ctx, palette.rgb(Token::Ink), edge);
    CGContext::set_line_width(c, 1.0);
    CGContext::set_line_join(c, CGLineJoin::Round);
    stroke_path(ctx, outline);
}

/// One sheet about the origin, `w` by `h`: `what` it is, its `thumb` when
/// it has one.
fn sheet(
    ctx: &CGContext,
    what: Sheet,
    thumb: Option<&CGImage>,
    (w, h): (f64, f64),
    palette: &Palette,
) {
    let c = Some(ctx);
    let ink = palette.rgb(Token::Ink);
    if what == Sheet::Folder {
        paper(ctx, &folder(w, h), palette, Token::Paper2);
        stroke_color(ctx, ink, 0.3);
        CGContext::set_line_width(c, 1.0);
        CGContext::begin_path(c);
        CGContext::move_to_point(c, -w / 2.0 + 1.0, h * 0.2);
        CGContext::add_line_to_point(c, w / 2.0 - 1.0, h * 0.2);
        CGContext::stroke_path(c);
        return;
    }
    let outline = page(w, h);
    paper(ctx, &outline, palette, Token::Paper);
    // The folded corner.
    let fold = w * 0.28;
    let corner = shape(&[
        (w / 2.0 - fold, h / 2.0, 0.0),
        (w / 2.0 - fold, h / 2.0 - fold, 1.0),
        (w / 2.0, h / 2.0 - fold, 0.0),
    ]);
    fill_color(ctx, palette.rgb(Token::Paper2), 1.0);
    fill_path(ctx, &corner);
    stroke_color(ctx, ink, 0.3);
    CGContext::set_line_width(c, 1.0);
    stroke_path(ctx, &corner);

    let margin = w * 0.16;
    let (left, right) = (-w / 2.0 + margin, w / 2.0 - margin);
    CGContext::set_line_cap(c, CGLineCap::Round);
    let line = |y: f64, to: f64, width: f64, alpha: f64| {
        stroke_color(ctx, ink, alpha);
        CGContext::set_line_width(c, width);
        CGContext::begin_path(c);
        CGContext::move_to_point(c, left, y);
        CGContext::add_line_to_point(c, left + (right - left) * to, y);
        CGContext::stroke_path(c);
    };
    if let Some(image) = thumb {
        // The picture fills the page under its fold, cut to it.
        let frame = CGRect::new(
            CGPoint::new(-w / 2.0 + 2.5, -h / 2.0 + 2.5),
            CGSize::new(w - 5.0, h - 5.0 - fold * 0.9),
        );
        let (iw, ih) = (
            CGImage::width(Some(image)) as f64,
            CGImage::height(Some(image)) as f64,
        );
        if iw > 0.0 && ih > 0.0 {
            let fill = (frame.size.width / iw).max(frame.size.height / ih);
            let drawn = CGRect::new(
                CGPoint::new(
                    frame.origin.x + (frame.size.width - iw * fill) / 2.0,
                    frame.origin.y + (frame.size.height - ih * fill) / 2.0,
                ),
                CGSize::new(iw * fill, ih * fill),
            );
            CGContext::save_g_state(c);
            CGContext::begin_path(c);
            CGContext::add_path(c, Some(&pebble::path(frame, Radii::uniform(1.5))));
            CGContext::clip(c);
            CGContext::draw_image(c, drawn, Some(image));
            CGContext::restore_g_state(c);
            return;
        }
    }
    let thick = (h * 0.045).clamp(1.2, 2.0);
    match what {
        Sheet::Image => {
            // A hill and its sun.
            stroke_color(ctx, ink, 0.45);
            CGContext::set_line_width(c, thick);
            CGContext::set_line_join(c, CGLineJoin::Round);
            let base = -h * 0.2;
            CGContext::begin_path(c);
            CGContext::move_to_point(c, left, base);
            CGContext::add_line_to_point(c, left + (right - left) * 0.38, base + h * 0.24);
            CGContext::add_line_to_point(c, left + (right - left) * 0.62, base + h * 0.08);
            CGContext::add_line_to_point(c, left + (right - left) * 0.8, base + h * 0.18);
            CGContext::add_line_to_point(c, right, base);
            CGContext::stroke_path(c);
            let sun = w * 0.07;
            fill_color(ctx, ink, 0.45);
            CGContext::fill_ellipse_in_rect(
                c,
                CGRect::new(
                    CGPoint::new(left, h * 0.16),
                    CGSize::new(2.0 * sun, 2.0 * sun),
                ),
            );
        }
        Sheet::Link => {
            // Two links of a chain.
            stroke_color(ctx, ink, 0.5);
            CGContext::set_line_width(c, thick);
            let (rw, rh) = (w * 0.34, h * 0.16);
            for dx in [-rw * 0.32, rw * 0.32] {
                let ring = CGRect::new(
                    CGPoint::new(dx - rw / 2.0, -h * 0.08 - rh / 2.0),
                    CGSize::new(rw, rh),
                );
                stroke_path(ctx, &pebble::path(ring, Radii::uniform(rh / 2.0)));
            }
        }
        Sheet::Text => {
            line(h * 0.14, 0.7, thick, 0.4);
            line(h * 0.0, 1.0, thick, 0.4);
            line(-h * 0.14, 1.0, thick, 0.4);
            line(-h * 0.28, 0.55, thick, 0.4);
        }
        Sheet::File | Sheet::Folder => {
            line(h * 0.06, 0.62, thick, 0.32);
            line(-h * 0.1, 1.0, thick, 0.32);
            line(-h * 0.26, 0.8, thick, 0.32);
        }
    }
}

/// The number on its pebble, its middle at `at`, `scale` of its size (a
/// small creature's is smaller, as its sheets are).
fn number(ctx: &CGContext, number: usize, at: DVec2, scale: f64, palette: &Palette) {
    let c = Some(ctx);
    CGContext::save_g_state(c);
    CGContext::translate_ctm(c, at.x, at.y);
    CGContext::scale_ctm(c, scale, scale);
    let at = DVec2::ZERO;
    let line = thought::figure_line(&figure(number));
    let width = (thought::figure_width(line.as_deref()) + 10.0).max(PILL);
    let body = CGRect::new(
        CGPoint::new(at.x - width / 2.0, at.y - PILL / 2.0),
        CGSize::new(width, PILL),
    );
    let outline = pebble::path(body, Radii::uniform(PILL / 2.0));
    paper(ctx, &outline, palette, Token::Paper);
    if let Some(line) = line {
        fill_color(ctx, palette.rgb(Token::Ink), 1.0);
        let cap = thought::figure_style().font().capHeight();
        let text = thought::figure_width(Some(&line));
        CGContext::set_text_position(
            Some(ctx),
            (at.x - text / 2.0).round(),
            (at.y - cap / 2.0).round(),
        );
        // SAFETY: the context is live and y-up, as Core Text draws.
        unsafe { line.draw(ctx) };
    }
    CGContext::restore_g_state(c);
}

/// How big the number's pebble is for sheets `wide` points across.
fn number_scale(wide: f64) -> f64 {
    (wide / SHEET_USUAL).clamp(0.72, 1.0)
}

/// Draws what it holds as `pose` says, in window points (y up): the sheets
/// at rest, the number, then the sheets in the air.
pub fn draw(ctx: &CGContext, look: &Look, pose: &Pose, size: (f64, f64), palette: &Palette) {
    let c = Some(ctx);
    CGContext::save_g_state(c);
    CGContext::set_alpha(c, pose.alpha);
    if pose.resting > 0 {
        CGContext::save_g_state(c);
        CGContext::translate_ctm(c, pose.at.x, pose.at.y);
        CGContext::save_g_state(c);
        CGContext::rotate_ctm(c, pose.tilt);
        CGContext::scale_ctm(c, pose.scale, pose.scale);
        for i in (0..pose.resting).rev() {
            let (offset, turn) = fan(i);
            CGContext::save_g_state(c);
            CGContext::translate_ctm(c, offset.x, offset.y);
            CGContext::rotate_ctm(c, turn);
            if i == 0 {
                sheet(ctx, look.first, look.thumb.as_deref(), size, palette);
            } else {
                sheet(ctx, Sheet::File, None, size, palette);
            }
            CGContext::restore_g_state(c);
        }
        CGContext::restore_g_state(c);
        if let Some(u) = pose.ring {
            // A ring spreads on the window it went through, and fades.
            let radius = size.0 * (0.35 + 0.45 * smooth(u));
            stroke_color(ctx, palette.rgb(Token::Ink), 0.45 * (1.0 - u));
            CGContext::set_line_width(c, 1.5);
            CGContext::stroke_ellipse_in_rect(
                c,
                CGRect::new(
                    CGPoint::new(-radius, -radius),
                    CGSize::new(2.0 * radius, 2.0 * radius),
                ),
            );
        }
        if pose.number >= 2 {
            // Upright whatever the lot's lean.
            number(
                ctx,
                pose.number,
                pose.number_at,
                number_scale(size.0),
                palette,
            );
        }
        CGContext::restore_g_state(c);
    }
    for fly in pose.flying.iter().flatten() {
        CGContext::save_g_state(c);
        CGContext::translate_ctm(c, fly.at.x, fly.at.y);
        CGContext::rotate_ctm(c, fly.turn);
        CGContext::scale_ctm(c, fly.scale, fly.scale);
        sheet(ctx, look.first, look.thumb.as_deref(), size, palette);
        CGContext::restore_g_state(c);
    }
    CGContext::restore_g_state(c);
}

/// Draws the `i`th sheet at rest alone, about the origin: what a drag out
/// of its arms shows for the `i`th file.
pub fn draw_one(ctx: &CGContext, look: &Look, i: usize, size: (f64, f64), palette: &Palette) {
    if i == 0 {
        sheet(ctx, look.first, look.thumb.as_deref(), size, palette);
    } else {
        sheet(ctx, Sheet::File, None, size, palette);
    }
}

/// Where the `i`th sheet at rest is, from the middle of the lot.
pub fn fan_offset(i: usize) -> DVec2 {
    fan(i.min(SHEETS - 1)).0
}

/// What a [`HeldView`] draws.
pub struct Drawn {
    look: Rc<Look>,
    pose: Pose,
    size: (f64, f64),
    /// The footprint window's corner in the view (`creature_window`'s shift).
    shift: (f64, f64),
}

define_class!(
    /// What the creature holds, drawn over its Metal drawing: it lets
    /// every mouse event through to the creature's view under it.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibbleHeldView"]
    #[ivars = RefCell<Option<Drawn>>]
    pub struct HeldView;

    impl HeldView {
        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, _point: NSPoint) -> Option<Retained<NSView>> {
            None
        }

        #[unsafe(method(isOpaque))]
        fn is_opaque(&self) -> bool {
            false
        }

        #[unsafe(method(drawRect:))]
        fn redraw(&self, _area: NSRect) {
            self.paint();
        }
    }
);

impl HeldView {
    /// A view filling `parent`, over what it holds already.
    pub fn new(mtm: MainThreadMarker, parent: &NSView) -> Retained<Self> {
        let fresh = Self::alloc(mtm).set_ivars(RefCell::new(None));
        // SAFETY: `initWithFrame:` is how an NSView starts; this one was
        // just allocated and is initialised only here.
        let view: Retained<Self> =
            unsafe { msg_send![super(fresh), initWithFrame: parent.bounds()] };
        view.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        parent.addSubview(&view);
        view
    }

    /// Shows `look` as `pose` says; drawn again only when something changed.
    pub fn show(&self, look: &Rc<Look>, pose: Pose, size: (f64, f64), shift: (f64, f64)) {
        let Ok(mut drawn) = self.ivars().try_borrow_mut() else {
            return;
        };
        let same = drawn.as_ref().is_some_and(|old| {
            Rc::ptr_eq(&old.look, look)
                && old.pose == pose
                && old.size == size
                && old.shift == shift
        });
        if same {
            return;
        }
        *drawn = Some(Drawn {
            look: Rc::clone(look),
            pose,
            size,
            shift,
        });
        drop(drawn);
        self.setNeedsDisplay(true);
    }

    /// Shows nothing.
    pub fn clear(&self) {
        let Ok(mut drawn) = self.ivars().try_borrow_mut() else {
            return;
        };
        if drawn.take().is_some() {
            drop(drawn);
            self.setNeedsDisplay(true);
        }
    }

    fn paint(&self) {
        let Ok(drawn) = self.ivars().try_borrow() else {
            return;
        };
        let (Some(drawn), Some(graphics)) = (drawn.as_ref(), NSGraphicsContext::currentContext())
        else {
            return;
        };
        let cg = graphics.CGContext();
        let c = Some(&*cg);
        CGContext::save_g_state(c);
        CGContext::translate_ctm(c, drawn.shift.0, drawn.shift.1);
        draw(&cg, &drawn.look, &drawn.pose, drawn.size, &paper_palette());
        CGContext::restore_g_state(c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOLD: DVec2 = DVec2::new(140.0, 60.0);
    const FROM: DVec2 = DVec2::new(40.0, 150.0);
    const STYLES: [Style; 6] = [
        Style::Hand,
        Style::Belly,
        Style::Jaws,
        Style::Arm,
        Style::Leaves,
        Style::Mitten,
    ];

    /// The lot at rest at `HOLD`, upright and at its size, held as `style`.
    fn resting(style: Style) -> Rest {
        Rest {
            style,
            at: HOLD,
            scale: 1.0,
            tilt: 0.0,
            number: DVec2::new(12.0, 18.0),
            catch: HOLD,
            catch_tilt: 0.0,
            pile: None,
        }
    }

    fn grip(style: Style) -> Grip {
        Grip {
            style,
            at: HOLD,
            lean: 0.0,
            catch: None,
        }
    }

    #[test]
    fn at_rest_it_shows_three_sheets_at_most_and_the_true_number() {
        let rest = resting(Style::Hand);
        let one = pose(None, 0.0, &rest, 1, false);
        assert_eq!((one.resting, one.number, one.done), (1, 1, true));
        let many = pose(None, 0.0, &rest, 240, false);
        assert_eq!((many.resting, many.number), (SHEETS, 240));
        assert_eq!(many.at, HOLD);
        assert!(many.flying.iter().all(Option::is_none));
    }

    #[test]
    fn the_number_stops_at_ninety_nine_plus() {
        assert_eq!(figure(1), "1");
        assert_eq!(figure(99), "99");
        assert_eq!(figure(100), "99+");
        assert_eq!(figure(5000), "99+");
    }

    #[test]
    fn dropped_sheets_land_one_after_the_other_and_the_number_counts_up() {
        for style in STYLES {
            let rest = resting(style);
            let Timing { wait, fly, gap, .. } = timing(style, true);
            let anim = Some(Anim::Arrive {
                from: FROM,
                at: 10.0,
                before: 2,
                coming: 3,
            });
            // Just dropped: the first shows where it fell, nothing landed.
            let start = pose(anim, 10.0, &rest, 5, false);
            assert_eq!((start.number, start.resting, start.done), (2, 2, false));
            let first = start.flying[0].expect("the first sheet flies");
            assert!(first.at.distance(FROM) < 1e-9, "{style:?}");
            assert!(start.flying[1].is_none(), "the second waits its turn");
            // The first landed, the others still fly.
            let mid = pose(anim, 10.0 + wait + fly + 0.01, &rest, 5, false);
            assert_eq!(mid.number, 3, "{style:?}");
            assert!(mid.flying[0].is_none() && mid.flying[1].is_some());
            assert!(mid.scale > 1.0, "a thump as it lands");
            // All landed and settled.
            let end = pose(anim, 10.0 + wait + 2.0 * gap + fly + 1.0, &rest, 5, false);
            assert_eq!((end.number, end.resting, end.done), (5, 3, true));
            assert!((end.scale - 1.0).abs() < 1e-9 && end.tilt.abs() < 1e-9);
            assert_eq!(end.ring, None);
            assert!(end.flying.iter().all(Option::is_none));
        }
    }

    #[test]
    fn a_big_drop_draws_eight_flights_and_the_last_brings_the_rest() {
        let rest = resting(Style::Hand);
        let Timing { wait, fly, gap, .. } = timing(Style::Hand, true);
        let anim = Some(Anim::Arrive {
            from: FROM,
            at: 0.0,
            before: 0,
            coming: 40,
        });
        let mid = pose(anim, 0.3, &rest, 40, false);
        assert!(mid.flying.iter().flatten().count() <= FLYING);
        let nearly = pose(anim, wait + 6.0 * gap + fly + 0.01, &rest, 40, false);
        assert_eq!(nearly.number, 7);
        let end = pose(anim, wait + 7.0 * gap + fly + 0.01, &rest, 40, false);
        assert_eq!(end.number, 40);
    }

    #[test]
    fn every_flight_ends_where_the_lot_rests_at_its_size_and_turned_as_it_is() {
        for style in STYLES {
            let rest = Rest {
                scale: 0.8,
                tilt: 0.2,
                catch_tilt: 0.2,
                ..resting(style)
            };
            for i in 0..3 {
                let to = (rest.catch, rest.catch_tilt);
                let start = flight(FROM, &rest, to, 0.0, i);
                assert!(start.at.distance(FROM) < 1e-9, "{style:?}");
                assert!(start.scale > rest.scale, "bigger where it fell");
                let end = flight(FROM, &rest, to, 1.0, i);
                assert!(end.at.distance(HOLD) < 1e-9, "{style:?}");
                assert!((end.scale - 0.8).abs() < 1e-9, "{style:?}");
                assert!((end.turn - 0.2).abs() < 1e-9, "{style:?}");
            }
        }
        let mid = flight(FROM, &resting(Style::Hand), (HOLD, 0.0), 0.5, 0);
        assert!(mid.at.y > (FROM.y + HOLD.y) / 2.0, "it rises on its way");
    }

    #[test]
    fn the_first_sheet_lands_on_the_beat_of_the_clip_that_catches_it() {
        // Seconds into each kind's catch where its gesture meets the sheet
        // (`motion::director::CARRY_CLIPS`, the clips' events at 30 frames
        // a second): the top of `idle_hop`, `swat`'s tap, the high fives
        // of `lazy_high_five` and `leaf_high_five`, the flash of
        // `delighted_bristle`.
        let beats = [
            (Style::Belly, 13.0),
            (Style::Jaws, 9.0),
            (Style::Arm, 20.0),
            (Style::Leaves, 19.0),
            (Style::Mitten, 7.0),
        ];
        for (style, frame) in beats {
            let Timing { wait, fly, .. } = timing(style, false);
            let off = (wait + fly - frame / 30.0_f64).abs();
            assert!(off <= 0.08, "{style:?} lands {off} s off its beat");
        }
    }

    #[test]
    fn with_reduce_motion_nothing_flies_it_fades_in_with_its_number() {
        for style in STYLES {
            let rest = resting(style);
            let anim = Some(Anim::Arrive {
                from: FROM,
                at: 0.0,
                before: 0,
                coming: 7,
            });
            let start = pose(anim, 0.0, &rest, 7, true);
            assert!(start.flying.iter().all(Option::is_none));
            assert_eq!((start.number, start.resting), (7, 3));
            assert!(start.alpha < 0.01 && (start.scale - 1.0).abs() < 1e-9);
            assert_eq!(start.ring, None);
            let end = pose(anim, APPEAR + 0.01, &rest, 7, true);
            assert!((end.alpha - 1.0).abs() < 1e-9 && end.done);
        }
    }

    #[test]
    fn a_sheet_into_a_belly_leaves_a_ring_and_one_in_a_mitten_shivers() {
        let arrive = Some(Anim::Arrive {
            from: FROM,
            at: 0.0,
            before: 0,
            coming: 1,
        });
        let just_after = |style: Style| {
            let Timing { wait, fly, .. } = timing(style, false);
            pose(arrive, wait + fly + 0.04, &resting(style), 1, false)
        };
        let belly = just_after(Style::Belly);
        assert!(belly.ring.is_some_and(|u| u > 0.0 && u < 1.0));
        assert!(!belly.done);
        let mitten = just_after(Style::Mitten);
        assert!(mitten.tilt.abs() > 0.02, "nearly dropped");
        assert_eq!(mitten.ring, None);
        let hand = just_after(Style::Hand);
        assert!(hand.tilt.abs() < 1e-9 && hand.ring.is_none());
    }

    #[test]
    fn caught_in_one_hand_it_goes_under_the_other_arm() {
        let footprint = Footprint::jelly(1.0);
        let (lead, other) = (DVec2::new(200.0, 120.0), DVec2::new(80.0, 70.0));
        let grip = Grip {
            style: Style::Arm,
            at: other,
            lean: 0.0,
            catch: Some(lead),
        };
        let rest = rest(&footprint, Some(grip), 1.0, 0.0, false);
        assert!(rest.at.x > other.x, "between its left arm and its body");
        assert!(rest.at.y > other.y, "its hand shows under it");
        assert!(rest.catch.y > lead.y, "caught over its raised palm");
        assert!(rest.tilt > 0.0 && rest.catch_tilt < 0.0);
        let Timing {
            wait,
            fly,
            shown,
            tuck,
            ..
        } = timing(Style::Arm, false);
        let arrive = Some(Anim::Arrive {
            from: FROM,
            at: 0.0,
            before: 0,
            coming: 1,
        });
        // It flies to the hand that catches and is shown there a moment.
        let caught = pose(arrive, wait + fly + 0.05, &rest, 1, false);
        assert!(caught.at.distance(rest.catch) < 1e-9 && !caught.done);
        // Then it comes down that side, and across under its face: never
        // straight through its glasses.
        let between = pose(arrive, wait + fly + shown + tuck / 2.0, &rest, 1, false);
        assert!(between.at.x < rest.catch.x && between.at.x > rest.at.x);
        let straight = (rest.catch.y + rest.at.y) / 2.0;
        assert!(between.at.y < straight - 5.0, "{between:?}");
        // Its number changes side as it goes, never in one frame.
        let (a, b) = (
            pose(arrive, wait + fly + shown + tuck * 0.49, &rest, 1, false),
            pose(arrive, wait + fly + shown + tuck * 0.51, &rest, 1, false),
        );
        assert!((a.number_at.x - b.number_at.x).abs() < 2.0);
        let tucked = pose(arrive, wait + fly + shown + tuck + 0.01, &rest, 1, false);
        assert!(tucked.at.distance(rest.at) < 1e-9 && tucked.done);
        assert!((tucked.tilt - rest.tilt).abs() < 1e-9);
        // More come: they go straight to what it holds, which stays put.
        let more = Some(Anim::Arrive {
            from: FROM,
            at: 0.0,
            before: 1,
            coming: 2,
        });
        let Timing { wait, fly, .. } = timing(Style::Arm, true);
        for t in [0.0, wait + fly * 0.5, wait + fly + 0.01] {
            assert!(pose(more, t, &rest, 3, false).at.distance(rest.at) < 1e-9);
        }
        let landing = pose(more, wait + fly - 0.001, &rest, 3, false).flying[0].unwrap();
        assert!(landing.at.distance(rest.at) < 2.0);
    }

    #[test]
    fn batted_with_a_paw_then_in_its_jaws_and_several_pinned_on_the_floor_first() {
        let footprint = Footprint::jelly(1.0);
        let (mouth, paw) = (DVec2::new(140.0, 90.0), DVec2::new(190.0, 70.0));
        let grip = Grip {
            style: Style::Jaws,
            at: mouth,
            lean: 0.0,
            catch: Some(paw),
        };
        let rest = rest(&footprint, Some(grip), 1.0, 0.0, true);
        assert!(rest.at.y < mouth.y, "it hangs under its mouth");
        assert!(rest.catch.distance(paw) < 12.0, "batted on its paw");
        let pile = rest.pile.expect("a place on the floor");
        assert!(pile.y > 0.0 && pile.y < rest.at.y, "on the floor, over it");
        // One: on the paw at the tap, then in its jaws.
        let one = Some(Anim::Arrive {
            from: FROM,
            at: 0.0,
            before: 0,
            coming: 1,
        });
        let t = timing(Style::Jaws, false);
        let tapped = pose(one, t.wait + t.fly + 0.01, &rest, 1, false);
        assert!(tapped.at.distance(rest.catch) < 1e-9);
        let held = pose(
            one,
            t.wait + t.fly + t.shown + t.tuck + 0.3,
            &rest,
            1,
            false,
        );
        assert!(held.at.distance(rest.at) < 1e-9 && held.done);
        // Several: what it held goes down to the pile, they land there,
        // stay under its paws while it gloats, then all in its jaws.
        let many = Some(Anim::Arrive {
            from: FROM,
            at: 0.0,
            before: 1,
            coming: 3,
        });
        let t = timing(Style::Jaws, true);
        let all_in = t.wait + 2.0 * t.gap + t.fly;
        let pinned = pose(many, all_in + 0.5, &rest, 4, false);
        assert!(pinned.at.distance(pile) < 1e-9 && pinned.number == 4);
        assert!(!pinned.done);
        let up = pose(many, all_in + t.shown + t.tuck + 0.01, &rest, 4, false);
        assert!(up.at.distance(rest.at) < 1e-9 && up.done);
    }

    #[test]
    fn turning_round_it_changes_hands_over_a_moment() {
        let footprint = Footprint::jelly(1.0);
        // A third of a second from one side to the other, never a jump.
        let mut side = 1.0;
        let mut last = rest(&footprint, Some(grip(Style::Arm)), side, 0.0, true);
        let mut frames = 0;
        while side > -1.0 {
            side = turn(side, false, 1.0 / 60.0);
            let now = rest(&footprint, Some(grip(Style::Arm)), side, 0.0, true);
            assert!((now.tilt - last.tilt).abs() < 0.08, "{frames}");
            assert!(now.number.distance(last.number) < 4.0, "{frames}");
            last = now;
            frames += 1;
        }
        assert!((15..=25).contains(&frames), "{frames} frames");
        assert_eq!(turn(-1.0, false, 0.1), -1.0);
        assert_eq!(turn(0.9, true, 1.0), 1.0);
    }

    #[test]
    fn nothing_is_cut_by_the_window_nor_drawn_under_the_ground() {
        let size = (28.0, 36.0);
        let bounds = Rect::new(0.0, -40.0, 240.0, 240.0);
        let mut flying = [None; FLYING];
        flying[0] = Some(Fly {
            at: DVec2::new(250.0, 190.0),
            scale: 1.2,
            turn: 0.4,
        });
        flying[1] = Some(Fly {
            at: DVec2::new(100.0, -30.0),
            scale: 1.0,
            turn: 0.0,
        });
        let out = Pose {
            at: DVec2::new(236.0, 4.0),
            number_at: DVec2::new(14.0, -20.0),
            number: 5,
            resting: 3,
            flying,
            ..pose(None, 0.0, &resting(Style::Hand), 5, false)
        };
        let kept = kept_in(out, size, bounds, 0.0);
        // What rests and its number: in the window, over the ground.
        assert!(kept.at.x + size.0 / 2.0 <= 240.0 && kept.at.y - size.1 / 2.0 >= 0.0);
        let pill = kept.at + kept.number_at;
        assert!(pill.y - PILL / 2.0 >= 0.0 && pill.x + PILL / 2.0 <= 240.0);
        // A sheet in the air: in the window, though it may be under the
        // ground (dropped there).
        let first = kept.flying[0].unwrap();
        assert!(first.at.x + size.0 * 0.6 <= 240.0 && first.at.y + size.1 * 0.6 <= 200.0);
        assert_eq!(kept.flying[1].unwrap().at, DVec2::new(100.0, -19.0));
        // What is well inside does not move.
        let inside = pose(None, 0.0, &resting(Style::Hand), 5, false);
        assert_eq!(kept_in(inside, size, bounds, 0.0), inside);
    }

    #[test]
    fn each_style_rests_its_own_way() {
        let footprint = Footprint::jelly(1.0);
        let (_, high) = sheet_size(&footprint);
        let at = |style: Style, right: bool| {
            let side = if right { 1.0 } else { -1.0 };
            rest(&footprint, Some(grip(style)), side, 0.0, true)
        };
        // In a hand: a little over it, upright, at its size.
        let hand = at(Style::Hand, true);
        assert_eq!(hand.at, HOLD + DVec2::new(0.0, high * 0.2));
        assert!((hand.scale - 1.0).abs() < 1e-9 && hand.tilt.abs() < 1e-9);
        // In a belly: small, in the middle of the window, the number low
        // on its rim.
        let belly = at(Style::Belly, true);
        assert_eq!(belly.at, HOLD);
        assert!(belly.scale < 0.8 && belly.number.y < 0.0);
        // In its jaws: hanging under the mouth, whichever way it faces.
        for right in [true, false] {
            let jaws = at(Style::Jaws, right);
            assert!(jaws.at.y < HOLD.y - high * 0.3);
            assert!(jaws.tilt != 0.0 && jaws.tilt.signum() == if right { -1.0 } else { 1.0 });
        }
        // Under an arm and in a mitten: mirrored with its facing.
        for style in [Style::Arm, Style::Mitten] {
            let (right, left) = (at(style, true), at(style, false));
            assert!((right.at.x - HOLD.x + left.at.x - HOLD.x).abs() < 1e-9);
            assert!((right.tilt + left.tilt).abs() < 1e-9 && right.tilt != 0.0);
        }
        // Between two leaves: tipped as they are.
        let leaning = Grip {
            lean: 0.2,
            ..grip(Style::Leaves)
        };
        assert!((rest(&footprint, Some(leaning), 1.0, 0.0, true).tilt - 0.2).abs() < 1e-9);
        // With no point to hold at: its footprint's carry point, mirrored.
        let right = rest(&footprint, None, 1.0, 0.0, true);
        let left = rest(&footprint, None, -1.0, 0.0, true);
        assert!((right.at.x + left.at.x - footprint.window.x).abs() < 1e-9);
        assert_eq!(right.at.y, left.at.y);
    }

    #[test]
    fn it_drifts_only_while_it_may_move() {
        let footprint = Footprint::jelly(1.0);
        for style in STYLES {
            let still = |clock: f64| rest(&footprint, Some(grip(style)), 1.0, clock, true);
            assert_eq!(still(0.0), still(3.7), "{style:?} rests where it is");
        }
        let afloat = |clock: f64| rest(&footprint, Some(grip(Style::Belly)), 1.0, clock, false);
        assert_ne!(afloat(0.0).at, afloat(1.0).at);
        // The number stays on the rim while the sheets float.
        let (a, b) = (afloat(0.0), afloat(1.0));
        assert!((a.at + a.number).distance(b.at + b.number) < 1e-9);
    }

    #[test]
    fn what_hangs_swings_and_what_is_reached_for_is_held_out() {
        let lag = DVec2::new(8.0, 0.0);
        let jaws = carried(&resting(Style::Jaws), HOLD, lag, 0.0);
        let hand = carried(&resting(Style::Hand), HOLD, lag, 0.0);
        assert!(jaws.tilt > hand.tilt && hand.tilt > 0.0);
        assert_eq!(carried(&resting(Style::Belly), HOLD, lag, 0.0).tilt, 0.0);
        // Reached for: held out, a little bigger; never from its jaws.
        let out = carried(&resting(Style::Hand), HOLD, DVec2::ZERO, 1.0);
        assert!(out.at.y > HOLD.y && out.scale > 1.0);
        let gripped = carried(&resting(Style::Jaws), HOLD, DVec2::ZERO, 1.0);
        assert!(gripped.at.y < HOLD.y && (gripped.scale - 1.0).abs() < 1e-9);
        // Where it lands moves with it.
        let moved = carried(&resting(Style::Hand), HOLD + lag, DVec2::ZERO, 0.0);
        assert_eq!(moved.catch, HOLD + lag);
    }

    #[test]
    fn the_target_is_what_is_drawn_and_leaves_the_body_to_be_picked_up_by() {
        for size in [0.5, 1.0, 3.0] {
            let footprint = Footprint::jelly(size);
            let sheet = sheet_size(&footprint);
            assert!(sheet.0 >= SHEET_MIN);
            let body = footprint.body.width;
            // In a belly: drawn small, on the middle of its body.
            let target = target(HOLD, sheet, 0.76, body);
            assert!(target.contains(HOLD));
            assert!(target.width <= body * TARGET_MOST + 1e-9, "size {size}");
            assert!(target.width >= TARGET_MIN.min(body * TARGET_MOST) - 1e-9);
            assert!(target.width <= sheet.0 + 6.0 && target.height <= sheet.1 + 6.0);
        }
        // Small, its sheets and its number are small too.
        let small = sheet_size(&Footprint::jelly(0.5));
        assert!(small.0 < sheet_size(&Footprint::jelly(1.0)).0);
        assert!(number_scale(small.0) < 1.0);
        assert_eq!(number_scale(sheet_size(&Footprint::jelly(1.0)).0), 1.0);
    }

    #[test]
    fn the_paper_is_light_whatever_the_appearance() {
        assert_eq!(paper_palette().mode, Mode::Light);
    }

    #[test]
    fn it_catches_up_with_its_hand_a_little_late() {
        let target = DVec2::new(100.0, 50.0);
        assert_eq!(follow(None, target, 0.03), target, "held there at first");
        let start = DVec2::new(60.0, 50.0);
        let soon = follow(Some(start), target, 1.0 / 30.0);
        assert!(soon.x > start.x && soon.x < target.x);
        let later = follow(Some(start), target, 1.0);
        assert!(later.distance(target) < 0.01);
        // Nearly there: it is there.
        assert_eq!(
            follow(Some(target + DVec2::new(0.01, 0.0)), target, 0.0),
            target
        );
    }
}
