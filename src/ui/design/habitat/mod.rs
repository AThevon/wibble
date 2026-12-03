//! What a creature brings to the window (docs/design.md): the
//! themes of its palette, in light and dark, its decor and the decor's
//! ambient motion, how the window comes out of it, its fonts and its forms
//! (the pebbles' corners, the shadows' depth, the case, the ground line).
//! The base (layout, components, type, springs, sky, ground) reads them
//! from here and never names a creature itself; each creature's data lives
//! in its own file. One habitat per kind of wibble ([`of`]), the one on
//! screen [`current`], switched at run time with [`set_current`].

mod caillou;
mod caillou_tokens;
mod jelly;
mod jelly_tokens;
mod melow;
mod melow_tokens;
mod sprig;
mod sprig_tokens;
mod tiggy;
mod tiggy_tokens;

use std::cell::Cell;

pub use caillou::CAILLOU;
pub use jelly::JELLY;
pub use melow::MELOW;
pub use sprig::SPRIG;
pub use tiggy::TIGGY;

use super::palette::{ThemeTokens, Token};
use super::pebble::Radii;
use super::spring::Spring;

/// Every habitat, the jelly's first, then in alphabetical order.
pub static ALL: [&Habitat; 5] = [&JELLY, &CAILLOU, &MELOW, &SPRIG, &TIGGY];

#[derive(Debug, PartialEq)]
pub struct Habitat {
    /// The kind of creature it belongs to, e.g. "jelly" (its asset
    /// folder's name).
    pub creature: &'static str,
    /// What text calls the creature ("Wibble").
    pub name: &'static str,
    /// Its themes, the default first; the window follows the one worn.
    pub themes: &'static [ThemeTokens],
    pub decor: Decor,
    pub emergence: Emergence,
    pub fonts: Fonts,
    pub forms: Forms,
}

/// The type a habitat sets its words in (docs/design.md, "Type"): three
/// families and the weight of each role. Sizes and line heights are the
/// base's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fonts {
    /// Display and Title.
    pub title: FontFile,
    /// Body, BodyStrong and Small.
    pub text: FontFile,
    /// Label, Figure and Code.
    pub mono: FontFile,
    /// The `wght` of each role.
    pub weights: Weights,
}

/// A bundled font: a variable font compiled into the binary (under
/// `assets/fonts/`, its license beside it and in ASSETS-LICENSE.md),
/// registered at startup (`typography::register`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontFile {
    /// Its family as Core Text names it ("Bricolage Grotesque").
    pub family: &'static str,
    pub data: &'static [u8],
    /// Its `wght` axis range.
    pub weights: (f64, f64),
    /// Its `opsz` axis range, when it has one.
    pub optical_size: Option<(f64, f64)>,
    /// SF Mono stands in for it rather than SF Pro if it cannot load.
    pub mono: bool,
}

/// The weight of each type role (`typography::Role`), on the `wght` axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weights {
    pub display: f64,
    pub title: f64,
    pub body: f64,
    pub body_strong: f64,
    pub small: f64,
    pub label: f64,
    pub figure: f64,
    pub code: f64,
}

/// The shapes of a habitat's paper (docs/design.md, "Pebbles",
/// "Elevation", the case and the ground).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Forms {
    /// The pebbles' four corners and their cut, by size (S, M, L) then
    /// variant (A, B, C).
    pub pebbles: [[Radii; 3]; 3],
    /// The case's corners: the window's frame.
    pub window: Radii,
    /// How far each crisp shadow falls under its shape, in points.
    pub depth: Depth,
    pub ground: Ground,
    /// What marks the entry selected in a side list, beside its tint.
    pub marker: Marker,
}

/// The mark of the selected entry in a side list (`views::side_entry`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    /// Its accent tint alone.
    None,
    /// A small crystal standing before its title, in `accent`.
    Crystal,
    /// A small paw print (a pad and three toes) before its title, in
    /// `accent`.
    Paw,
    /// A small retro sunset (a sun sliced by two stripes) before its
    /// title, in `accent`.
    Sun,
    /// A small sprout (a stem and two round leaves) before its title, in
    /// `accent`.
    Sprout,
}

