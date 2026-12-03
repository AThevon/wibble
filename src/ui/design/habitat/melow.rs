//! The melow's beach at golden hour: a palm frond hanging in by the
//! window's left edge, its leaflets hanging from its arch, beach grass at
//! its foot; on the right a tuft of beach grass and a starfish lying where
//! the foam laps, all swaying lazily; far seagulls drifting up, flapping
//! twice then gliding; the sea for a ground, a ribbon of foam lapping over
//! it, the sky's stripes long low swells; its four themes (one per
//! melon), a window that rises like a lazy wave, leaning, then
//! straightens, Gluten, Lexend and Overpass Mono, surfboard pebbles whose
//! top edge swells, an arched window, and a little retro sunset on the
//! selected entry.

use super::melow_tokens::MELOW_THEMES;
use super::{
    Decor, Depth, Emergence, Facet, FloaterShape, Floaters, FontFile, Fonts, Forms, Ground,
    Habitat, Marker, Shape, Shore, Side, Stem, Sway, Tuft, Weights,
};
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::Radii;
use crate::ui::design::spring::Spring;

/// Gluten, for titles (assets/fonts, SIL OFL 1.1): soft and bouncy, a
/// relaxed retro letter from a summer in the seventies.
const GLUTEN: FontFile = FontFile {
    family: "Gluten",
    data: include_bytes!("../../../../assets/fonts/Gluten-Variable.ttf"),
    weights: (100.0, 900.0),
    optical_size: None,
    mono: false,
};

/// Lexend, for what is read (assets/fonts, SIL OFL 1.1): a wide, airy
/// sans made to be read with ease, in no hurry.
const LEXEND: FontFile = FontFile {
    family: "Lexend",
    data: include_bytes!("../../../../assets/fonts/Lexend-Variable.ttf"),
    weights: (100.0, 900.0),
    optical_size: None,
    mono: false,
};

/// Overpass Mono, for figures and labels (assets/fonts, SIL OFL 1.1): the
/// highway signs' letters on the road to the beach, in a mono.
const OVERPASS_MONO: FontFile = FontFile {
    family: "Overpass Mono",
    data: include_bytes!("../../../../assets/fonts/OverpassMono-Variable.ttf"),
    weights: (300.0, 700.0),
    optical_size: None,
    mono: true,
};

const FONTS: Fonts = Fonts {
    title: GLUTEN,
    text: LEXEND,
    mono: OVERPASS_MONO,
    weights: Weights {
        display: 400.0,
        title: 430.0,
        body: 360.0,
        body_strong: 540.0,
        small: 380.0,
        label: 560.0,
        figure: 600.0,
        code: 450.0,
    },
};

/// How far a pebble's top edge swells over its corners, of its height
/// (`Radii::swell`, 4 pt at most).
const SWELL: f64 = 0.07;

const fn r(tl: (f64, f64), tr: (f64, f64), br: (f64, f64), bl: (f64, f64)) -> Radii {
    Radii::swell([tl, tr, br, bl], SWELL)
}

/// Surfboards: one end round as a pill, the other tighter, by turns; the
/// top edge a long low swell cresting right of its middle; a soft step
/// under them, an arched window (its top corners fuller than its feet).
const FORMS: Forms = Forms {
    pebbles: [
        [
            r((13., 13.), (8., 10.), (8., 10.), (13., 13.)),
            r((8., 10.), (13., 13.), (13., 13.), (8., 10.)),
            r((12., 12.), (8., 9.), (12., 13.), (8., 9.)),
        ],
        [
            r((18., 18.), (11., 13.), (11., 13.), (18., 18.)),
            r((11., 13.), (18., 18.), (18., 18.), (11., 13.)),
            r((17., 17.), (11., 12.), (17., 18.), (11., 12.)),
        ],
        [
            r((30., 30.), (18., 20.), (18., 20.), (30., 30.)),
            r((18., 20.), (30., 30.), (30., 30.), (18., 20.)),
            r((28., 28.), (18., 19.), (28., 30.), (18., 19.)),
        ],
    ],
    window: Radii::round([(44., 42.), (44., 42.), (30., 28.), (30., 28.)]),
    depth: Depth {
        raised: 3.5,
        grounded: 3.0,
        sheet: 5.0,
        floating: 5.5,
        case: 8.0,
    },
    ground: Ground {
        hill: 10.0,
        height: 18.0,
        bank: ((0.4, 10.0), (0.6, 10.0)),
        sky: [((0.6, 14.0), (0.4, 12.0)), ((0.35, 12.0), (0.65, 14.0))],
        cut: 0.0,
        strata: None,
        foliage: None,
        sill: None,
        shore: Some(Shore {
            foam: &FOAM,
            wash: 4.0,
            sea: &SEA,
            lap: 5.0,
            period: 9.0,
            sky: [&HORIZON, &SWELLS],
        }),
    },
    marker: Marker::Sun,
};

