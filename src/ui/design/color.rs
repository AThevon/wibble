//! An sRGB color as the tokens keep it, its WCAG contrast, and its AppKit
//! and Core Graphics forms.

use objc2::rc::Retained;
use objc2_app_kit::NSColor;
use objc2_core_foundation::CFRetained;
use objc2_core_graphics::CGColor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// From `0xRRGGBB`.
    pub const fn hex(hex: u32) -> Self {
        Self {
            r: (hex >> 16) as u8,
            g: (hex >> 8) as u8,
            b: hex as u8,
        }
    }

    pub const fn to_hex(self) -> u32 {
        (self.r as u32) << 16 | (self.g as u32) << 8 | self.b as u32
    }

    fn channels(self) -> [f64; 3] {
        [self.r, self.g, self.b].map(|c| f64::from(c) / 255.0)
    }

    /// Relative luminance (WCAG 2).
    pub fn luminance(self) -> f64 {
        let [r, g, b] = self.channels().map(|c| {
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// The WCAG contrast ratio between two colors, 1 to 21.
    pub fn contrast(self, other: Rgb) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// `t` of the way from this color to `other` (0 to 1).
    pub fn mix(self, other: Rgb, t: f64) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        let channel =
            |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * t).round() as u8;
        Rgb {
            r: channel(self.r, other.r),
            g: channel(self.g, other.g),
            b: channel(self.b, other.b),
        }
    }

    pub fn ns(self) -> Retained<NSColor> {
        self.ns_alpha(1.0)
    }

    pub fn ns_alpha(self, alpha: f64) -> Retained<NSColor> {
        let [r, g, b] = self.channels();
        NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, alpha)
    }

    pub fn cg(self) -> CFRetained<CGColor> {
        self.cg_alpha(1.0)
    }

    pub fn cg_alpha(self, alpha: f64) -> CFRetained<CGColor> {
        let [r, g, b] = self.channels();
        CGColor::new_srgb(r, g, b, alpha)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mix_goes_from_one_color_to_the_other() {
        let (a, b) = (Rgb::hex(0x000000), Rgb::hex(0xff8040));
        assert_eq!(a.mix(b, 0.0), a);
        assert_eq!(a.mix(b, 1.0), b);
        assert_eq!(a.mix(b, 0.5), Rgb::hex(0x804020));
        assert_eq!(a.mix(b, 2.0), b);
    }

    #[test]
    fn contrast_matches_the_wcag_extremes() {
        let (white, black) = (Rgb::hex(0xFFFFFF), Rgb::hex(0x000000));
        assert!((white.contrast(black) - 21.0).abs() < 1e-9);
        assert!((white.contrast(white) - 1.0).abs() < 1e-9);
        assert_eq!(Rgb::hex(0x2E33D1).to_hex(), 0x2E33D1);
    }
}