/// The crisp shadows' depth, points (`elevation::Elevation`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Depth {
    pub raised: f64,
    pub grounded: f64,
    pub sheet: f64,
    pub floating: f64,
    /// The step under the window's case.
    pub case: f64,
}

/// The ground line at the window's bottom and the sky's bands' edges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    /// How far the bank's rounded edge rises above the ground's straight top.
    pub hill: f64,
    /// The ground's height under its straight top (the decor stands on it).
    pub height: f64,
    /// The bank's two humps: the left and right corners' radii, each a
    /// share of the width and a height.
    pub bank: ((f64, f64), (f64, f64)),
    /// The sky's second and third bands' humps, the same way.
    pub sky: [((f64, f64), (f64, f64)); 2],
    /// How far the bank's and the bands' humps are cut flat (`Radii`).
    pub cut: f64,
    /// Layered stone in place of the humps (the caillou's cave): faceted
    /// edges and seams in the rock; `None` for the humps.
    pub strata: Option<Strata>,
    /// Foliage in place of the humps (the tiggy's clearing): edges of
    /// round clumps, a rim of turf over the earth; `None` for the humps.
    pub foliage: Option<Foliage>,
    /// A shore in place of the humps (the melow's beach): smooth swells,
    /// a ribbon of foam over the sea; `None` for the humps.
    pub shore: Option<Shore>,
    /// A windowsill in place of the humps (the sprig's greenhouse): a
    /// straight board, its sunlit top over its front; `None` for the humps.
    pub sill: Option<Sill>,
}

/// A habitat's ground as a windowsill: a straight edge, the board's top
/// seen a little from above (`bubble`, the morning sun on it) `top` points
/// deep over its front (`soil`), a line of shade (`soilcast`) `shade.1`
/// points wide under its nose, `shade.0` points under the top; a seam
/// where two boards meet at each share of the width in `joints`, from
/// the shade down. The sky's bands keep straight edges: panes of glass
/// (the humps' radii are zero).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sill {
    pub top: f64,
    pub shade: (f64, f64),
    pub joints: &'static [f64],
}

/// A habitat's ground and sky as a shore: each edge a smooth swell through
/// its points, left to right, each a share of the width and how high it
/// rises over the edge's foot (points); the edge's highest point touches
/// its top. The ground's edge is foam (`bubble`) over the sea (`soil`),
/// whose own edge (`sea`, the same way) lies `wash` points lower; the
/// foam laps, sliding `lap` points aside and back once every `period`
/// seconds (still with Reduce Motion).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shore {
    pub foam: &'static [(f64, f64)],
    pub wash: f64,
    pub sea: &'static [(f64, f64)],
    pub lap: f64,
    pub period: f64,
    /// The sky's second and third bands' top edges: long, low swells.
    pub sky: [&'static [(f64, f64)]; 2],
}

/// A habitat's ground and sky as foliage: each edge a row of round clumps,
/// left to right, each where it ends (a share of the width) and how high
/// it bulges (points); the edge's tallest clump touches its top. The
/// ground's clumps are turf in `moss2`, over the `soil` whose own edge
/// (`earth`, the same way) lies `turf` points lower.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foliage {
    pub ground: &'static [(f64, f64)],
    pub turf: f64,
    pub earth: &'static [(f64, f64)],
    /// The sky's second and third bands' top edges: bushes, layered.
    pub sky: [&'static [(f64, f64)]; 2],
}

/// A habitat's ground and sky as layered stone: each edge a faceted line
/// of points, left to right, each a share of the width and how far under
/// the edge's highest point it lies (points); the seams are lines in the
/// rock under the ground's ledge, following it, that far under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strata {
    pub ledge: &'static [(f64, f64)],
    pub seams: &'static [f64],
    /// The sky's second and third bands' top edges: a cave's lip.
    pub sky: [&'static [(f64, f64)]; 2],
}

