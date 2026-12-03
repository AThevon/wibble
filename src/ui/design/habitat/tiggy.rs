//! The tiggy's clearing, at the jungle's edge: a big two-tone leaf and a
//! smaller one arching out over the window's left edge among blades of
//! grass, a tall tuft of grass with a little flower on the right, all
//! swaying; pollen by day (fireflies by night, never a glow) drifting up
//! and twinkling; turf in round clumps over warm earth, the sky's layers
//! bushes of leaves; its four themes (one per coat), a window that
//! crouches then pounces out (its height leaps first, its width follows,
//! both with a bounce), Fredoka, Nunito and Sono, plump paw-pad pebbles
//! on a thicker crisp step, and a paw print on the selected entry.

use super::tiggy_tokens::TIGGY_THEMES;
use super::{
    Decor, Depth, Emergence, Facet, FloaterShape, Floaters, Foliage, FontFile, Fonts, Forms,
    Ground, Habitat, Marker, Shape, Side, Stem, Sway, Tuft, Weights,
};
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::Radii;
use crate::ui::design::spring::Spring;

/// Fredoka, for titles (assets/fonts, SIL OFL 1.1): round, chunky and
/// sure of itself, as a tiger cub is.
const FREDOKA: FontFile = FontFile {
    family: "Fredoka",
    data: include_bytes!("../../../../assets/fonts/Fredoka-Variable.ttf"),
    weights: (300.0, 700.0),
    optical_size: None,
    mono: false,
};

/// Nunito, for what is read (assets/fonts, SIL OFL 1.1): a sans with
/// rounded ends, plain and open at small sizes.
const NUNITO: FontFile = FontFile {
    family: "Nunito",
    data: include_bytes!("../../../../assets/fonts/Nunito-Variable.ttf"),
    weights: (200.0, 1000.0),
    optical_size: None,
    mono: false,
};

/// Sono, for figures and labels (assets/fonts, SIL OFL 1.1): a playful
/// mono with soft corners.
const SONO: FontFile = FontFile {
    family: "Sono",
    data: include_bytes!("../../../../assets/fonts/Sono-Variable.ttf"),
    weights: (200.0, 800.0),
    optical_size: None,
    mono: true,
};

const FONTS: Fonts = Fonts {
    title: FREDOKA,
    text: NUNITO,
    mono: SONO,
    weights: Weights {
        display: 500.0,
        title: 540.0,
        body: 460.0,
        body_strong: 720.0,
        small: 480.0,
        label: 520.0,
        figure: 560.0,
        code: 420.0,
    },
};

const fn r(tl: (f64, f64), tr: (f64, f64), br: (f64, f64), bl: (f64, f64)) -> Radii {
    Radii::round([tl, tr, br, bl])
}

/// How deep a paw pad's top edge dips, of its height (`Radii::bean`).
const DENT: f64 = 0.05;

const fn b(tl: (f64, f64), tr: (f64, f64), br: (f64, f64), bl: (f64, f64)) -> Radii {
    Radii::bean([tl, tr, br, bl], DENT)
}

/// Plump paw pads: round corners, two opposite ones fuller, the top edge
/// dipping in a little left of its middle (a bean, a pad), never cut; a
/// thicker crisp step under them.
const FORMS: Forms = Forms {
    pebbles: [
        [
            b((9., 10.), (14., 13.), (9., 10.), (14., 13.)),
            b((14., 13.), (9., 11.), (14., 13.), (9., 10.)),
            b((10., 12.), (15., 13.), (10., 11.), (14., 12.)),
        ],
        [
            b((13., 14.), (21., 18.), (13., 14.), (21., 18.)),
            b((21., 18.), (13., 15.), (21., 18.), (14., 14.)),
            b((15., 17.), (22., 18.), (14., 15.), (21., 17.)),
        ],
        [
            b((20., 22.), (32., 30.), (20., 22.), (32., 30.)),
            b((32., 30.), (20., 24.), (32., 30.), (21., 22.)),
            b((24., 28.), (34., 30.), (22., 24.), (33., 28.)),
        ],
    ],
    window: r((32., 32.), (36., 34.), (30., 30.), (36., 34.)),
    depth: Depth {
        raised: 4.5,
        grounded: 4.5,
        sheet: 6.0,
        floating: 6.0,
        case: 10.0,
    },
    ground: Ground {
        hill: 9.0,
        height: 18.0,
        bank: ((0.4, 9.0), (0.6, 9.0)),
        sky: [((0.6, 18.0), (0.4, 14.0)), ((0.35, 14.0), (0.65, 16.0))],
        cut: 0.0,
        strata: None,
        foliage: Some(Foliage {
            ground: &TURF,
            turf: 6.0,
            earth: &EARTH,
            sky: [&BUSHES_HIGH, &BUSHES_LOW],
        }),
        sill: None,
        shore: None,
    },
    marker: Marker::Paw,
};