/// The foam's edge: little waves, a crest every tenth of the width or so.
const FOAM: [(f64, f64); 13] = [
    (0.0, 4.0),
    (0.07, 8.0),
    (0.15, 3.0),
    (0.24, 7.0),
    (0.33, 2.5),
    (0.43, 9.0),
    (0.52, 4.0),
    (0.6, 7.5),
    (0.7, 3.0),
    (0.79, 8.0),
    (0.88, 3.5),
    (0.95, 6.5),
    (1.0, 4.5),
];

/// The sea's own edge under the foam, out of step with it: the foam is
/// thick here, gone there.
const SEA: [(f64, f64); 12] = [
    (0.0, 3.0),
    (0.1, 6.0),
    (0.19, 2.0),
    (0.29, 5.5),
    (0.38, 1.5),
    (0.48, 6.0),
    (0.57, 2.5),
    (0.66, 5.0),
    (0.76, 2.0),
    (0.85, 6.0),
    (0.93, 2.5),
    (1.0, 4.0),
];

/// The sky's lower stripes: long, low swells, the nearer one deeper.
const HORIZON: [(f64, f64); 7] = [
    (0.0, 2.0),
    (0.18, 6.0),
    (0.36, 1.0),
    (0.55, 7.0),
    (0.74, 2.0),
    (0.9, 6.0),
    (1.0, 3.0),
];
const SWELLS: [(f64, f64); 8] = [
    (0.0, 5.0),
    (0.12, 11.0),
    (0.27, 3.0),
    (0.43, 12.0),
    (0.6, 4.0),
    (0.76, 11.0),
    (0.9, 3.0),
    (1.0, 7.0),
];

