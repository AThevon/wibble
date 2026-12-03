//! The caillou's riverbed, under a cave's wall: a cluster of crystals among
//! pebbles on the left of the ground, a little cairn of stacked stones and
//! two crystals on the right, flecks of crystal dust drifting up through
//! the strata of the wall, its four themes (one per stone), a window that
//! cracks open across before it lifts, heavy and without a bounce,
//! Fraunces, Karla and Spline Sans Mono, and cut stones for pebbles on
//! deeper crisp shadows.

use super::caillou_tokens::CAILLOU_THEMES;
use super::{
    Decor, Depth, Emergence, Facet, FloaterShape, Floaters, FontFile, Fonts, Forms, Glint, Ground,
    Habitat, Marker, Shape, Side, Strata, Tuft, Weights,
};
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::Radii;
use crate::ui::design::spring::Spring;

/// How far every corner of the caillou's paper is cut flat: a facet, its
/// ends still soft.
const CUT: f64 = 0.48;

/// Fraunces, for titles (assets/fonts, SIL OFL 1.1): a soft old-style
/// serif whose wonky letters lean a little, as a caillou does.
const FRAUNCES: FontFile = FontFile {
    family: "Fraunces",
    data: include_bytes!("../../../../assets/fonts/Fraunces-Variable.ttf"),
    weights: (100.0, 900.0),
    optical_size: Some((9.0, 144.0)),
    mono: false,
};

/// Karla, for what is read (assets/fonts, SIL OFL 1.1): a warm grotesque,
/// open and plain at small sizes.
const KARLA: FontFile = FontFile {
    family: "Karla",
    data: include_bytes!("../../../../assets/fonts/Karla-Variable.ttf"),
    weights: (200.0, 800.0),
    optical_size: None,
    mono: false,
};

/// Spline Sans Mono, for figures and labels (assets/fonts, SIL OFL 1.1):
/// a mono worn round at its corners.
const SPLINE_MONO: FontFile = FontFile {
    family: "Spline Sans Mono",
    data: include_bytes!("../../../../assets/fonts/SplineSansMono-Variable.ttf"),
    weights: (300.0, 700.0),
    optical_size: None,
    mono: true,
};

const FONTS: Fonts = Fonts {
    title: FRAUNCES,
    text: KARLA,
    mono: SPLINE_MONO,
    weights: Weights {
        display: 500.0,
        title: 560.0,
        body: 400.0,
        body_strong: 640.0,
        small: 400.0,
        label: 500.0,
        figure: 560.0,
        code: 400.0,
    },
};

const fn r(tl: (f64, f64), tr: (f64, f64), br: (f64, f64), bl: (f64, f64)) -> Radii {
    Radii([tl, tr, br, bl], CUT)
}

const FORMS: Forms = Forms {
    pebbles: [
        [
            r((8., 9.), (12., 11.), (9., 12.), (13., 10.)),
            r((12., 11.), (8., 10.), (13., 12.), (9., 9.)),
            r((10., 12.), (13., 9.), (8., 10.), (12., 12.)),
        ],
        [
            r((12., 13.), (18., 15.), (12., 16.), (20., 14.)),
            r((19., 15.), (11., 12.), (20., 16.), (13., 14.)),
            r((15., 17.), (20., 13.), (10., 12.), (17., 15.)),
        ],
        [
            r((18., 20.), (28., 22.), (16., 24.), (30., 22.)),
            r((28., 22.), (18., 24.), (30., 20.), (16., 22.)),
            r((24., 26.), (16., 18.), (28., 26.), (20., 16.)),
        ],
    ],
    window: Radii([(34., 30.), (24., 26.), (30., 24.), (22., 28.)], 0.42),
    depth: Depth {
        raised: 4.0,
        grounded: 4.0,
        sheet: 5.0,
        floating: 6.0,
        case: 8.0,
    },
    ground: Ground {
        hill: 7.0,
        height: 20.0,
        bank: ((0.16, 7.0), (0.84, 9.0)),
        sky: [((0.7, 16.0), (0.3, 11.0)), ((0.28, 12.0), (0.72, 18.0))],
        cut: 0.7,
        strata: Some(Strata {
            ledge: &LEDGE,
            seams: &[9.0, 15.0],
            sky: [&LIP_HIGH, &LIP_LOW],
        }),
        foliage: None,
        sill: None,
        shore: None,
    },
    marker: Marker::Crystal,
};

/// The riverbed's ledge: a rock shelf broken in uneven facets, never a wave.
const LEDGE: [(f64, f64); 14] = [
    (0.0, 4.0),
    (0.05, 1.5),
    (0.12, 3.5),
    (0.2, 0.0),
    (0.29, 2.5),
    (0.36, 5.5),
    (0.45, 3.0),
    (0.53, 6.0),
    (0.61, 2.0),
    (0.7, 4.5),
    (0.79, 1.0),
    (0.87, 3.5),
    (0.94, 0.5),
    (1.0, 3.0),
];