/// The turf's clumps: small, uneven, never a wave.
const TURF: [(f64, f64); 17] = [
    (0.04, 6.0),
    (0.09, 8.5),
    (0.15, 5.0),
    (0.2, 7.5),
    (0.27, 9.0),
    (0.33, 6.0),
    (0.39, 7.0),
    (0.46, 8.5),
    (0.52, 5.5),
    (0.58, 7.5),
    (0.65, 9.0),
    (0.7, 6.0),
    (0.77, 8.0),
    (0.83, 5.5),
    (0.89, 8.5),
    (0.95, 6.5),
    (1.0, 7.5),
];

/// The earth under the turf: a few low, wide swells, so the turf is thick
/// here and thin there.
const EARTH: [(f64, f64); 5] = [
    (0.18, 3.0),
    (0.41, 1.5),
    (0.6, 3.5),
    (0.83, 2.0),
    (1.0, 3.0),
];

/// The sky's two lower layers: bushes of leaves, the nearer one in
/// fewer, bigger clumps.
const BUSHES_HIGH: [(f64, f64); 9] = [
    (0.08, 10.0),
    (0.19, 15.0),
    (0.28, 11.0),
    (0.41, 17.0),
    (0.52, 12.0),
    (0.63, 16.0),
    (0.74, 10.0),
    (0.87, 15.0),
    (1.0, 11.0),
];
const BUSHES_LOW: [(f64, f64); 7] = [
    (0.11, 14.0),
    (0.25, 19.0),
    (0.38, 13.0),
    (0.55, 20.0),
    (0.69, 14.0),
    (0.84, 18.0),
    (1.0, 13.0),
];

/// A facet that sways with its tuft's wind about `pivot`.
const fn leaf(shape: Shape, color: Token, sway: Sway) -> Facet {
    Facet {
        shape,
        color,
        glint: None,
        sway: Some(sway),
    }
}

const fn sway(pivot: (f64, f64), period: f64, delay: f64, swing: (f64, f64)) -> Sway {
    Sway {
        pivot,
        period,
        delay,
        swing,
    }
}

// The leaves, in a 50 by 110 box (y-down, standing on its bottom, the
// window's edge at its left), each two halves either side of its midrib
// (the lit one in `moss`, the one in shade in `moss2`) on a stalk in
// `moss2`. What shows is the strip between the window's edge and the
// sheet, and the sheet's rounded corner.

/// The tall leaf, a banana leaf's: its stalk from (13, 110), its blade
/// from (12, 80) up along the window's edge to its tip at (7, 4).
const TALL_STALK: [(f64, f64); 10] = [
    (11.6, 110.0),
    (11.6, 98.0),
    (11.0, 88.0),
    (10.8, 80.0),
    (11.6, 80.0),
    (12.4, 80.0),
    (13.2, 80.0),
    (13.4, 88.0),
    (14.2, 98.0),
    (14.4, 110.0),
];
const TALL_LIT: [(f64, f64); 7] = [
    (12.0, 80.0),
    (-1.0, 72.0),
    (-4.0, 30.0),
    (7.0, 4.0),
    (9.0, 30.0),
    (11.0, 56.0),
    (12.0, 80.0),
];
const TALL_SHADE: [(f64, f64); 7] = [
    (12.0, 80.0),
    (11.0, 56.0),
    (9.0, 30.0),
    (7.0, 4.0),
    (20.0, 24.0),
    (25.0, 62.0),
    (12.0, 80.0),
];
/// Its midrib, a hairline of shade up the lit half.
const TALL_RIB: [(f64, f64); 10] = [
    (11.2, 79.0),
    (10.4, 56.0),
    (8.4, 30.0),
    (6.8, 5.0),
    (6.8, 5.0),
    (7.6, 5.4),
    (7.6, 5.4),
    (9.6, 30.0),
    (11.6, 56.0),
    (12.4, 79.0),
];

