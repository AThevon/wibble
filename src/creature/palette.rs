//! The creature's eight colour slots (docs/creature.md) and its four themes.
//!
//! Colours are sRGB bytes; [`linear`] gives the
//! renderer's linear RGB. The derived colours (sss tint, rim, lid line,
//! freckle glow) are the renderer's to compute from these.

use glam::Vec3;

/// An sRGB colour, one byte a channel.
pub type Rgb = [u8; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// The body's albedo, the antenna stem and the eyelids.
    pub body: Rgb,
    /// The freckles (mask B).
    pub freckle: Rgb,
    /// The porthole's lining ring and tunnel (mask R).
    pub lining: Rgb,
    /// The blush (mask G) and the tongue.
    pub cheek: Rgb,
    /// The feet and the nub tips.
    pub feet: Rgb,
    /// The antenna loop.
    pub loop_: Rgb,
    pub iris_left: Rgb,
    pub iris_right: Rgb,
}

/// The default theme (docs/creature.md).
pub const PERIWINKLE: Palette = Palette {
    body: [0x8C, 0x9B, 0xF2],
    freckle: [0x55, 0x60, 0xD0],
    lining: [0xFF, 0xC9, 0xA8],
    cheek: [0xFF, 0x8F, 0xA3],
    feet: [0x3D, 0x3A, 0x8C],
    loop_: [0xC8, 0xF0, 0x6B],
    iris_left: [0xF5, 0xB8, 0x3D],
    iris_right: [0xF5, 0xB8, 0x3D],
};

pub const MATCHA: Palette = Palette {
    body: [0x9C, 0xCB, 0x8A],
    freckle: [0x4F, 0x8A, 0x5B],
    lining: [0xFF, 0xE6, 0xB8],
    cheek: [0xFF, 0x9F, 0x9F],
    feet: [0x2F, 0x4F, 0x3A],
    loop_: [0xFF, 0xD3, 0x6B],
    iris_left: [0xC2, 0x91, 0x52],
    iris_right: [0xC2, 0x91, 0x52],
};

pub const APRICOT: Palette = Palette {
    body: [0xF7, 0xB2, 0x7A],
    freckle: [0xC8, 0x66, 0x3A],
    lining: [0xFF, 0xF0, 0xD6],
    cheek: [0xFF, 0x7F, 0x8A],
    feet: [0x6A, 0x35, 0x50],
    loop_: [0x8F, 0xE3, 0xE0],
    iris_left: [0x3E, 0x8F, 0xD8],
    iris_right: [0x3E, 0x8F, 0xD8],
};

pub const MIDNIGHT: Palette = Palette {
    body: [0x4A, 0x4E, 0x8F],
    freckle: [0x9A, 0xA4, 0xFF],
    lining: [0xF2, 0xC7, 0xE8],
    cheek: [0xFF, 0x8F, 0xB8],
    feet: [0x1E, 0x1C, 0x3D],
    loop_: [0xFF, 0xE0, 0x8A],
    iris_left: [0x8C, 0xF0, 0xC8],
    iris_right: [0x8C, 0xF0, 0xC8],
};

/// The jelly's own themes (docs/creature.md), with their names, the default first.
pub const THEMES: [(&str, Palette); 4] = [
    ("Periwinkle", PERIWINKLE),
    ("Matcha", MATCHA),
    ("Apricot", APRICOT),
    ("Midnight", MIDNIGHT),
];

impl Default for Palette {
    fn default() -> Self {
        PERIWINKLE
    }
}

/// An sRGB colour as linear RGB, 0 .. 1.
pub fn linear(rgb: Rgb) -> Vec3 {
    let channel = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    Vec3::new(channel(rgb[0]), channel(rgb[1]), channel(rgb[2]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periwinkle_is_the_default_and_first_theme() {
        assert_eq!(Palette::default(), PERIWINKLE);
        assert_eq!(THEMES[0].1, PERIWINKLE);
    }

    #[test]
    fn srgb_turns_linear() {
        assert_eq!(linear([0, 0, 0]), Vec3::ZERO);
        assert_eq!(linear([255, 255, 255]), Vec3::ONE);
        assert!((linear([188, 188, 188]).x - 0.5).abs() < 0.01);
    }
}