/// The decor drawn between the sky and the window's pebbles, looping
/// unless motion is reduced.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decor {
    /// Tufts standing on the ground's top edge (the jelly's reeds, the
    /// caillou's crystals and pebbles).
    pub tufts: &'static [Tuft],
    /// Things rising through the sky (the jelly's soap bubbles, the
    /// caillou's flecks of crystal dust).
    pub floaters: Floaters,
    /// A greenhouse's glass over the sky (the sprig's): its glazing bars
    /// and the sun's beams through it; `None` for an open sky.
    pub panes: Option<Panes>,
}

/// The glass of a greenhouse over the sky, behind everything else of the
/// window: flat bars (`skycast`, `bar` points wide) along the sky's two
/// band edges and up at each share of the width in `muntins`, from the
/// case's top to the ground; and `beams` of the morning sun slanting
/// down through it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panes {
    pub muntins: &'static [f64],
    pub bar: f64,
    pub beams: Beams,
}

/// Beams of sun through the glass: flat bands of `bubble` at `opacity`,
/// never a glow, from under the first glazing bar to the ground, each
/// (where its top starts, a share of the width; its width, points),
/// leaning `slant` degrees (their tops to the right); they slide `drift`
/// points aside and back once every `period` seconds, as the sun moves.
/// They stand still with Reduce Motion and go at night.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beams {
    pub bands: &'static [(f64, f64)],
    pub slant: f64,
    pub opacity: f64,
    pub drift: f64,
    pub period: f64,
}

/// Which side of the window a tuft stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// A tuft on the ground's edge, drawn in a box of `size` points: flat
/// facets first, then stems over them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuft {
    pub side: Side,
    /// From the window's edge on its side to the box.
    pub inset: f64,
    pub size: (f64, f64),
    /// Mirrored left to right.
    pub mirrored: bool,
    pub facets: &'static [Facet],
    pub stems: &'static [Stem],
}

/// A flat shape in its tuft's box (y-down), filled in one colour: a
/// crystal's face, a pebble. It stands still.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facet {
    pub shape: Shape,
    pub color: Token,
    /// Catching the light now and then: a full cycle and how far into it
    /// it starts, in seconds, and how faint it gets (its opacity at the
    /// cycle's middle). Still with Reduce Motion.
    pub glint: Option<Glint>,
    /// Swaying about a point of its box (a leaf about its stalk); still
    /// with Reduce Motion.
    pub sway: Option<Sway>,
}

/// A facet's sway about `pivot` (in its tuft's box, y-down): one full
/// cycle and how far into it it starts, in seconds, from and to, in
/// degrees (clockwise on screen).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sway {
    pub pivot: (f64, f64),
    pub period: f64,
    pub delay: f64,
    pub swing: (f64, f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glint {
    pub period: f64,
    pub delay: f64,
    pub faint: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// Its corners in turn.
    Polygon(&'static [(f64, f64)]),
    /// A pebble filling (x, y, width, height), y-down.
    Pebble((f64, f64, f64, f64), Radii),
    /// A closed outline of cubic curves: its start, then each curve's two
    /// control points and its end (a leaf).
    Curve(&'static [(f64, f64)]),
}

/// A stem: a cubic curve in its tuft's box (y-down, from its foot up),
/// stroked round, swaying about its foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stem {
    /// Start, two control points, end.
    pub curve: [(f64, f64); 4],
    pub width: f64,
    pub color: Token,
    /// One full sway, in seconds.
    pub period: f64,
    /// How far into its sway it starts, in seconds.
    pub delay: f64,
    /// The sway, from and to, in degrees (clockwise on screen).
    pub swing: (f64, f64),
}

/// Floaters rising and fading, spread across the pond.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floaters {
    pub count: usize,
    /// Diameters, given in turn.
    pub sizes: &'static [f64],
    pub shape: FloaterShape,
    /// The ring's line width.
    pub ring: f64,
    pub color: Token,
    /// How far each sways to one side then the other as it rises, in
    /// points (every other one the other way first).
    pub drift: f64,
    /// How far each rises, in points.
    pub rise: f64,
    /// The shortest and longest rise, in seconds.
    pub periods: (f64, f64),
}

/// What a floater is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloaterShape {
    /// A ring stroked `ring` wide (a soap bubble).
    Ring,
    /// A filled fleck of four points (a mote of crystal dust).
    Fleck,
    /// A filled round mote that twinkles as it drifts (pollen by day, a
    /// firefly by night).
    Mote,
    /// A far seagull, its two wings stroked `ring` wide: it flaps twice
    /// then glides as it drifts.
    Gull,
    /// A dandelion seed: a small seed, its beak, and a crown of fine rays
    /// stroked `ring` wide over it, carried along as it drifts.
    Seed,
}