/// A broad leaf drooping out over the sheet's corner, its stalk from
/// (`x` + 26, 110), its tip at (`x`, 84).
const fn drooping_stalk(x: f64) -> [(f64, f64); 10] {
    [
        (x + 25.0, 110.0),
        (x + 25.0, 104.0),
        (x + 23.5, 100.0),
        (x + 21.5, 96.0),
        (x + 22.0, 95.6),
        (x + 22.5, 95.6),
        (x + 23.0, 96.0),
        (x + 25.0, 100.0),
        (x + 26.5, 104.0),
        (x + 27.0, 110.0),
    ]
}
const fn drooping_lit(x: f64) -> [(f64, f64); 7] {
    [
        (x + 22.0, 96.0),
        (x + 17.0, 82.0),
        (x + 6.0, 74.0),
        (x, 84.0),
        (x + 7.0, 86.0),
        (x + 15.0, 90.0),
        (x + 22.0, 96.0),
    ]
}
const fn drooping_shade(x: f64) -> [(f64, f64); 7] {
    [
        (x + 22.0, 96.0),
        (x + 15.0, 90.0),
        (x + 7.0, 86.0),
        (x, 84.0),
        (x + 4.0, 95.0),
        (x + 14.0, 103.0),
        (x + 22.0, 96.0),
    ]
}
const LOW_STALK: [(f64, f64); 10] = drooping_stalk(-6.0);
const LOW_LIT: [(f64, f64); 7] = drooping_lit(-6.0);
const LOW_SHADE: [(f64, f64); 7] = drooping_shade(-6.0);
const SIDE_STALK: [(f64, f64); 10] = drooping_stalk(2.0);
const SIDE_LIT: [(f64, f64); 7] = drooping_lit(2.0);
const SIDE_SHADE: [(f64, f64); 7] = drooping_shade(2.0);

/// Each leaf's wind about its foot, a little out of step.
const TALL_SWAY: Sway = sway((13.0, 110.0), 6.4, 0.0, (-2.0, 2.5));
const LOW_SWAY: Sway = sway((20.0, 110.0), 5.2, 1.6, (-4.0, 3.0));
const SIDE_SWAY: Sway = sway((28.0, 110.0), 5.8, 2.6, (-4.0, 3.0));

/// The tall leaf behind, the drooping one in front of it.
const LEAVES: [Facet; 7] = [
    leaf(Shape::Curve(&TALL_STALK), Token::Moss2, TALL_SWAY),
    leaf(Shape::Curve(&TALL_SHADE), Token::Moss2, TALL_SWAY),
    leaf(Shape::Curve(&TALL_LIT), Token::Moss, TALL_SWAY),
    leaf(Shape::Curve(&TALL_RIB), Token::Moss2, TALL_SWAY),
    leaf(Shape::Curve(&LOW_STALK), Token::Moss2, LOW_SWAY),
    leaf(Shape::Curve(&LOW_SHADE), Token::Moss2, LOW_SWAY),
    leaf(Shape::Curve(&LOW_LIT), Token::Moss, LOW_SWAY),
];

/// A blade of grass, its sway cycle and where it starts in it.
const fn blade(curve: [(f64, f64); 4], width: f64, color: Token, period: f64, delay: f64) -> Stem {
    Stem {
        curve,
        width,
        color,
        period,
        delay,
        swing: (-5.0, 6.0),
    }
}

/// The grass at the leaves' feet.
const GRASS_LEFT: [Stem; 4] = [
    blade(
        [(6.0, 110.0), (5.0, 100.0), (3.0, 94.0), (-1.0, 88.0)],
        3.0,
        Token::Moss,
        3.8,
        0.6,
    ),
    blade(
        [(18.0, 110.0), (17.0, 100.0), (15.0, 92.0), (12.0, 84.0)],
        3.0,
        Token::Moss2,
        4.6,
        1.9,
    ),
    blade(
        [(34.0, 110.0), (34.0, 102.0), (36.0, 96.0), (40.0, 92.0)],
        3.0,
        Token::Moss,
        4.2,
        2.8,
    ),
    blade(
        [(9.0, 110.0), (9.0, 104.0), (8.0, 100.0), (6.0, 96.0)],
        2.6,
        Token::Moss2,
        3.4,
        1.2,
    ),
];