/// The cave's lip over the window: the sky's bands hang in layers of rock,
/// deeper toward the middle, their edges broken in facets.
const LIP_HIGH: [(f64, f64); 11] = [
    (0.0, 0.0),
    (0.09, 3.0),
    (0.18, 1.5),
    (0.3, 7.0),
    (0.41, 5.0),
    (0.52, 10.0),
    (0.63, 8.0),
    (0.74, 12.0),
    (0.84, 6.0),
    (0.93, 4.0),
    (1.0, 1.0),
];
const LIP_LOW: [(f64, f64); 12] = [
    (0.0, 2.0),
    (0.07, 6.0),
    (0.15, 4.0),
    (0.24, 9.0),
    (0.33, 6.5),
    (0.42, 12.0),
    (0.5, 10.0),
    (0.6, 14.0),
    (0.7, 8.0),
    (0.8, 5.0),
    (0.9, 1.5),
    (1.0, 0.0),
];

/// A crystal's three faces: the one catching the light, its front, its
/// side in shade.
const fn crystal(
    light: &'static [(f64, f64)],
    main: &'static [(f64, f64)],
    dark: &'static [(f64, f64)],
    glint: Glint,
) -> [Facet; 3] {
    [
        Facet {
            shape: Shape::Polygon(dark),
            color: Token::AccentCast,
            glint: None,
            sway: None,
        },
        Facet {
            shape: Shape::Polygon(main),
            color: Token::Accent,
            glint: None,
            sway: None,
        },
        Facet {
            shape: Shape::Polygon(light),
            color: Token::Bubble,
            glint: Some(glint),
            sway: None,
        },
    ]
}

/// A pebble lying in (x, y, width, height), y-down, on its crisp shadow.
const fn pebble(rect: (f64, f64, f64, f64), corners: Radii, color: Token) -> [Facet; 2] {
    let (x, y, w, h) = rect;
    [
        Facet {
            shape: Shape::Pebble((x, y + 2.5, w, h), corners),
            color: Token::SoilCast,
            glint: None,
            sway: None,
        },
        Facet {
            shape: Shape::Pebble(rect, corners),
            color,
            glint: None,
            sway: None,
        },
    ]
}

const fn glint(period: f64, delay: f64) -> Glint {
    Glint {
        period,
        delay,
        faint: 0.25,
    }
}

// The crystals' faces, in a 40 by 62 box (y-down, standing on its bottom,
// the window's edge at its left), made by leaning a pointed column: light,
// front, shade. What is nearest the edge shows beside the sheet.
const LEFT_0_LIGHT: [(f64, f64); 5] = [
    (5.6, 60.8),
    (9.7, 60.1),
    (4.5, 27.0),
    (2.8, 14.6),
    (0.7, 29.9),
];
const LEFT_0_MAIN: [(f64, f64); 5] = [
    (9.7, 60.1),
    (13.7, 59.5),
    (8.9, 29.5),
    (2.8, 14.6),
    (4.5, 27.0),
];
const LEFT_0_DARK: [(f64, f64); 5] = [
    (13.7, 59.5),
    (15.4, 59.2),
    (10.5, 28.3),
    (2.8, 14.6),
    (8.9, 29.5),
];
const LEFT_1_LIGHT: [(f64, f64); 5] = [
    (15.1, 59.0),
    (18.4, 59.8),
    (23.9, 39.4),
    (26.1, 31.9),
    (20.2, 39.9),
];
const LEFT_1_MAIN: [(f64, f64); 5] = [
    (18.4, 59.8),
    (21.5, 60.7),
    (26.4, 42.2),
    (26.1, 31.9),
    (23.9, 39.4),
];
const LEFT_1_DARK: [(f64, f64); 5] = [
    (21.5, 60.7),
    (22.9, 61.0),
    (28.0, 42.0),
    (26.1, 31.9),
    (26.4, 42.2),
];
const LEFT_2_LIGHT: [(f64, f64); 5] = [
    (2.6, 60.8),
    (5.0, 60.1),
    (1.6, 48.2),
    (0.5, 43.7),
    (-0.6, 49.7),
];
const LEFT_2_MAIN: [(f64, f64); 5] = [
    (5.0, 60.1),
    (7.3, 59.5),
    (4.3, 48.7),
    (0.5, 43.7),
    (1.6, 48.2),
];
const LEFT_2_DARK: [(f64, f64); 5] = [
    (7.3, 59.5),
    (8.4, 59.2),
    (5.2, 48.1),
    (0.5, 43.7),
    (4.3, 48.7),
];
const RIGHT_0_LIGHT: [(f64, f64); 5] = [
    (18.4, 59.1),
    (21.4, 59.9),
    (25.8, 42.1),
    (27.7, 35.7),
    (22.5, 42.6),
];
const RIGHT_0_MAIN: [(f64, f64); 5] = [
    (21.4, 59.9),
    (24.3, 60.6),
    (28.3, 44.6),
    (27.7, 35.7),
    (25.8, 42.1),
];
const RIGHT_0_DARK: [(f64, f64); 5] = [
    (24.3, 60.6),
    (25.6, 60.9),
    (29.8, 44.4),
    (27.7, 35.7),
    (28.3, 44.6),
];
const RIGHT_1_LIGHT: [(f64, f64); 5] = [
    (26.2, 58.5),
    (28.1, 59.8),
    (33.9, 50.5),
    (36.2, 47.1),
    (31.6, 49.9),
];
const RIGHT_1_MAIN: [(f64, f64); 5] = [
    (28.1, 59.8),
    (30.0, 60.9),
    (35.2, 52.5),
    (36.2, 47.1),
    (33.9, 50.5),
];
const RIGHT_1_DARK: [(f64, f64); 5] = [
    (30.0, 60.9),
    (30.8, 61.5),
    (36.2, 52.8),
    (36.2, 47.1),
    (35.2, 52.5),
];