/// How the window comes out of the creature and goes back into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Emergence {
    /// Its width and height, as a share of their own, when it starts.
    pub from: (f64, f64),
    /// The springs that stretch it out, across and up.
    pub x: Spring,
    pub y: Spring,
    /// How long the height waits at its start while the width opens, in
    /// seconds; below zero, how long the width waits while the height
    /// leaps.
    pub lag: f64,
    /// Between the creature's head and the window's bottom edge, in points.
    pub gap: f64,
    /// The scale the window is ordered out at, going back in.
    pub closed_scale: f64,
    /// How far the window leans at its start, in degrees (clockwise on
    /// screen), straightening as its height comes out; 0 upright.
    pub tilt: f64,
    /// It straightens as its width comes out instead (a leaf unfurling).
    pub unfurl: bool,
}

/// The contrast ratios its generator measured for each of `habitat`'s
/// themes and modes, to check its table against: (theme, dark, pair,
/// ratio).
#[cfg(test)]
pub fn measured(habitat: &Habitat) -> &'static [(&'static str, bool, &'static str, f64)] {
    if std::ptr::eq(habitat, &CAILLOU) {
        caillou_tokens::MEASURED
    } else if std::ptr::eq(habitat, &MELOW) {
        melow_tokens::MEASURED
    } else if std::ptr::eq(habitat, &SPRIG) {
        sprig_tokens::MEASURED
    } else if std::ptr::eq(habitat, &TIGGY) {
        tiggy_tokens::MEASURED
    } else {
        jelly_tokens::MEASURED
    }
}

thread_local! {
    /// The habitat of the creature on screen.
    static CURRENT: Cell<&'static Habitat> = const { Cell::new(&JELLY) };
}

/// The habitat of the kind `kind` (`creature::kind::Kind::id`); the jelly's
/// for a kind without one.
pub fn of(kind: &str) -> &'static Habitat {
    ALL.iter()
        .copied()
        .find(|habitat| habitat.creature.eq_ignore_ascii_case(kind))
        .unwrap_or(&JELLY)
}

/// The habitat of the creature on screen.
pub fn current() -> &'static Habitat {
    CURRENT.get()
}

/// The windows take the habitat of `kind` from now on; true when it
/// changed. Every view listening to the palette redraws (its colours, type
/// and forms are read again); views laid out once are the windows' to
/// build again (the core does, `Core::swap`).
pub fn set_current(kind: &str) -> bool {
    let habitat = of(kind);
    if std::ptr::eq(CURRENT.replace(habitat), habitat) {
        return false;
    }
    super::palette::redraw();
    true
}

