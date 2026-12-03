//! The jelly's pond: three reeds on each side of the ground, nine soap bubbles
//! rising through the sky, its four themes, a window that stretches out of
//! its head like jelly, Bricolage Grotesque and Martian Mono, and pebbles
//! of soft irregular corners on crisp shadows.

use super::jelly_tokens::JELLY_THEMES;
use super::{
    Decor, Depth, Emergence, FloaterShape, Floaters, FontFile, Fonts, Forms, Ground, Habitat,
    Marker, Side, Stem, Tuft, Weights,
};
use crate::ui::design::palette::Token;
use crate::ui::design::pebble::Radii;
use crate::ui::design::spring::Spring;

/// A reed, its sway cycle and where it starts in it.
const fn reed(curve: [(f64, f64); 4], color: Token, period: f64, delay: f64) -> Stem {
    Stem {
        curve,
        width: 4.0,
        color,
        period,
        delay,
        swing: (-4.0, 5.0),
    }
}

/// The three reeds of a tuft, in a 70 by 64 box.
const REEDS: [Stem; 3] = [
    reed(
        [(14.0, 64.0), (12.0, 44.0), (16.0, 26.0), (10.0, 8.0)],
        Token::Moss,
        5.0,
        0.0,
    ),
    reed(
        [(26.0, 64.0), (28.0, 46.0), (24.0, 30.0), (30.0, 14.0)],
        Token::Moss2,
        6.2,
        1.2,
    ),
    reed(
        [(38.0, 64.0), (37.0, 50.0), (40.0, 38.0), (36.0, 26.0)],
        Token::Moss,
        4.4,
        2.4,
    ),
];

const TUFTS: [Tuft; 2] = [
    Tuft {
        side: Side::Left,
        inset: 6.0,
        size: (70.0, 64.0),
        mirrored: false,
        facets: &[],
        stems: &REEDS,
    },
    Tuft {
        side: Side::Right,
        inset: 10.0,
        size: (70.0, 64.0),
        mirrored: true,
        facets: &[],
        stems: &REEDS,
    },
];

/// Bricolage Grotesque, for what is read (assets/fonts, SIL OFL 1.1).
pub(super) const BRICOLAGE: FontFile = FontFile {
    family: "Bricolage Grotesque",
    data: include_bytes!("../../../../assets/fonts/BricolageGrotesque-Variable.ttf"),
    weights: (200.0, 800.0),
    optical_size: Some((12.0, 96.0)),
    mono: false,
};

/// Martian Mono, for figures and labels (assets/fonts, SIL OFL 1.1).
pub(super) const MARTIAN: FontFile = FontFile {
    family: "Martian Mono",
    data: include_bytes!("../../../../assets/fonts/MartianMono-Variable.ttf"),
    weights: (100.0, 800.0),
    optical_size: None,
    mono: true,
};

/// docs/design.md, "Type".
pub(super) const FONTS: Fonts = Fonts {
    title: BRICOLAGE,
    text: BRICOLAGE,
    mono: MARTIAN,
    weights: Weights {
        display: 500.0,
        title: 600.0,
        body: 400.0,
        body_strong: 600.0,
        small: 400.0,
        label: 500.0,
        figure: 500.0,
        code: 400.0,
    },
};

const fn r(tl: (f64, f64), tr: (f64, f64), br: (f64, f64), bl: (f64, f64)) -> Radii {
    Radii::round([tl, tr, br, bl])
}

/// docs/design.md, "Pebbles", "Elevation", the case and the ground.
pub(super) const FORMS: Forms = Forms {
    pebbles: [
        [
            r((9., 10.), (15., 13.), (10., 13.), (16., 13.)),
            r((15., 13.), (9., 11.), (16., 13.), (10., 12.)),
            r((12., 14.), (16., 12.), (9., 10.), (14., 12.)),
        ],
        [
            r((14., 15.), (22., 17.), (15., 19.), (24., 18.)),
            r((23., 18.), (13., 14.), (24., 19.), (15., 16.)),
            r((18., 20.), (25., 16.), (12., 13.), (20., 16.)),
        ],
        [
            r((22., 24.), (34., 26.), (20., 30.), (36., 28.)),
            r((34., 26.), (22., 28.), (36., 24.), (20., 26.)),
            r((28., 32.), (20., 22.), (34., 30.), (24., 20.)),
        ],
    ],
    window: Radii::uniform(26.0),
    depth: Depth {
        raised: 3.0,
        grounded: 3.0,
        sheet: 4.0,
        floating: 5.0,
        case: 6.0,
    },
    ground: Ground {
        hill: 12.0,
        height: 18.0,
        bank: ((0.4, 12.0), (0.6, 14.0)),
        sky: [((0.6, 22.0), (0.4, 18.0)), ((0.35, 16.0), (0.65, 20.0))],
        cut: 0.0,
        strata: None,
        foliage: None,
        sill: None,
        shore: None,
    },
    marker: Marker::None,
};

/// The pond's decor: the reeds, the bubbles.
pub(super) const DECOR: Decor = Decor {
    tufts: &TUFTS,
    panes: None,
    floaters: Floaters {
        count: 9,
        sizes: &[6.0, 9.0, 12.0],
        shape: FloaterShape::Ring,
        ring: 2.0,
        color: Token::Bubble,
        drift: 0.0,
        rise: 110.0,
        periods: (5.5, 7.0),
    },
};

/// docs/design.md, spring.open and spring.close: the width from 6 %, the
/// height from 14 % and a little bouncier, ordered out at 10 %.
pub(super) const EMERGENCE: Emergence = Emergence {
    from: (0.06, 0.14),
    x: Spring::new(0.45, 0.62),
    y: Spring::new(0.38, 0.50),
    lag: 0.0,
    gap: 6.0,
    closed_scale: 0.10,
    tilt: 0.0,
    unfurl: false,
};

pub static JELLY: Habitat = Habitat {
    creature: "jelly",
    name: "Wibble",
    themes: &JELLY_THEMES,
    decor: DECOR,
    emergence: EMERGENCE,
    fonts: FONTS,
    forms: FORMS,
};
