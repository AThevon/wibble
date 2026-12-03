//! Elevation: flat paper with crisp shadows offset downward, never blurred
//! (docs/design.md); only the window's own drop shadow blurs.

use super::palette::{Mode, Token};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Elevation {
    /// The sky and the ground: no shadow.
    Flat,
    /// Pebbles on the sky or on paper.
    Raised,
    /// Pebbles on the ground.
    Grounded,
    /// Sheets, on the sky.
    Sheet,
    /// Menus, bubbles, popovers.
    Floating,
}

/// A crisp shadow: the shape again, offset down and filled flat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub color: Token,
    /// How far below the shape, in points.
    pub offset: f64,
    /// A 1 pt outline in the shadow's color around the shape, where it
    /// would melt into a dark surface.
    pub outline: bool,
}

/// What hovering adds to a pebble: it rises this much above its shadow.
pub const HOVER_LIFT: f64 = 2.0;
/// And tilts this much, in degrees, alternating sign between neighbours.
pub const HOVER_TILT: f64 = 1.0;

impl Elevation {
    pub fn shadow(self, mode: Mode) -> Option<Shadow> {
        // How deep each falls is the habitat's (`habitat::Depth`).
        let depth = super::habitat::current().forms.depth;
        let (color, offset) = match self {
            Elevation::Flat => return None,
            Elevation::Raised => (Token::Cast, depth.raised),
            Elevation::Grounded => (Token::SoilCast, depth.grounded),
            Elevation::Sheet => (Token::SkyCast, depth.sheet),
            Elevation::Floating => (Token::Cast, depth.floating),
        };
        Some(Shadow {
            color,
            offset,
            outline: self == Elevation::Floating && mode == Mode::Dark,
        })
    }
}

/// The window's drop shadow, the one that blurs: a crisp `cast` step plus a
/// soft halo.
pub mod window {
    /// The crisp step under the case: the habitat's (`habitat::Depth::case`).
    pub fn offset() -> f64 {
        super::super::habitat::current().forms.depth.case
    }
    /// The soft halo: offset, blur radius and opacity.
    pub const HALO_OFFSET: f64 = 18.0;
    pub const HALO_BLUR: f64 = 40.0;
    pub const HALO_OPACITY: f64 = 0.4;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_match_master() {
        assert_eq!(Elevation::Flat.shadow(Mode::Light), None);
        let raised = Elevation::Raised.shadow(Mode::Light).unwrap();
        assert_eq!((raised.color, raised.offset), (Token::Cast, 3.0));
        let ground = Elevation::Grounded.shadow(Mode::Dark).unwrap();
        assert_eq!((ground.color, ground.offset), (Token::SoilCast, 3.0));
        assert_eq!(Elevation::Sheet.shadow(Mode::Light).unwrap().offset, 4.0);
        assert!(!Elevation::Floating.shadow(Mode::Light).unwrap().outline);
        assert!(Elevation::Floating.shadow(Mode::Dark).unwrap().outline);
    }
}