// The palm frond, in a 60 by 132 box (y-down, standing on its bottom, the
// window's edge at its left): its stalk rising by the edge and arching
// over to the left, its leaflets hanging from the arch, the lit ones in
// front (`moss`), the ones behind in shade (`moss2`). Each leaflet is a
// narrow blade from the stalk, bowed, its tip down (each a start and
// three cubic curves back to it).
const FROND_LIT: [&[(f64, f64)]; 9] = [
    &[
        (12.6, 53.8),
        (11.0, 67.1),
        (3.7, 83.3),
        (-0.6, 90.4),
        (0.2, 82.3),
        (4.1, 65.1),
        (11.9, 50.2),
        (11.9, 50.2),
        (12.6, 53.8),
        (12.6, 53.8),
    ],
    &[
        (11.3, 46.8),
        (9.0, 59.0),
        (1.2, 73.8),
        (-3.3, 80.3),
        (-2.2, 72.6),
        (2.2, 56.7),
        (10.4, 43.3),
        (10.4, 43.3),
        (11.3, 46.8),
        (11.3, 46.8),
    ],
    &[
        (9.7, 40.6),
        (6.5, 51.8),
        (-2.0, 65.0),
        (-6.8, 70.7),
        (-5.3, 63.5),
        (-0.1, 48.9),
        (8.6, 37.2),
        (8.6, 37.2),
        (9.7, 40.6),
        (9.7, 40.6),
    ],
    &[
        (7.9, 35.4),
        (3.5, 45.4),
        (-5.8, 56.7),
        (-10.9, 61.6),
        (-8.9, 54.9),
        (-2.8, 41.8),
        (6.3, 32.1),
        (6.3, 32.1),
        (7.9, 35.4),
        (7.9, 35.4),
    ],
    &[
        (5.8, 31.1),
        (0.1, 39.9),
        (-9.8, 49.3),
        (-15.0, 53.1),
        (-12.6, 47.1),
        (-5.6, 35.6),
        (3.7, 28.2),
        (3.7, 28.2),
        (5.8, 31.1),
        (5.8, 31.1),
    ],
    &[
        (3.4, 27.8),
        (-3.1, 35.7),
        (-13.0, 43.3),
        (-18.3, 46.3),
        (-15.7, 40.8),
        (-8.3, 30.8),
        (0.6, 25.5),
        (0.6, 25.5),
        (3.4, 27.8),
        (3.4, 27.8),
    ],
    &[
        (0.6, 25.5),
        (-5.6, 33.1),
        (-15.0, 39.7),
        (-19.9, 42.3),
        (-17.6, 37.2),
        (-10.8, 28.1),
        (-2.8, 24.3),
        (-2.8, 24.3),
        (0.6, 25.5),
        (0.6, 25.5),
    ],
    &[
        (-2.2, 24.4),
        (-7.5, 32.2),
        (-15.9, 38.5),
        (-20.5, 41.0),
        (-18.6, 36.1),
        (-12.9, 27.4),
        (-5.8, 24.4),
        (-5.8, 24.4),
        (-2.2, 24.4),
        (-2.2, 24.4),
    ],
    &[
        (-5.5, 24.4),
        (-9.5, 32.1),
        (-17.0, 38.3),
        (-21.2, 40.8),
        (-19.8, 36.1),
        (-15.2, 27.8),
        (-8.9, 25.4),
        (-8.9, 25.4),
        (-5.5, 24.4),
        (-5.5, 24.4),
    ],
];
const FROND_SHADE: [&[(f64, f64)]; 9] = [
    &[
        (11.9, 50.2),
        (15.7, 61.5),
        (25.5, 74.4),
        (30.8, 79.9),
        (28.6, 72.7),
        (22.0, 58.0),
        (11.2, 46.6),
        (11.2, 46.6),
        (11.9, 50.2),
        (11.9, 50.2),
    ],
    &[
        (10.5, 43.6),
        (13.8, 54.1),
        (23.2, 66.1),
        (28.3, 71.2),
        (26.3, 64.3),
        (20.0, 50.5),
        (9.5, 40.1),
        (9.5, 40.1),
        (10.5, 43.6),
        (10.5, 43.6),
    ],
    &[
        (8.8, 37.9),
        (11.4, 47.6),
        (20.3, 58.8),
        (25.2, 63.6),
        (23.4, 57.0),
        (17.7, 44.1),
        (7.5, 34.5),
        (7.5, 34.5),
        (8.8, 37.9),
        (8.8, 37.9),
    ],
    &[
        (6.9, 33.1),
        (14.8, 38.9),
        (19.8, 51.0),
        (21.2, 57.2),
        (16.6, 52.7),
        (8.5, 42.2),
        (5.1, 30.0),
        (5.1, 30.0),
        (6.9, 33.1),
        (6.9, 33.1),
    ],
    &[
        (4.6, 29.3),
        (11.3, 35.0),
        (15.2, 46.5),
        (16.0, 52.3),
        (11.9, 47.9),
        (4.8, 37.9),
        (2.2, 26.7),
        (2.2, 26.7),
        (4.6, 29.3),
        (4.6, 29.3),
    ],
    &[
        (2.1, 26.5),
        (7.2, 32.5),
        (9.4, 43.3),
        (9.6, 48.7),
        (6.0, 44.4),
        (0.3, 34.7),
        (-1.1, 24.7),
        (-1.1, 24.7),
        (2.1, 26.5),
        (2.1, 26.5),
    ],
    &[
        (-1.0, 24.7),
        (2.7, 31.1),
        (3.6, 41.1),
        (3.2, 46.0),
        (0.1, 41.7),
        (-4.4, 32.5),
        (-4.6, 24.3),
        (-4.6, 24.3),
        (-1.0, 24.7),
        (-1.0, 24.7),
    ],
    &[
        (-4.1, 24.3),
        (-0.9, 30.7),
        (-0.6, 39.8),
        (-1.2, 44.3),
        (-4.1, 40.3),
        (-8.0, 31.7),
        (-7.7, 24.9),
        (-7.7, 24.9),
        (-4.1, 24.3),
        (-4.1, 24.3),
    ],
    &[
        (-7.6, 24.9),
        (-4.5, 31.1),
        (-4.4, 39.3),
        (-5.2, 43.5),
        (-8.0, 39.8),
        (-11.6, 32.0),
        (-10.9, 26.4),
        (-10.9, 26.4),
        (-7.6, 24.9),
        (-7.6, 24.9),
    ],
];
const RACHIS: [(f64, f64); 13] = [
    (13.6, 132.0),
    (15.9, 72.1),
    (13.4, 14.3),
    (-9.9, 26.2),
    (-9.9, 26.2),
    (-10.1, 25.8),
    (-10.1, 25.8),
    (14.6, 13.7),
    (18.1, 71.9),
    (16.4, 132.0),
    (16.4, 132.0),
    (13.6, 132.0),
    (13.6, 132.0),
];
const STARFISH: [(f64, f64); 31] = [
    (14.9, 98.2),
    (16.4, 96.1),
    (16.2, 94.0),
    (17.6, 94.4),
    (19.1, 94.8),
    (17.9, 96.5),
    (18.3, 99.1),
    (20.8, 99.9),
    (22.7, 99.0),
    (22.8, 100.5),
    (22.9, 102.0),
    (20.9, 101.5),
    (18.5, 102.6),
    (18.5, 105.2),
    (19.9, 106.7),
    (18.5, 107.3),
    (17.2, 107.9),
    (17.1, 105.8),
    (15.3, 103.9),
    (12.8, 104.7),
    (11.8, 106.5),
    (10.8, 105.4),
    (9.8, 104.2),
    (11.8, 103.5),
    (13.0, 101.2),
    (11.5, 99.1),
    (9.4, 98.7),
    (10.2, 97.4),
    (11.0, 96.1),
    (12.3, 97.8),
    (14.9, 98.2),
];
const STARFISH_CAST: [(f64, f64); 31] = [
    (14.9, 99.7),
    (16.4, 97.6),
    (16.2, 95.5),
    (17.6, 95.9),
    (19.1, 96.3),
    (17.9, 98.0),
    (18.3, 100.6),
    (20.8, 101.4),
    (22.7, 100.5),
    (22.8, 102.0),
    (22.9, 103.5),
    (20.9, 103.0),
    (18.5, 104.1),
    (18.5, 106.7),
    (19.9, 108.2),
    (18.5, 108.8),
    (17.2, 109.4),
    (17.1, 107.3),
    (15.3, 105.4),
    (12.8, 106.2),
    (11.8, 108.0),
    (10.8, 106.9),
    (9.8, 105.7),
    (11.8, 105.0),
    (13.0, 102.7),
    (11.5, 100.6),
    (9.4, 100.2),
    (10.2, 98.9),
    (11.0, 97.6),
    (12.3, 99.3),
    (14.9, 99.7),
];