/// Three crystals rising from among two pebbles.
const CLUSTER: [Facet; 13] = {
    let [a0, a1, a2] = crystal(&LEFT_0_LIGHT, &LEFT_0_MAIN, &LEFT_0_DARK, glint(7.0, 0.0));
    let [b0, b1, b2] = crystal(&LEFT_1_LIGHT, &LEFT_1_MAIN, &LEFT_1_DARK, glint(8.6, 3.1));
    let [c0, c1, c2] = crystal(&LEFT_2_LIGHT, &LEFT_2_MAIN, &LEFT_2_DARK, glint(6.2, 5.0));
    let [p0, p1] = pebble(
        (0.0, 53.0, 17.0, 9.5),
        Radii::round([(9., 6.), (7., 4.), (8., 4.), (8., 5.)]),
        Token::Rim,
    );
    let [q0, q1] = pebble(
        (13.0, 55.0, 14.0, 8.0),
        Radii::round([(7., 5.), (7., 4.), (6., 4.), (7., 4.)]),
        Token::Paper2,
    );
    [a0, a1, a2, b0, b1, b2, c0, c1, c2, p0, p1, q0, q1]
};

/// A cairn of three flat stones, two crystals beside it.
const CAIRN: [Facet; 12] = {
    let [a0, a1, a2] = crystal(
        &RIGHT_0_LIGHT,
        &RIGHT_0_MAIN,
        &RIGHT_0_DARK,
        glint(7.6, 1.6),
    );
    let [b0, b1, b2] = crystal(
        &RIGHT_1_LIGHT,
        &RIGHT_1_MAIN,
        &RIGHT_1_DARK,
        glint(9.2, 4.4),
    );
    let [s0, s1] = pebble(
        (0.0, 51.0, 19.0, 10.5),
        Radii::round([(10., 6.), (8., 5.), (9., 5.), (9., 5.)]),
        Token::Rim,
    );
    let [t0, t1] = pebble(
        (2.5, 42.0, 14.0, 8.0),
        Radii::round([(7., 5.), (6., 4.), (7., 4.), (6., 4.)]),
        Token::Paper2,
    );
    let [u0, u1] = pebble(
        (5.0, 35.0, 9.0, 6.0),
        Radii::round([(5., 4.), (4., 3.), (4., 3.), (4., 3.)]),
        Token::Rim,
    );
    [a0, a1, a2, b0, b1, b2, s0, s1, t0, t1, u0, u1]
};

const TUFTS: [Tuft; 2] = [
    Tuft {
        side: Side::Left,
        inset: 4.0,
        size: (40.0, 62.0),
        mirrored: false,
        facets: &CLUSTER,
        stems: &[],
    },
    Tuft {
        side: Side::Right,
        inset: 4.0,
        size: (40.0, 62.0),
        mirrored: true,
        facets: &CAIRN,
        stems: &[],
    },
];

/// The riverbed's decor: the crystals and the cairn, the drifting flecks.
const DECOR: Decor = Decor {
    tufts: &TUFTS,
    panes: None,
    floaters: Floaters {
        count: 8,
        sizes: &[5.0, 7.0, 9.0],
        shape: FloaterShape::Fleck,
        ring: 0.0,
        color: Token::Bubble,
        drift: 7.0,
        rise: 90.0,
        periods: (8.0, 11.0),
    },
};

/// A stone does not stretch: the window cracks open across from a pebble
/// (30 % wide, 10 % high) without a bounce, then lifts, heavy, settling
/// with a small give; it goes back in at 12 %.
const EMERGENCE: Emergence = Emergence {
    from: (0.30, 0.10),
    x: Spring::new(0.34, 0.92),
    y: Spring::new(0.42, 0.74),
    lag: 0.07,
    gap: 8.0,
    closed_scale: 0.12,
    tilt: 0.0,
    unfurl: false,
};

pub static CAILLOU: Habitat = Habitat {
    creature: "caillou",
    name: "Wibble",
    themes: &CAILLOU_THEMES,
    decor: DECOR,
    emergence: EMERGENCE,
    fonts: FONTS,
    forms: FORMS,
};
