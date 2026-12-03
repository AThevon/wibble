//! The sprig's windowsill in a small greenhouse, in the morning: the
//! glass's glazing bars over the sky and the sun's beams slanting through
//! it; a fern frond rising by the window's left edge and a smaller one
//! leaning out at its foot, swaying as one each; on the right a seed
//! packet leaning on the frame, a seedling in a thumb pot and two fallen
//! leaves on the sill; dandelion seeds drifting by; a windowsill for a
//! ground, its sunlit top over its front board; its four themes (one per
//! pot), a window that unfurls like a leaf, Lora, Merriweather Sans and
//! Red Hat Mono, leaf-shaped pebbles (two opposite corners round, the
//! other two tight), and a little sprout on the selected entry.

use super::sprig_tokens::SPRIG_THEMES;
use super::{
    Beams, Decor, Depth, Emergence, Facet, FloaterShape, Floaters, FontFile, Fonts, Forms, Ground,
    Habitat, Marker, Panes, Shape, Side, Sill, Stem, Sway, Tuft, Weights,
};
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::Radii;
use crate::ui::design::spring::Spring;

/// Lora, for titles (assets/fonts, SIL OFL 1.1): a warm serif with
/// brushed curves, a seed catalogue's, very readable.
const LORA: FontFile = FontFile {
    family: "Lora",
    data: include_bytes!("../../../../assets/fonts/Lora-Variable.ttf"),
    weights: (400.0, 700.0),
    optical_size: None,
    mono: false,
};

/// Merriweather Sans, for what is read (assets/fonts, SIL OFL 1.1): a
/// humanist sans, open and sturdy at small sizes, the serif's companion.
const MERRIWEATHER_SANS: FontFile = FontFile {
    family: "Merriweather Sans",
    data: include_bytes!("../../../../assets/fonts/MerriweatherSans-Variable.ttf"),
    weights: (300.0, 800.0),
    optical_size: None,
    mono: false,
};

/// Red Hat Mono, for figures and labels (assets/fonts, SIL OFL 1.1): a
/// soft mono, a plant label's lettering.
const RED_HAT_MONO: FontFile = FontFile {
    family: "Red Hat Mono",
    data: include_bytes!("../../../../assets/fonts/RedHatMono-Variable.ttf"),
    weights: (300.0, 700.0),
    optical_size: None,
    mono: true,
};

const FONTS: Fonts = Fonts {
    title: LORA,
    text: MERRIWEATHER_SANS,
    mono: RED_HAT_MONO,
    weights: Weights {
        display: 500.0,
        title: 540.0,
        body: 320.0,
        body_strong: 620.0,
        small: 330.0,
        label: 520.0,
        figure: 560.0,
        code: 420.0,
    },
};

const fn r(tl: (f64, f64), tr: (f64, f64), br: (f64, f64), bl: (f64, f64)) -> Radii {
    Radii::round([tl, tr, br, bl])
}

/// Leaves: two opposite corners round (the leaf's sides), the other two
/// tight (its stalk and its tip), turning from one diagonal to the other
/// by variant, a little uneven; a light step under them; a window shaped
/// the same way, its top left and bottom right fuller.
const FORMS: Forms = Forms {
    pebbles: [
        [
            r((12., 12.), (5., 5.), (11., 12.), (4., 4.)),
            r((5., 5.), (12., 12.), (4., 4.), (11., 12.)),
            r((11., 11.), (4., 5.), (12., 11.), (5., 4.)),
        ],
        [
            r((17., 17.), (6., 6.), (16., 17.), (5., 5.)),
            r((6., 6.), (17., 17.), (5., 5.), (16., 17.)),
            r((16., 16.), (5., 6.), (17., 16.), (6., 5.)),
        ],
        [
            r((30., 30.), (10., 10.), (28., 30.), (9., 9.)),
            r((10., 10.), (30., 30.), (9., 9.), (28., 30.)),
            r((28., 28.), (9., 10.), (30., 28.), (10., 9.)),
        ],
    ],
    window: Radii::round([(40., 40.), (18., 18.), (30., 30.), (18., 18.)]),
    depth: Depth {
        raised: 3.0,
        grounded: 3.0,
        sheet: 4.0,
        floating: 5.0,
        case: 7.0,
    },
    ground: Ground {
        hill: 5.0,
        height: 20.0,
        bank: ((0.0, 0.0), (0.0, 0.0)),
        sky: [((0.0, 0.0), (0.0, 0.0)), ((0.0, 0.0), (0.0, 0.0))],
        cut: 0.0,
        strata: None,
        foliage: None,
        shore: None,
        sill: Some(Sill {
            top: 5.0,
            shade: (4.0, 2.0),
            joints: &[0.31, 0.74],
        }),
    },
    marker: Marker::Sprout,
};

