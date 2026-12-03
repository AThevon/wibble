//! Wibble's design foundation (the design system's values, as code): the
//! palette and its tokens, type, spacing, pebble shapes, elevation, springs
//! and Reduce Motion, the icon set and the skinned views built on them.
//!
//! This is the skin. What pages exist and how they group is the flow, kept
//! elsewhere so it can be drawn in another skin. What belongs to one
//! creature (its themes, its decor) comes from its [`habitat`].

pub mod color;
pub mod elevation;
pub mod flourish;
pub mod habitat;
pub mod icons;
pub mod keyframes;
pub mod motion;
pub mod palette;
pub mod pebble;
pub mod sky;
pub mod space;
pub mod spring;
pub mod thought;
pub mod typography;
pub mod views;
pub mod watch;

pub use color::Rgb;
pub use elevation::Elevation;
pub use icons::Icon;
pub use palette::{Mode, Palette, Token};
pub use pebble::{PebbleSize, Radii, Variant};
pub use sky::SkyPhase;
pub use spring::Spring;
pub use typography::{Role, TextStyle};

use objc2::MainThreadMarker;

/// Loads the fonts and starts following the system's appearance and Reduce
/// Motion setting. Once, at launch, before any view is made.
pub fn start(mtm: MainThreadMarker) -> Result<(), String> {
    watch::start(mtm);
    typography::register()
}

#[cfg(test)]
mod contrast_tests {
    use super::habitat::{self, Habitat};
    use super::palette::Tokens;
    use super::*;

    /// Text on its background: 4.5:1 at least (docs/design.md).
    const TEXT: f64 = 4.5;
    /// A control's edge against what it sits on: 3:1 at least.
    const BOUNDARY: f64 = 3.0;