/// The frond's wind about its foot: slow, small, never in a hurry.
const FROND_SWAY: Sway = Sway {
    pivot: (15.0, 132.0),
    period: 7.6,
    delay: 0.0,
    swing: (-2.5, 2.0),
};

const fn leaf(shape: Shape, color: Token, sway: Option<Sway>) -> Facet {
    Facet {
        shape,
        color,
        glint: None,
        sway,
    }
}

/// A frond's leaflets, swaying with it.
const fn leaflets<const N: usize>(blades: [&'static [(f64, f64)]; N], color: Token) -> [Facet; N] {
    let mut facets = [leaf(Shape::Curve(&[]), color, None); N];
    let mut i = 0;
    while i < N {
        facets[i] = leaf(Shape::Curve(blades[i]), color, Some(FROND_SWAY));
        i += 1;
    }
    facets
}

/// The frond: its leaflets in shade behind, its stalk, the lit ones in
/// front.
const PALM: [Facet; 19] = {
    let shade = leaflets(FROND_SHADE, Token::Moss2);
    let lit = leaflets(FROND_LIT, Token::Moss);
    let mut facets = [leaf(Shape::Curve(&RACHIS), Token::Moss2, Some(FROND_SWAY)); 19];
    let mut i = 0;
    while i < 9 {
        facets[i] = shade[i];
        facets[10 + i] = lit[i];
        i += 1;
    }
    facets
};

/// A blade of beach grass, its sway cycle and where it starts in it: thin,
/// long, lazy.
const fn blade(curve: [(f64, f64); 4], width: f64, color: Token, period: f64, delay: f64) -> Stem {
    Stem {
        curve,
        width,
        color,
        period,
        delay,
        swing: (-3.0, 4.0),
    }
}

/// Two blades at the frond's foot.
const GRASS_LEFT: [Stem; 3] = [
    blade(
        [(24.0, 128.0), (23.0, 116.0), (20.0, 108.0), (14.0, 101.0)],
        2.4,
        Token::Moss,
        6.2,
        0.8,
    ),
    blade(
        [(28.0, 128.0), (28.0, 114.0), (27.0, 104.0), (24.0, 94.0)],
        2.2,
        Token::Moss2,
        7.0,
        2.4,
    ),
    blade(
        [(6.0, 128.0), (5.0, 118.0), (3.0, 112.0), (-1.0, 107.0)],
        2.2,
        Token::Moss2,
        5.6,
        3.6,
    ),
];

/// The tuft of beach grass on the right (drawn mirrored, its x from the
/// window's right edge).
const GRASS_RIGHT: [Stem; 6] = [
    blade(
        [(24.0, 96.0), (22.0, 76.0), (16.0, 58.0), (8.0, 44.0)],
        2.6,
        Token::Moss,
        6.8,
        0.0,
    ),
    blade(
        [(28.0, 96.0), (27.0, 72.0), (24.0, 52.0), (19.0, 32.0)],
        2.4,
        Token::Moss2,
        7.6,
        1.4,
    ),
    blade(
        [(31.0, 96.0), (31.0, 80.0), (30.0, 68.0), (27.0, 56.0)],
        2.2,
        Token::Moss,
        5.8,
        2.6,
    ),
    blade(
        [(20.0, 96.0), (17.0, 86.0), (11.0, 78.0), (2.0, 74.0)],
        2.2,
        Token::Moss2,
        6.4,
        3.3,
    ),
    blade(
        [(34.0, 96.0), (35.0, 84.0), (38.0, 76.0), (42.0, 70.0)],
        2.2,
        Token::Moss2,
        7.2,
        4.1,
    ),
    blade(
        [(26.0, 96.0), (25.0, 84.0), (21.0, 74.0), (15.0, 66.0)],
        2.0,
        Token::Moss,
        6.0,
        5.0,
    ),
];

/// A starfish lying where the foam laps, on its crisp shadow.
const STARFISH_ON_SAND: [Facet; 2] = [
    leaf(Shape::Curve(&STARFISH_CAST), Token::AccentCast, None),
    leaf(Shape::Curve(&STARFISH), Token::Accent, None),
];

const TUFTS: [Tuft; 2] = [
    Tuft {
        side: Side::Left,
        inset: 2.0,
        size: (60.0, 132.0),
        mirrored: false,
        facets: &PALM,
        stems: &GRASS_LEFT,
    },
    Tuft {
        side: Side::Right,
        inset: 2.0,
        size: (54.0, 100.0),
        mirrored: true,
        facets: &STARFISH_ON_SAND,
        stems: &GRASS_RIGHT,
    },
];

/// The beach's decor: the frond, the grass, the starfish, far gulls.
const DECOR: Decor = Decor {
    tufts: &TUFTS,
    panes: None,
    floaters: Floaters {
        count: 5,
        sizes: &[11.0, 9.0, 13.0],
        shape: FloaterShape::Gull,
        ring: 1.6,
        color: Token::Rim,
        drift: 26.0,
        rise: 80.0,
        periods: (11.0, 14.0),
    },
};

/// A lazy wave: the window starts as a wide, low swell (78 % wide, 5 %
/// high), leaning 4.5 degrees, and rises slowly with no bounce to speak
/// of (0.6 / 0.8) as its width settles (0.5 / 0.9), straightening as it
/// comes; 8 pt over the head, ordered out at 12 % going back in.
const EMERGENCE: Emergence = Emergence {
    from: (0.78, 0.05),
    x: Spring::new(0.5, 0.9),
    y: Spring::new(0.6, 0.8),
    lag: 0.0,
    gap: 8.0,
    closed_scale: 0.12,
    tilt: 4.5,
    unfurl: false,
};

pub static MELOW: Habitat = Habitat {
    creature: "melow",
    name: "Wibble",
    themes: &MELOW_THEMES,
    decor: DECOR,
    emergence: EMERGENCE,
    fonts: FONTS,
    forms: FORMS,
};