// The fern (a 60 by 124 box, y-down, standing on its bottom, the
// window's edge at its left): its stalk rising by the edge and leaning out
// at its tip, each pinna a narrow leaflet off it, leaning up toward the
// tip (a start and two cubic curves back to it), the longest lowest; the
// fiddlehead beside it, a young frond still coiled (its outline, from the
// foot up the stalk and round the coil, then back).
const FERN_LIT: [&[(f64, f64)]; 11] = [
    &[
        (9.3, 117.5),
        (8.7, 111.4),
        (1.5, 106.8),
        (-4.0, 106.9),
        (-2.9, 112.3),
        (3.2, 118.3),
        (9.3, 117.5),
    ],
    &[
        (9.7, 107.9),
        (9.0, 102.2),
        (2.2, 98.0),
        (-2.9, 98.2),
        (-1.8, 103.3),
        (4.0, 108.8),
        (9.7, 107.9),
    ],
    &[
        (9.9, 98.2),
        (9.2, 92.9),
        (2.8, 89.1),
        (-2.0, 89.4),
        (-0.9, 94.1),
        (4.6, 99.1),
        (9.9, 98.2),
    ],
    &[
        (9.9, 88.4),
        (9.2, 83.5),
        (3.2, 80.1),
        (-1.2, 80.4),
        (-0.1, 84.8),
        (5.0, 89.3),
        (9.9, 88.4),
    ],
    &[
        (9.7, 78.5),
        (9.0, 74.0),
        (3.5, 71.0),
        (-0.6, 71.4),
        (0.5, 75.3),
        (5.3, 79.4),
        (9.7, 78.5),
    ],
    &[
        (9.4, 68.5),
        (8.7, 64.5),
        (3.6, 61.9),
        (-0.1, 62.3),
        (1.0, 65.8),
        (5.4, 69.4),
        (9.4, 68.5),
    ],
    &[
        (8.9, 58.5),
        (8.1, 54.9),
        (3.6, 52.7),
        (0.3, 53.1),
        (1.3, 56.2),
        (5.3, 59.4),
        (8.9, 58.5),
    ],
    &[
        (8.1, 48.4),
        (7.4, 45.3),
        (3.4, 43.5),
        (0.6, 43.9),
        (1.5, 46.6),
        (5.0, 49.3),
        (8.1, 48.4),
    ],
    &[
        (7.1, 38.4),
        (6.5, 35.8),
        (3.0, 34.3),
        (0.7, 34.7),
        (1.5, 37.0),
        (4.6, 39.2),
        (7.1, 38.4),
    ],
    &[
        (5.9, 28.4),
        (5.3, 26.3),
        (2.6, 25.2),
        (0.7, 25.5),
        (1.4, 27.3),
        (3.9, 29.0),
        (5.9, 28.4),
    ],
    &[
        (4.4, 18.4),
        (4.0, 16.9),
        (2.0, 16.2),
        (0.7, 16.5),
        (1.2, 17.7),
        (3.0, 18.9),
        (4.4, 18.4),
    ],
];
const FERN_SHADE: [&[(f64, f64)]; 11] = [
    &[
        (9.5, 112.7),
        (15.3, 114.0),
        (21.7, 108.7),
        (23.2, 103.6),
        (17.9, 103.0),
        (10.6, 106.9),
        (9.5, 112.7),
    ],
    &[
        (9.8, 103.1),
        (15.2, 104.2),
        (21.1, 99.1),
        (22.4, 94.3),
        (17.4, 93.9),
        (10.7, 97.6),
        (9.8, 103.1),
    ],
    &[
        (9.9, 93.3),
        (15.0, 94.3),
        (20.3, 89.5),
        (21.5, 85.0),
        (16.9, 84.7),
        (10.6, 88.2),
        (9.9, 93.3),
    ],
    &[
        (9.8, 83.5),
        (14.5, 84.2),
        (19.4, 79.8),
        (20.4, 75.6),
        (16.1, 75.4),
        (10.4, 78.8),
        (9.8, 83.5),
    ],
    &[
        (9.6, 73.5),
        (13.9, 74.1),
        (18.2, 70.0),
        (19.0, 66.2),
        (15.2, 66.1),
        (10.1, 69.2),
        (9.6, 73.5),
    ],
    &[
        (9.2, 63.5),
        (13.0, 64.0),
        (16.8, 60.2),
        (17.5, 56.8),
        (14.0, 56.7),
        (9.5, 59.7),
        (9.2, 63.5),
    ],
    &[
        (8.5, 53.5),
        (11.9, 53.8),
        (15.2, 50.4),
        (15.7, 47.4),
        (12.7, 47.4),
        (8.7, 50.1),
        (8.5, 53.5),
    ],
    &[
        (7.6, 43.4),
        (10.6, 43.7),
        (13.3, 40.6),
        (13.7, 38.0),
        (11.1, 38.1),
        (7.8, 40.5),
        (7.6, 43.4),
    ],
    &[
        (6.6, 33.4),
        (9.0, 33.5),
        (11.2, 31.0),
        (11.5, 28.8),
        (9.3, 28.9),
        (6.6, 31.0),
        (6.6, 33.4),
    ],
    &[
        (5.2, 23.4),
        (7.1, 23.4),
        (8.7, 21.4),
        (8.9, 19.8),
        (7.2, 19.9),
        (5.2, 21.5),
        (5.2, 23.4),
    ],
    &[
        (3.6, 13.4),
        (4.7, 13.4),
        (5.6, 12.2),
        (5.7, 11.3),
        (4.7, 11.4),
        (3.6, 12.3),
        (3.6, 13.4),
    ],
];
// rachis [(9, 124), (11, 88), (10, 48), (3, 10)]
const FIDDLEHEAD: [(f64, f64); 169] = [
    (19.7, 124.9),
    (20.2, 124.6),
    (20.6, 124.2),
    (21.0, 123.9),
    (21.7, 123.5),
    (22.3, 123.2),
    (23.0, 122.8),
    (23.8, 122.5),
    (24.5, 122.1),
    (25.3, 121.7),
    (26.2, 121.4),
    (27.1, 121.0),
    (27.9, 120.6),
    (29.0, 120.1),
    (30.2, 119.6),
    (31.3, 119.1),
    (31.0, 118.0),
    (30.8, 117.0),
    (30.6, 115.9),
    (30.0, 115.3),
    (29.3, 114.8),
    (28.7, 114.2),
    (27.9, 114.0),
    (27.1, 113.8),
    (26.3, 113.6),
    (25.5, 113.8),
    (24.7, 114.0),
    (24.0, 114.2),
    (23.4, 114.8),
    (22.9, 115.3),
    (22.3, 115.8),
    (22.1, 116.5),
    (21.9, 117.2),
    (21.7, 118.0),
    (21.8, 118.6),
    (22.0, 119.3),
    (22.1, 120.0),
    (22.6, 120.5),
    (23.0, 121.1),
    (23.4, 121.6),
    (24.1, 121.8),
    (24.7, 122.0),
    (25.3, 122.2),
    (25.9, 122.1),
    (26.5, 122.0),
    (27.1, 122.0),
    (27.6, 121.6),
    (28.0, 121.2),
    (28.5, 120.9),
    (28.7, 120.4),
    (28.9, 119.8),
    (29.1, 119.3),
    (29.1, 118.8),
    (29.0, 118.3),
    (29.0, 117.8),
    (28.7, 117.4),
    (28.4, 117.0),
    (28.1, 116.5),
    (27.7, 116.3),
    (27.3, 116.1),
    (26.9, 115.9),
    (26.4, 116.0),
    (26.0, 116.0),
    (25.6, 116.0),
    (25.2, 116.2),
    (24.9, 116.5),
    (24.5, 116.7),
    (24.4, 117.0),
    (24.2, 117.4),
    (24.0, 117.7),
    (24.0, 118.0),
    (24.0, 118.4),
    (24.1, 118.7),
    (24.2, 119.0),
    (24.4, 119.3),
    (24.6, 119.6),
    (24.8, 119.7),
    (25.1, 119.8),
    (25.3, 119.9),
    (25.6, 119.9),
    (25.8, 119.9),
    (26.0, 119.9),
    (26.0, 119.6),
    (26.0, 119.3),
    (26.0, 119.0),
    (25.8, 119.0),
    (25.7, 119.0),
    (25.6, 119.0),
    (25.5, 119.0),
    (25.4, 118.9),
    (25.3, 118.8),
    (25.2, 118.7),
    (25.1, 118.6),
    (25.1, 118.5),
    (25.1, 118.3),
    (25.1, 118.1),
    (25.1, 118.0),
    (25.2, 117.8),
    (25.3, 117.7),
    (25.4, 117.5),
    (25.6, 117.4),
    (25.7, 117.3),
    (25.9, 117.2),
    (26.1, 117.2),
    (26.4, 117.2),
    (26.6, 117.2),
    (26.8, 117.3),
    (27.0, 117.4),
    (27.2, 117.6),
    (27.4, 117.8),
    (27.5, 118.0),
    (27.7, 118.2),
    (27.7, 118.5),
    (27.7, 118.8),
    (27.7, 119.1),
    (27.6, 119.4),
    (27.4, 119.6),
    (27.3, 119.9),
    (27.0, 120.1),
    (26.8, 120.3),
    (26.5, 120.5),
    (26.2, 120.5),
    (25.8, 120.6),
    (25.5, 120.6),
    (25.1, 120.5),
    (24.8, 120.3),
    (24.4, 120.2),
    (24.2, 119.9),
    (23.9, 119.6),
    (23.7, 119.3),
    (23.6, 118.9),
    (23.5, 118.5),
    (23.5, 118.1),
    (23.6, 117.6),
    (23.7, 117.2),
    (23.9, 116.8),
    (24.2, 116.5),
    (24.6, 116.2),
    (24.9, 115.9),
    (25.4, 115.8),
    (25.8, 115.7),
    (26.3, 115.6),
    (26.8, 115.7),
    (27.2, 115.8),
    (27.7, 115.9),
    (28.1, 116.3),
    (28.5, 116.7),
    (28.9, 117.0),
    (29.1, 117.3),
    (29.3, 117.6),
    (29.5, 117.9),
    (28.7, 118.1),
    (27.9, 118.4),
    (27.1, 118.6),
    (26.2, 119.0),
    (25.3, 119.3),
    (24.4, 119.7),
    (23.6, 120.0),
    (22.8, 120.4),
    (22.0, 120.8),
    (21.2, 121.2),
    (20.5, 121.5),
    (19.8, 121.9),
    (19.3, 122.3),
    (18.8, 122.7),
    (18.3, 123.1),
    (18.8, 123.7),
    (19.2, 124.3),
    (19.7, 124.9),
];

