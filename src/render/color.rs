//! The palette as the shaders want it: the eight slots in linear RGB, and the
//! four colours derived from them in OKLCH (docs/creature.md): the sss tint,
//! the rim tint, the lid line and the freckle glow.

use glam::Vec3;

use crate::creature::palette::{Palette, linear};

/// Every colour the shaders read, linear RGB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub body: Vec3,
    pub freckle: Vec3,
    pub lining: Vec3,
    pub cheek: Vec3,
    pub feet: Vec3,
    pub loop_: Vec3,
    pub iris_left: Vec3,
    pub iris_right: Vec3,
    /// "Orchid Glow": what light turns into inside the jelly.
    pub sss: Vec3,
    pub rim: Vec3,
    pub lid_line: Vec3,
    /// "Starlight": the lit freckles.
    pub freckle_glow: Vec3,
    /// A mineral kind's agate band and geode bowl ([`Variant::extra`]):
    /// its variant's when the palette is one, else made from its crystals.
    ///
    /// [`Variant::extra`]: crate::creature::kind::Variant::extra
    pub agate: Vec3,
    pub bowl: Vec3,
}

impl Colors {
    pub fn new(palette: &Palette) -> Self {
        let body = linear(palette.body);
        let freckle = linear(palette.freckle);
        let body_lch = Lch::from_linear(body);
        let sss = {
            // The body hue turned 40% of the way to 20 degrees, the short way.
            let target = 20f32.to_radians();
            let delta = wrap_angle(target - body_lch.h);
            Lch {
                l: 0.70,
                c: (body_lch.c + 0.06).max(0.16),
                h: body_lch.h + 0.4 * delta,
            }
        };
        let rim = Lch {
            l: (body_lch.l + 0.15).min(0.98),
            c: body_lch.c * 0.6,
            ..body_lch
        };
        let lid_line = Lch {
            l: (body_lch.l - 0.25).max(0.05),
            ..body_lch
        };
        let freckle_lch = Lch::from_linear(freckle);
        let freckle_glow = Lch {
            l: (freckle_lch.l + 0.25).min(0.97),
            ..freckle_lch
        };
        let lining_lch = Lch::from_linear(linear(palette.lining));
        let (agate, bowl) = extra(palette).map_or_else(
            || {
                let agate = Lch {
                    l: 0.94,
                    c: lining_lch.c * 0.15,
                    ..lining_lch
                };
                let bowl = Lch {
                    l: 0.34,
                    c: lining_lch.c * 0.6,
                    ..lining_lch
                };
                (agate.to_linear(), bowl.to_linear())
            },
            |[agate, bowl]| (linear(agate), linear(bowl)),
        );
        Self {
            body,
            freckle,
            lining: linear(palette.lining),
            cheek: linear(palette.cheek),
            feet: linear(palette.feet),
            loop_: linear(palette.loop_),
            iris_left: linear(palette.iris_left),
            iris_right: linear(palette.iris_right),
            sss: sss.to_linear(),
            rim: rim.to_linear(),
            lid_line: lid_line.to_linear(),
            freckle_glow: freckle_glow.to_linear(),
            agate,
            bowl,
        }
    }
}

/// The two extra colours of the kind's variant that wears `palette`, if it
/// has them (the jelly's are unused, black).
fn extra(palette: &Palette) -> Option<[crate::creature::palette::Rgb; 2]> {
    crate::creature::kind::KINDS
        .iter()
        .flat_map(|kind| kind.variants)
        .find(|variant| variant.palette == *palette)
        .map(|variant| variant.extra)
        .filter(|extra| extra.iter().any(|c| *c != [0, 0, 0]))
}

/// A colour in OKLCH: lightness 0..1, chroma, hue in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lch {
    l: f32,
    c: f32,
    h: f32,
}

impl Lch {
    fn from_linear(rgb: Vec3) -> Self {
        let lab = oklab(rgb);
        Self {
            l: lab.x,
            c: lab.y.hypot(lab.z),
            h: lab.z.atan2(lab.y),
        }
    }