/// The tall tuft of grass on the right (drawn mirrored, its x from the
/// window's right edge), a flower on its second blade.
const GRASS_RIGHT: [Stem; 5] = [
    blade(
        [(14.0, 110.0), (13.0, 90.0), (8.0, 74.0), (3.0, 62.0)],
        3.2,
        Token::Moss,
        4.4,
        0.0,
    ),
    blade(
        [(18.0, 110.0), (17.0, 84.0), (14.0, 64.0), (10.0, 46.0)],
        3.2,
        Token::Moss2,
        5.6,
        1.1,
    ),
    blade(
        [(22.0, 110.0), (22.0, 92.0), (20.0, 80.0), (17.0, 70.0)],
        3.0,
        Token::Moss,
        3.9,
        2.2,
    ),
    blade(
        [(10.0, 110.0), (8.0, 100.0), (4.0, 94.0), (-1.0, 90.0)],
        2.8,
        Token::Moss2,
        3.6,
        1.7,
    ),
    blade(
        [(30.0, 110.0), (31.0, 98.0), (33.0, 92.0), (37.0, 86.0)],
        3.0,
        Token::Moss,
        4.8,
        3.0,
    ),
];

/// The flower at the tip of the tuft's second blade: five round petals in
/// `accent` about a heart of `bubble`, swaying with the blade (its foot,
/// its period, its start, its swing).
const FLOWER_SWAY: Sway = sway((18.0, 110.0), 5.6, 1.1, (-5.0, 6.0));
const fn petal(x: f64, y: f64) -> Facet {
    leaf(
        Shape::Pebble((x - 3.4, y - 3.4, 6.8, 6.8), Radii::uniform(3.4)),
        Token::Accent,
        FLOWER_SWAY,
    )
}

/// A leaf drooping out under the tuft, the flower over it.
const SIDE: [Facet; 9] = [
    leaf(Shape::Curve(&SIDE_STALK), Token::Moss2, SIDE_SWAY),
    leaf(Shape::Curve(&SIDE_SHADE), Token::Moss2, SIDE_SWAY),
    leaf(Shape::Curve(&SIDE_LIT), Token::Moss, SIDE_SWAY),
    petal(10.0, 36.8),
    petal(14.9, 40.4),
    petal(13.1, 46.2),
    petal(6.9, 46.2),
    petal(5.1, 40.4),
    leaf(
        Shape::Pebble((7.2, 39.2, 5.6, 5.6), Radii::uniform(2.8)),
        Token::Bubble,
        FLOWER_SWAY,
    ),
];

const TUFTS: [Tuft; 2] = [
    Tuft {
        side: Side::Left,
        inset: 2.0,
        size: (50.0, 110.0),
        mirrored: false,
        facets: &LEAVES,
        stems: &GRASS_LEFT,
    },
    Tuft {
        side: Side::Right,
        inset: 2.0,
        size: (50.0, 110.0),
        mirrored: true,
        facets: &SIDE,
        stems: &GRASS_RIGHT,
    },
];

/// The clearing's decor: the leaves and the grass, the drifting pollen.
const DECOR: Decor = Decor {
    tufts: &TUFTS,
    panes: None,
    floaters: Floaters {
        count: 10,
        sizes: &[3.5, 5.0, 4.0, 6.0],
        shape: FloaterShape::Mote,
        ring: 0.0,
        color: Token::Bubble,
        drift: 10.0,
        rise: 100.0,
        periods: (7.0, 9.5),
    },
};

/// A cub's pounce: the window starts crouched, small and flat (16 % wide,
/// 6 % high), its height leaps first with a bounce (0.34 / 0.46), its
/// width follows 50 ms later (0.40 / 0.55), 8 pt over the head; it goes
/// back in at 10 %.
const EMERGENCE: Emergence = Emergence {
    from: (0.16, 0.06),
    x: Spring::new(0.40, 0.55),
    y: Spring::new(0.34, 0.46),
    lag: -0.05,
    gap: 8.0,
    closed_scale: 0.10,
    tilt: 0.0,
    unfurl: false,
};

pub static TIGGY: Habitat = Habitat {
    creature: "tiggy",
    name: "Wibble",
    themes: &TIGGY_THEMES,
    decor: DECOR,
    emergence: EMERGENCE,
    fonts: FONTS,
    forms: FORMS,
};