    fn pairs(t: &Tokens) -> [(&'static str, Rgb, Rgb); 10] {
        [
            ("ink_paper", t.ink, t.paper),
            ("ink2_paper", t.ink2, t.paper),
            ("ink2_paper2", t.ink2, t.paper2),
            ("onaccent_accent", t.onaccent, t.accent),
            ("loopink_loop", t.loopink, t.loop_),
            ("onmoss_moss", t.onmoss, t.moss),
            ("field_soil", t.field, t.soil),
            ("ink_field", t.ink, t.field),
            ("hint_field", t.hint, t.field),
            ("rim_soil", t.rim, t.soil),
        ]
    }

    /// Every habitat's every theme, in light and dark, with its habitat
    /// (two habitats may name a theme alike: the jelly's and the tiggy's
    /// Midnight).
    fn every_palette_of()
    -> impl Iterator<Item = (&'static Habitat, &'static str, Mode, &'static Tokens)> {
        habitat::ALL.iter().copied().flat_map(|habitat| {
            habitat.themes.iter().flat_map(move |theme| {
                [
                    (habitat, theme.name, Mode::Light, &theme.light),
                    (habitat, theme.name, Mode::Dark, &theme.dark),
                ]
            })
        })
    }

    /// Every habitat's every theme, in light and dark.
    fn every_palette() -> impl Iterator<Item = (&'static str, Mode, &'static Tokens)> {
        every_palette_of().map(|(_, theme, mode, tokens)| (theme, mode, tokens))
    }

    #[test]
    fn the_table_matches_what_the_generator_measured() {
        for (habitat, theme, mode, tokens) in every_palette_of() {
            for (pair, a, b) in pairs(tokens) {
                let (_, _, _, measured) = habitat::measured(habitat)
                    .iter()
                    .find(|(t, dark, p, _)| {
                        *t == theme && *dark == (mode == Mode::Dark) && *p == pair
                    })
                    .unwrap_or_else(|| panic!("{theme} {mode:?} {pair} not measured"));
                let ratio = a.contrast(b);
                assert!(
                    (ratio - measured).abs() < 0.01,
                    "{theme} {mode:?} {pair}: {ratio:.2} vs {measured}"
                );
            }
        }
    }

    #[test]
    fn selected_text_reads_and_shows_in_every_theme() {
        for (theme, mode, t) in every_palette() {
            let fill = palette::selection(t);
            let ratio = t.ink.contrast(fill);
            assert!(
                ratio >= TEXT,
                "{theme} {mode:?}: ink on selection {ratio:.2}"
            );
            // Tinted enough to tell from the turn it lies on.
            let apart = fill.contrast(t.paper2);
            assert!(
                apart >= 1.3,
                "{theme} {mode:?}: selection melts, {apart:.2}"
            );
        }
    }

    #[test]
    fn every_theme_and_mode_meets_master_thresholds() {
        for (theme, mode, t) in every_palette() {
            let text = [
                ("ink on paper", t.ink, t.paper),
                ("ink2 on paper", t.ink2, t.paper),
                ("ink2 on paper2", t.ink2, t.paper2),
                ("ink on paper2", t.ink, t.paper2),
                ("text on accent", t.onaccent, t.accent),
                ("loopink on loop", t.loopink, t.loop_),
                ("onmoss on moss", t.onmoss, t.moss),
                ("ink on field", t.ink, t.field),
                ("hint on field", t.hint, t.field),
                ("paper on error", t.paper, t.error),
            ];
            for (what, fg, bg) in text {
                let ratio = fg.contrast(bg);
                assert!(ratio >= TEXT, "{theme} {mode:?}: {what} is {ratio:.2}");
            }
            // The input's edge on the ground: its own fill in light, its rim in dark.
            let edge = match mode {
                Mode::Light => t.field,
                Mode::Dark => t.rim,
            };
            let ratio = edge.contrast(t.soil);
            assert!(ratio >= BOUNDARY, "{theme} {mode:?}: input edge {ratio:.2}");
            // Seeds on the ground.
            let ratio = t.moss.contrast(t.soil);
            assert!(ratio >= BOUNDARY, "{theme} {mode:?}: seed {ratio:.2}");
            // The primary button on paper.
            let ratio = t.accent.contrast(t.paper);
            assert!(
                ratio >= BOUNDARY,
                "{theme} {mode:?}: accent on paper {ratio:.2}"
            );
            // The focus ring: loop where it shows, loopink edging it in light.
            let ring = match mode {
                Mode::Light => t.loopink,
                Mode::Dark => t.loop_,
            };
            for (surface, bg) in [
                ("paper", t.paper),
                ("paper2", t.paper2),
                ("day sky", t.sky[2][0]),
            ] {
                let ratio = ring.contrast(bg);
                assert!(
                    ratio >= BOUNDARY,
                    "{theme} {mode:?}: focus ring on {surface} {ratio:.2}"
                );
            }
        }
    }

    #[test]
    fn what_lies_on_the_sky_stays_apart_from_it_at_every_hour() {
        for (theme, mode, t) in every_palette() {
            for (phase, (bands, phased)) in t.sky.iter().zip(&t.phased).enumerate() {
                let low = bands[2];
                // A shadow is always darker than what it falls on.
                assert!(
                    phased.skycast.luminance() < low.luminance(),
                    "{theme} {mode:?} phase {phase}: the shadow on the sky glows"
                );
                assert!(
                    phased.soilcast.luminance() < phased.soil.luminance(),
                    "{theme} {mode:?} phase {phase}: the shadow on the ground glows"
                );
                // In light the ground is the darker layer.
                if mode == Mode::Light {
                    assert!(phased.soil.luminance() < low.luminance(), "{theme} {phase}");
                }
                // What sits on the ground still reads on it.
                let edge = match mode {
                    Mode::Light => t.field,
                    Mode::Dark => t.rim,
                };
                for (what, color) in [("input edge", edge), ("seed", t.moss)] {
                    let ratio = color.contrast(phased.soil);
                    assert!(
                        ratio >= BOUNDARY,
                        "{theme} {mode:?} phase {phase}: {what} {ratio:.2}"
                    );
                }
            }
            // The day's are the table's.
            assert_eq!(t.phased[2].soil, t.soil);
            assert_eq!(t.phased[2].soilcast, t.soilcast);
        }
    }

    #[test]
    fn no_surface_is_pure_black_or_white() {
        let (white, black) = (Rgb::hex(0xFFFFFF), Rgb::hex(0x000000));
        for (theme, mode, t) in every_palette() {
            let surfaces = [
                t.paper, t.paper2, t.field, t.soil, t.accent, t.moss, t.loop_,
            ]
            .into_iter()
            .chain(t.phased.iter().map(|phased| phased.soil))
            .chain(t.sky.iter().flatten().copied());
            for surface in surfaces {
                assert!(
                    surface != white && surface != black,
                    "{theme} {mode:?}: {surface:?}"
                );
            }
        }
    }
}