    /// Back to linear RGB, the chroma lowered until it fits the sRGB gamut.
    fn to_linear(self) -> Vec3 {
        let at = |c: f32| linear_from_oklab(Vec3::new(self.l, c * self.h.cos(), c * self.h.sin()));
        let inside = |rgb: Vec3| rgb.min_element() >= -1e-4 && rgb.max_element() <= 1.0 + 1e-4;
        if inside(at(self.c)) {
            return at(self.c).clamp(Vec3::ZERO, Vec3::ONE);
        }
        let (mut lo, mut hi) = (0.0, self.c);
        for _ in 0..24 {
            let mid = 0.5 * (lo + hi);
            if inside(at(mid)) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        at(lo).clamp(Vec3::ZERO, Vec3::ONE)
    }
}

fn wrap_angle(a: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    (a + std::f32::consts::PI).rem_euclid(tau) - std::f32::consts::PI
}

fn oklab(rgb: Vec3) -> Vec3 {
    let l = 0.412_221_46 * rgb.x + 0.536_332_55 * rgb.y + 0.051_445_995 * rgb.z;
    let m = 0.211_903_5 * rgb.x + 0.680_699_5 * rgb.y + 0.107_396_96 * rgb.z;
    let s = 0.088_302_46 * rgb.x + 0.281_718_85 * rgb.y + 0.629_978_7 * rgb.z;
    let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
    Vec3::new(
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    )
}

fn linear_from_oklab(lab: Vec3) -> Vec3 {
    let l = lab.x + 0.396_337_78 * lab.y + 0.215_803_76 * lab.z;
    let m = lab.x - 0.105_561_346 * lab.y - 0.063_854_17 * lab.z;
    let s = lab.x - 0.089_484_18 * lab.y - 1.291_485_5 * lab.z;
    let (l, m, s) = (l * l * l, m * m * m, s * s * s);
    Vec3::new(
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    )
}

/// Linear RGB to sRGB bytes.
#[cfg(test)]
fn srgb_bytes(rgb: Vec3) -> [u8; 3] {
    let encode = |c: f32| {
        let c = c.clamp(0.0, 1.0);
        let e = if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        (e * 255.0).round() as u8
    };
    [encode(rgb.x), encode(rgb.y), encode(rgb.z)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creature::palette::{APRICOT, MATCHA, MIDNIGHT, PERIWINKLE};

    fn near(a: [u8; 3], b: [u8; 3], tolerance: i32) -> bool {
        a.iter()
            .zip(b)
            .all(|(&x, y)| (i32::from(x) - i32::from(y)).abs() <= tolerance)
    }

    #[test]
    fn oklab_round_trips() {
        for rgb in [
            Vec3::new(0.2, 0.5, 0.9),
            Vec3::new(1.0, 0.0, 0.3),
            Vec3::ONE,
        ] {
            assert!((linear_from_oklab(oklab(rgb)) - rgb).abs().max_element() < 1e-4);
        }
    }

    #[test]
    fn periwinkle_derives_the_reference_colours() {
        let colors = Colors::new(&PERIWINKLE);
        // docs/creature.md: sss about #D07AE6, freckle glow about #A9B1FF.
        let sss = srgb_bytes(colors.sss);
        assert!(near(sss, [0xD0, 0x7A, 0xE6], 28), "sss {sss:02X?}");
        let glow = srgb_bytes(colors.freckle_glow);
        assert!(near(glow, [0xA9, 0xB1, 0xFF], 24), "glow {glow:02X?}");
        // The lid line is darker than the body, the rim lighter.
        assert!(colors.lid_line.length() < colors.body.length());
        assert!(colors.rim.length() > colors.body.length());
    }

    #[test]
    fn every_theme_stays_in_gamut() {
        for palette in [PERIWINKLE, MATCHA, APRICOT, MIDNIGHT] {
            let colors = Colors::new(&palette);
            for c in [colors.sss, colors.rim, colors.lid_line, colors.freckle_glow] {
                assert!(c.min_element() >= 0.0 && c.max_element() <= 1.0, "{c}");
                assert!(c.is_finite());
            }
        }
    }

    #[test]
    fn a_stone_wears_its_variants_extra() {
        use crate::creature::kind::CAILLOU;
        for variant in CAILLOU.variants {
            let colors = Colors::new(&variant.palette);
            assert_eq!(colors.agate, linear(variant.extra[0]));
            assert_eq!(colors.bowl, linear(variant.extra[1]));
        }
        // An unknown palette: a pale band and a dark bowl of its crystals' hue.
        let colors = Colors::new(&Palette {
            body: [1, 2, 3],
            ..CAILLOU.variants[0].palette
        });
        assert!(colors.agate.min_element() > 0.6);
        assert!(colors.bowl.max_element() < 0.2);
    }

    #[test]
    fn a_grey_body_still_gets_a_tint() {
        let palette = Palette {
            body: [128, 128, 128],
            ..PERIWINKLE
        };
        let colors = Colors::new(&palette);
        assert!(colors.sss.is_finite());
        assert!(colors.sss.max_element() - colors.sss.min_element() > 0.05);
    }
}