/// The fern's wind about its foot: slow and small, a plant on a sill in a
/// still greenhouse.
const FERN_SWAY: Sway = Sway {
    pivot: (9.0, 124.0),
    period: 6.8,
    delay: 0.0,
    swing: (-2.0, 2.5),
};

/// The fiddlehead nodding about its foot, out of step with the fern.
const FIDDLE_SWAY: Sway = Sway {
    pivot: (19.0, 124.0),
    period: 5.2,
    delay: 1.7,
    swing: (-3.0, 3.0),
};

const fn leaf(shape: Shape, color: Token, sway: Option<Sway>) -> Facet {
    Facet {
        shape,
        color,
        glint: None,
        sway,
    }
}

/// The fern's pinnae, swaying with it.
const fn pinnae<const N: usize>(blades: [&'static [(f64, f64)]; N], color: Token) -> [Facet; N] {
    let mut facets = [leaf(Shape::Curve(&[]), color, None); N];
    let mut i = 0;
    while i < N {
        facets[i] = leaf(Shape::Curve(blades[i]), color, Some(FERN_SWAY));
        i += 1;
    }
    facets
}

/// The fiddlehead behind, then the fern's pinnae: in shade (`moss2`) on
/// the side toward the window, lit (`moss`) on the other.
const FERN: [Facet; 23] = {
    let shade = pinnae(FERN_SHADE, Token::Moss2);
    let lit = pinnae(FERN_LIT, Token::Moss);
    let mut facets = [leaf(Shape::Curve(&FIDDLEHEAD), Token::Moss, Some(FIDDLE_SWAY)); 23];
    let mut i = 0;
    while i < 11 {
        facets[1 + i] = shade[i];
        facets[12 + i] = lit[i];
        i += 1;
    }
    facets
};

/// The fern's stalk, swaying with its pinnae.
const RACHIS: [Stem; 1] = [Stem {
    curve: [(9.0, 124.0), (11.0, 88.0), (10.0, 48.0), (3.0, 10.0)],
    width: 2.0,
    color: Token::Moss2,
    period: FERN_SWAY.period,
    delay: FERN_SWAY.delay,
    swing: FERN_SWAY.swing,
}];

/// The seedling's sway about its foot in the thumb pot.
const SEEDLING_SWAY: Sway = Sway {
    pivot: (10.0, 31.0),
    period: 4.6,
    delay: 0.6,
    swing: (-4.0, 4.0),
};

/// On the right (a 60 by 44 box, drawn mirrored, its x from the window's
/// right edge): a thumb pot in `accent` (its rim `accentcast`) with a
/// seedling in it, two round seed leaves on its stem; a seed packet
/// standing by it (`loop`, its crimped top in `bubble`, a flower printed
/// on it in `accent` on a `moss2` stem); two fallen leaves lying on the
/// sill.
const SILL_THINGS: [Facet; 12] = [
    // The seedling: its stem, its two seed leaves.
    leaf(
        Shape::Curve(&[
            (9.3, 31.0),
            (9.4, 25.0),
            (9.0, 19.0),
            (9.4, 14.5),
            (10.2, 14.5),
            (10.0, 14.5),
            (10.6, 14.5),
            (10.3, 19.0),
            (10.6, 25.0),
            (10.7, 31.0),
            (10.2, 31.0),
            (9.8, 31.0),
            (9.3, 31.0),
        ]),
        Token::Moss2,
        Some(SEEDLING_SWAY),
    ),
    leaf(
        Shape::Curve(&[
            (10.0, 15.5),
            (7.5, 10.5),
            (1.0, 9.0),
            (0.2, 13.0),
            (-0.4, 17.0),
            (6.0, 18.0),
            (10.0, 15.5),
        ]),
        Token::Moss2,
        Some(SEEDLING_SWAY),
    ),
    leaf(
        Shape::Curve(&[
            (10.0, 14.5),
            (11.5, 8.5),
            (18.5, 6.0),
            (20.0, 10.0),
            (21.0, 14.5),
            (14.5, 16.5),
            (10.0, 14.5),
        ]),
        Token::Moss,
        Some(SEEDLING_SWAY),
    ),
    // The pot: its body narrowing to its foot, then its rim.
    leaf(
        Shape::Polygon(&[(3.0, 31.5), (17.0, 31.5), (15.2, 44.0), (4.8, 44.0)]),
        Token::Accent,
        None,
    ),
    leaf(
        Shape::Pebble((1.8, 28.0, 16.4, 4.6), Radii::uniform(1.4)),
        Token::AccentCast,
        None,
    ),
    // The packet, its crimped top, its flower.
    leaf(
        Shape::Polygon(&[(21.0, 32.0), (34.0, 32.0), (34.0, 44.0), (21.0, 44.0)]),
        Token::Loop,
        None,
    ),
    leaf(
        Shape::Polygon(&[
            (21.0, 32.0),
            (21.0, 29.5),
            (22.62, 28.5),
            (24.25, 29.5),
            (25.88, 28.5),
            (27.50, 29.5),
            (29.12, 28.5),
            (30.75, 29.5),
            (32.38, 28.5),
            (34.0, 29.5),
            (34.0, 32.0),
        ]),
        Token::Bubble,
        None,
    ),
    leaf(
        Shape::Polygon(&[(27.0, 37.5), (28.0, 37.5), (28.0, 42.5), (27.0, 42.5)]),
        Token::Moss2,
        None,
    ),
    leaf(
        Shape::Pebble((24.75, 33.25, 5.5, 5.5), Radii::uniform(2.75)),
        Token::Accent,
        None,
    ),
    leaf(
        Shape::Pebble((26.6, 35.1, 1.8, 1.8), Radii::uniform(0.9)),
        Token::Bubble,
        None,
    ),
    // Two fallen leaves on the sill, seen from low: flat, their tips out.
    leaf(
        Shape::Curve(&[
            (37.0, 43.5),
            (39.5, 38.5),
            (47.0, 38.0),
            (52.5, 41.0),
            (47.0, 44.5),
            (40.5, 44.5),
            (37.0, 43.5),
        ]),
        Token::Moss,
        None,
    ),
    leaf(
        Shape::Curve(&[
            (46.0, 44.0),
            (49.5, 41.0),
            (55.0, 40.5),
            (59.5, 42.3),
            (56.0, 44.8),
            (50.5, 44.8),
            (46.0, 44.0),
        ]),
        Token::Moss2,
        None,
    ),
];

const TUFTS: [Tuft; 2] = [
    Tuft {
        side: Side::Left,
        inset: 0.0,
        size: (60.0, 124.0),
        mirrored: false,
        facets: &FERN,
        stems: &RACHIS,
    },
    Tuft {
        side: Side::Right,
        inset: 2.0,
        size: (60.0, 44.0),
        mirrored: true,
        facets: &SILL_THINGS,
        stems: &[],
    },
];

/// The greenhouse's decor: the fronds, the things on the sill, dandelion
/// seeds drifting by, the glass and the beams of sun through it.
const DECOR: Decor = Decor {
    tufts: &TUFTS,
    floaters: Floaters {
        count: 6,
        sizes: &[11.0, 9.0, 12.5],
        shape: FloaterShape::Seed,
        ring: 1.0,
        color: Token::Rim,
        drift: 22.0,
        rise: 70.0,
        periods: (12.0, 15.0),
    },
    panes: Some(Panes {
        muntins: &[0.36, 0.7],
        bar: 3.0,
        beams: Beams {
            bands: &[(0.1, 26.0), (0.3, 12.0), (0.56, 34.0), (0.84, 16.0)],
            slant: 26.0,
            opacity: 0.4,
            drift: 18.0,
            period: 26.0,
        },
    }),
};

/// A leaf unfurling: the window starts as a narrow sliver half its
/// height (10 % wide, 40 % high), leaning 5 degrees to the left; its
/// height rises softly (0.4 / 0.78) while its width waits 80 ms, then
/// unrolls with a gentle overshoot (0.48 / 0.62), the window
/// straightening as its width comes out; 8 pt over the head, ordered out
/// at 10 % going back in.
const EMERGENCE: Emergence = Emergence {
    from: (0.1, 0.4),
    x: Spring::new(0.48, 0.62),
    y: Spring::new(0.4, 0.78),
    lag: -0.08,
    gap: 8.0,
    closed_scale: 0.1,
    tilt: -5.0,
    unfurl: true,
};

pub static SPRIG: Habitat = Habitat {
    creature: "sprig",
    name: "Wibble",
    themes: &SPRIG_THEMES,
    decor: DECOR,
    emergence: EMERGENCE,
    fonts: FONTS,
    forms: FORMS,
};