/// The creature's name as text says it ("Wibble"), for the strings of the
/// base that name it.
pub fn name() -> &'static str {
    current().name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_has_its_habitat_and_the_jelly_is_the_default() {
        assert!(std::ptr::eq(of("jelly"), &JELLY));
        assert!(std::ptr::eq(of("Caillou"), &CAILLOU));
        assert!(std::ptr::eq(of("tiggy"), &TIGGY));
        assert!(std::ptr::eq(of("MELOW"), &MELOW));
        assert!(std::ptr::eq(of("Sprig"), &SPRIG));
        assert!(std::ptr::eq(of("dragon"), &JELLY));
        for kind in crate::creature::kind::KINDS {
            assert_eq!(of(kind.id).creature, kind.id);
            // A theme for every colour variant, in the same order.
            assert_eq!(of(kind.id).themes.len(), kind.variants.len());
        }
    }

    #[test]
    fn the_current_habitat_switches_and_says_so() {
        assert!(std::ptr::eq(current(), &JELLY));
        assert!(set_current("caillou"));
        assert!(!set_current("caillou"));
        assert!(std::ptr::eq(current(), &CAILLOU));
        assert!(set_current("jelly"));
        assert!(std::ptr::eq(current(), &JELLY));
    }

    #[test]
    fn the_caillou_has_a_habitat_of_its_own() {
        assert_ne!(CAILLOU.fonts, JELLY.fonts);
        assert_ne!(CAILLOU.forms, JELLY.forms);
        assert_ne!(CAILLOU.decor, JELLY.decor);
        assert_ne!(CAILLOU.emergence, JELLY.emergence);
        let names: Vec<_> = CAILLOU.themes.iter().map(|t| t.name).collect();
        assert_eq!(names, ["Amethyst", "Citrine", "Aquamarine", "Rose quartz"]);
        // Its themes are its own, none the jelly's.
        for theme in CAILLOU.themes {
            assert!(JELLY.themes.iter().all(|jelly| jelly.light != theme.light));
        }
        // A cave of layered stone where the jelly's pond has soft humps.
        assert!(JELLY.forms.ground.strata.is_none());
        let strata = CAILLOU.forms.ground.strata.expect("the caillou's strata");
        for edge in [strata.ledge, strata.sky[0], strata.sky[1]] {
            assert_eq!(edge.first().map(|p| p.0), Some(0.0));
            assert_eq!(edge.last().map(|p| p.0), Some(1.0));
            assert!(edge.windows(2).all(|w| w[0].0 < w[1].0), "left to right");
            assert!(edge.iter().any(|p| p.1 == 0.0), "its highest point");
            assert!(edge.iter().all(|p| p.1 >= 0.0));
        }
        // The ledge's facets stay within the hill over the ground's top.
        assert!(
            strata
                .ledge
                .iter()
                .all(|p| p.1 <= CAILLOU.forms.ground.hill)
        );
        assert!(
            strata
                .seams
                .iter()
                .all(|d| *d < CAILLOU.forms.ground.height)
        );
        // Its selected entries wear a crystal.
        assert_eq!(CAILLOU.forms.marker, Marker::Crystal);
        assert_eq!(JELLY.forms.marker, Marker::None);
        // Cut stones, smooth pebbles: its forms are cut, the jelly's not.
        assert!(CAILLOU.forms.pebbles.iter().flatten().all(|r| r.1 > 0.0));
        assert!(JELLY.forms.pebbles.iter().flatten().all(|r| r.1 == 0.0));
    }

    #[test]
    fn the_tiggy_has_a_habitat_of_its_own() {
        for other in [&JELLY, &CAILLOU] {
            assert_ne!(TIGGY.fonts, other.fonts);
            assert_ne!(TIGGY.forms, other.forms);
            assert_ne!(TIGGY.decor, other.decor);
            assert_ne!(TIGGY.emergence, other.emergence);
            // Its colours are its own, none another habitat's.
            for theme in TIGGY.themes {
                assert!(other.themes.iter().all(|t| t.light != theme.light));
                assert!(other.themes.iter().all(|t| t.dark != theme.dark));
            }
        }
        // A clearing of foliage where the pond has humps and the cave stone.
        assert!(JELLY.forms.ground.foliage.is_none());
        assert!(CAILLOU.forms.ground.foliage.is_none());
        let ground = TIGGY.forms.ground;
        assert!(ground.strata.is_none());
        let foliage = ground.foliage.expect("the tiggy's foliage");
        for edge in [
            foliage.ground,
            foliage.earth,
            foliage.sky[0],
            foliage.sky[1],
        ] {
            assert!(edge.windows(2).all(|w| w[0].0 < w[1].0), "left to right");
            assert_eq!(edge.last().map(|c| c.0), Some(1.0));
            assert!(edge.iter().all(|c| c.0 > 0.0 && c.1 > 0.0));
        }
        // The turf's clumps stay within the hill, the earth under them
        // within the ground.
        let tallest = |edge: &[(f64, f64)]| edge.iter().map(|c| c.1).fold(0.0, f64::max);
        assert!(tallest(foliage.ground) <= ground.hill);
        assert!(foliage.turf + tallest(foliage.earth) < ground.height);
        // Plump paw pads: round corners, never cut, the top edge dented as a
        // bean; a paw print on the selected entry.
        assert!(TIGGY.forms.pebbles.iter().flatten().all(|r| r.1 < 0.0));
        assert_eq!(TIGGY.forms.marker, Marker::Paw);
        // Its leaves sway about their stalks; its pollen twinkles.
        let swaying = TIGGY
            .decor
            .tufts
            .iter()
            .flat_map(|tuft| tuft.facets)
            .filter(|facet| facet.sway.is_some())
            .count();
        assert!(swaying >= 6, "{swaying}");
        assert_eq!(TIGGY.decor.floaters.shape, FloaterShape::Mote);
        // A facet swaying about a blade's foot (the flower) sways with it.
        for tuft in TIGGY.decor.tufts {
            for sway in tuft.facets.iter().filter_map(|facet| facet.sway) {
                if let Some(stem) = tuft.stems.iter().find(|s| s.curve[0] == sway.pivot) {
                    assert_eq!(
                        (stem.period, stem.delay, stem.swing),
                        (sway.period, sway.delay, sway.swing)
                    );
                }
            }
        }
        // A curve is its start and whole cubic curves.
        for facet in TIGGY.decor.tufts.iter().flat_map(|tuft| tuft.facets) {
            if let Shape::Curve(points) = facet.shape {
                assert_eq!((points.len() - 1) % 3, 0);
            }
        }
        // It crouches, then pounces: the height leaps before the width.
        assert!(TIGGY.emergence.lag < 0.0);
    }

    #[test]
    fn the_tiggys_themes_are_its_variants() {
        let names: Vec<_> = TIGGY.themes.iter().map(|t| t.name).collect();
        assert_eq!(names, ["Amber", "Snow", "Golden", "Midnight"]);
        for (theme, variant) in TIGGY
            .themes
            .iter()
            .zip(crate::creature::kind::TIGGY.variants)
        {
            assert!(theme.name.eq_ignore_ascii_case(variant.id));
        }
    }

    #[test]
    fn the_melow_has_a_habitat_of_its_own() {
        for other in [&JELLY, &CAILLOU, &TIGGY] {
            assert_ne!(MELOW.fonts, other.fonts);
            assert_ne!(MELOW.forms, other.forms);
            assert_ne!(MELOW.decor, other.decor);
            assert_ne!(MELOW.emergence, other.emergence);
            // Its colours are its own, none another habitat's.
            for theme in MELOW.themes {
                assert!(other.themes.iter().all(|t| t.light != theme.light));
                assert!(other.themes.iter().all(|t| t.dark != theme.dark));
            }
            // A shore is the melow's alone.
            assert!(other.forms.ground.shore.is_none());
            assert_eq!(other.emergence.tilt, 0.0);
        }
        // A shore where the pond has humps, the cave stone and the
        // clearing foliage.
        let ground = MELOW.forms.ground;
        assert!(ground.strata.is_none() && ground.foliage.is_none());
        let shore = ground.shore.expect("the melow's shore");
        for edge in [shore.foam, shore.sea, shore.sky[0], shore.sky[1]] {
            assert_eq!(edge.first().map(|p| p.0), Some(0.0));
            assert_eq!(edge.last().map(|p| p.0), Some(1.0));
            assert!(edge.windows(2).all(|w| w[0].0 < w[1].0), "left to right");
            assert!(edge.iter().all(|p| p.1 >= 0.0));
            // Swells, not a flat line: it rises and falls more than once.
            let turns = edge
                .windows(3)
                .filter(|w| (w[1].1 - w[0].1) * (w[2].1 - w[1].1) < 0.0)
                .count();
            assert!(turns >= 4, "{turns}");
        }
        // The foam stays within the hill, the sea under it within the
        // ground; it laps, slowly.
        let tallest = |edge: &[(f64, f64)]| edge.iter().map(|p| p.1).fold(0.0, f64::max);
        assert!(tallest(shore.foam) <= ground.hill);
        assert!(shore.wash + tallest(shore.sea) < ground.height);
        assert!(shore.lap > 0.0 && shore.lap <= 8.0);
        assert!(shore.period >= 6.0, "a lazy lap");
        // Surfboards whose top edge swells (the pebbles), never cut; an
        // arched window, plain round (it masks a flipped layer); a retro
        // sunset on the selected entry.
        assert!(MELOW.forms.pebbles.iter().flatten().all(|r| r.1 > 1.0));
        assert!(MELOW.forms.window.1 == 0.0);
        let w = MELOW.forms.window.0;
        assert!(w[0].0 > w[3].0 && w[1].0 > w[2].0, "fuller on top");
        assert_eq!(MELOW.forms.marker, Marker::Sun);
        // The frond sways as one about its foot; far gulls drift up.
        let palm = MELOW.decor.tufts[0];
        let sways: Vec<_> = palm.facets.iter().filter_map(|f| f.sway).collect();
        assert!(sways.len() >= 10, "{}", sways.len());
        assert!(sways.windows(2).all(|w| w[0] == w[1]));
        assert_eq!(MELOW.decor.floaters.shape, FloaterShape::Gull);
        assert!(MELOW.decor.floaters.ring > 0.0);
        for facet in MELOW.decor.tufts.iter().flat_map(|tuft| tuft.facets) {
            if let Shape::Curve(points) = facet.shape {
                assert_eq!((points.len() - 1) % 3, 0);
            }
        }
        // It rises like a lazy wave: wide and low at first, leaning, no
        // bounce to speak of.
        let e = MELOW.emergence;
        assert!(e.from.0 > 0.6 && e.from.1 < 0.1, "{:?}", e.from);
        assert!(e.tilt > 2.0 && e.tilt < 8.0);
        assert!(e.x.damping >= 0.8 && e.y.damping >= 0.75);
    }

    #[test]
    fn the_melows_themes_are_its_variants() {
        let names: Vec<_> = MELOW.themes.iter().map(|t| t.name).collect();
        assert_eq!(names, ["Honeydew", "Watermelon", "Cantaloupe", "Canary"]);
        for (theme, variant) in MELOW
            .themes
            .iter()
            .zip(crate::creature::kind::MELOW.variants)
        {
            assert!(theme.name.eq_ignore_ascii_case(variant.id));
        }
    }

    #[test]
    fn the_sprig_has_a_habitat_of_its_own() {
        for other in [&JELLY, &CAILLOU, &TIGGY, &MELOW] {
            assert_ne!(SPRIG.fonts, other.fonts);
            assert_ne!(SPRIG.forms, other.forms);
            assert_ne!(SPRIG.decor, other.decor);
            assert_ne!(SPRIG.emergence, other.emergence);
            // Its colours are its own, none another habitat's.
            for theme in SPRIG.themes {
                assert!(other.themes.iter().all(|t| t.light != theme.light));
                assert!(other.themes.iter().all(|t| t.dark != theme.dark));
            }
            // A sill, glass and an unfurling are the sprig's alone.
            assert!(other.forms.ground.sill.is_none());
            assert!(other.decor.panes.is_none());
            assert!(!other.emergence.unfurl);
            assert!(other.fonts.title.family != SPRIG.fonts.title.family);
        }
        // A windowsill where the others have humps, stone, foliage or a
        // shore; the sky's panes straight.
        let ground = SPRIG.forms.ground;
        assert!(ground.strata.is_none() && ground.foliage.is_none() && ground.shore.is_none());
        let sill = ground.sill.expect("the sprig's sill");
        assert_eq!(sill.top, ground.hill, "its whole top in the sun");
        assert!(sill.top + sill.shade.0 + sill.shade.1 < ground.height);
        assert!(sill.joints.windows(2).all(|w| w[0] < w[1]));
        assert!(sill.joints.iter().all(|j| *j > 0.0 && *j < 1.0));
        for hump in [ground.bank.0, ground.bank.1] {
            assert_eq!(hump, (0.0, 0.0));
        }
        for (left, right) in ground.sky {
            assert_eq!((left, right), ((0.0, 0.0), (0.0, 0.0)));
        }
        // Leaves: each pebble's two opposite corners round, the other two
        // tight, by turns; never cut.
        for size in SPRIG.forms.pebbles {
            for r in size {
                let [tl, tr, br, bl] = r.0;
                assert_eq!(r.1, 0.0);
                let main = tl.0 + br.0;
                let other = tr.0 + bl.0;
                assert!(
                    main > 2.0 * other || other > 2.0 * main,
                    "a leaf's diagonal: {r:?}"
                );
            }
        }
        assert_eq!(SPRIG.forms.marker, Marker::Sprout);
        // The glass: a bar or two up the sky, beams leaning one way, soft.
        let panes = SPRIG.decor.panes.expect("the sprig's glass");
        assert!(!panes.muntins.is_empty() && panes.muntins.len() <= 3);
        assert!(panes.muntins.iter().all(|m| *m > 0.25 && *m < 0.8));
        assert!(panes.bar > 0.0 && panes.bar <= 4.0);
        let beams = panes.beams;
        assert!(beams.slant > 10.0 && beams.slant < 40.0);
        assert!(beams.opacity > 0.0 && beams.opacity <= 0.6, "never a glow");
        assert!(beams.period >= 15.0, "as slow as the sun");
        // The fern sways as one about its foot, its stalk with it; the
        // seedling with its stem.
        for tuft in SPRIG.decor.tufts {
            for stem in tuft.stems {
                assert_eq!(stem.curve[0].1, tuft.size.1, "a stalk stands on the sill");
                let leaves: Vec<_> = tuft
                    .facets
                    .iter()
                    .filter_map(|f| f.sway)
                    .filter(|sway| sway.pivot == stem.curve[0])
                    .collect();
                assert!(leaves.len() >= 10, "{}", leaves.len());
                assert!(
                    leaves
                        .iter()
                        .all(|s| (s.period, s.delay, s.swing)
                            == (stem.period, stem.delay, stem.swing))
                );
            }
            for facet in tuft.facets {
                if let Shape::Curve(points) = facet.shape {
                    assert_eq!((points.len() - 1) % 3, 0);
                }
            }
        }
        assert_eq!(SPRIG.decor.floaters.shape, FloaterShape::Seed);
        assert!(SPRIG.decor.floaters.ring > 0.0);
        // It unfurls like a leaf: narrow and half its height at first,
        // leaning the other way from the melow's wave, the width waiting.
        let e = SPRIG.emergence;
        assert!(e.unfurl);
        assert!(e.from.0 < 0.2 && e.from.1 > 0.3, "{:?}", e.from);
        assert!(e.tilt < 0.0 && e.tilt > -8.0);
        assert!(e.lag < 0.0);
    }

    #[test]
    fn the_sprigs_themes_are_its_variants() {
        let names: Vec<_> = SPRIG.themes.iter().map(|t| t.name).collect();
        assert_eq!(names, ["Terracotta", "Glazed", "Moss", "Dusk"]);
        for (theme, variant) in SPRIG
            .themes
            .iter()
            .zip(crate::creature::kind::SPRIG.variants)
        {
            assert!(theme.name.eq_ignore_ascii_case(variant.id));
        }
    }

    #[test]
    fn every_habitats_fonts_are_whole_and_weighed_within_their_axes() {
        for habitat in ALL {
            let fonts = habitat.fonts;
            let w = fonts.weights;
            for (file, weights) in [
                (fonts.title, vec![w.display, w.title]),
                (fonts.text, vec![w.body, w.body_strong, w.small]),
                (fonts.mono, vec![w.label, w.figure, w.code]),
            ] {
                // A TrueType font's header.
                assert_eq!(&file.data[..4], &[0, 1, 0, 0], "{}", file.family);
                for weight in weights {
                    assert!(
                        (file.weights.0..=file.weights.1).contains(&weight),
                        "{}: {weight}",
                        file.family
                    );
                }
            }
            assert!(fonts.mono.mono, "{}", habitat.creature);
        }
    }
}
