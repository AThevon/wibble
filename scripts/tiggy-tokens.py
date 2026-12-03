#!/usr/bin/env python3
"""Writes src/ui/design/habitat/tiggy_tokens.rs: the tiggy's four themes.

    scripts/tiggy-tokens.py > src/ui/design/habitat/tiggy_tokens.rs

The tiggy lives in a warm jungle clearing. Its palette is made here from a
few choices per coat, in OKLCH (lightness, chroma, hue): the hue of its
papers (sunlit cream for amber and golden, a cool snow for snow, a faint
dusk lilac for midnight), the hue and chroma of its accent (the coat or
its stripes: the primary button, a selected entry, the decor's flower),
the hue of the spark that answers it (`loop`: its eyes, mostly; the focus
ring, a hot counter), the hue of the clearing's leaves (`moss`, the
leaves and the grass) and the hue of what drifts through the air
(`bubble`: pollen by day, fireflies by night, never a glow). Each colour
that carries text is then moved in lightness, a step at a time, until it
reads on what it sits on (4.6:1 for text, 3:1 for a boundary), and every
ratio the tests check is measured and written beside the table, as for
the jelly and the caillou (scripts/design-tokens.py,
scripts/caillou-tokens.py).

The sky is the clearing's foliage in three flat layers per hour: deep
jungle green at night, peach at dawn, sunlit leaves by day, amber at
dusk. The ground is warm earth.
"""

import colorsys
import math

# name, paper hue, accent hue, accent chroma, spark hue, spark chroma,
# leaf hue, drift hue
THEMES = [
    ("Amber", 72, 45, 0.165, 128, 0.15, 138, 92),
    ("Snow", 245, 255, 0.105, 2, 0.10, 168, 225),
    ("Golden", 85, 78, 0.125, 178, 0.10, 128, 88),
    ("Midnight", 305, 330, 0.115, 118, 0.15, 150, 115),
]
TEXT = 4.6
BOUNDARY = 3.2


def oklch(l, c, h):
    a, b = c * math.cos(math.radians(h)), c * math.sin(math.radians(h))
    l_ = l + 0.3963377774 * a + 0.2158037573 * b
    m_ = l - 0.1055613458 * a - 0.0638541728 * b
    s_ = l - 0.0894841775 * a - 1.2914855480 * b
    l3, m3, s3 = l_ ** 3, m_ ** 3, s_ ** 3
    r = 4.0767416621 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3
    g = -1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3
    bl = -0.0041960863 * l3 - 0.7034186147 * m3 + 1.7076147010 * s3

    def gamma(x):
        x = min(max(x, 0.0), 1.0)
        return 12.92 * x if x <= 0.0031308 else 1.055 * x ** (1 / 2.4) - 0.055

    return tuple(round(gamma(x) * 255) for x in (r, g, bl))


def hsl(h, s, l):
    r, g, b = colorsys.hls_to_rgb(h / 360, l / 100, s / 100)
    return tuple(round(x * 255) for x in (r, g, b))


def luminance(c):
    def channel(x):
        x /= 255
        return x / 12.92 if x <= 0.03928 else ((x + 0.055) / 1.055) ** 2.4

    r, g, b = (channel(x) for x in c)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a, b):
    x, y = luminance(a), luminance(b)
    return (max(x, y) + 0.05) / (min(x, y) + 0.05)


def fit(l, c, h, against, target, step):
    """oklch(l, c, h), its lightness moved by `step` until it reaches
    `target` against each colour of `against`."""
    color = oklch(l, c, h)
    while any(contrast(color, x) < target for x in against) and 0.02 < l < 0.98:
        l += step
        color = oklch(l, c, h)
    return color, l


TARGET_ERROR = 4.6


def error(paper, light):
    lightness = 48 if light else 68
    step = -1 if light else 1
    color = hsl(8, 70 if light else 80, lightness)
    while contrast(color, paper) < TARGET_ERROR and 10 < lightness < 95:
        lightness += step
        color = hsl(8, 70 if light else 80, lightness)
    return color


def light(paper, accent, chroma, spark, spark_chroma, leaf, drift):
    t = {}
    t["paper"] = oklch(0.977, 0.012, paper)
    t["paper2"] = oklch(0.935, 0.022, paper)
    t["ink"] = oklch(0.27, 0.04, accent)
    t["ink2"], _ = fit(0.49, 0.04, accent, [t["paper"], t["paper2"]], TEXT + 0.2, -0.01)
    t["hint"] = t["ink2"]
    white = (255, 255, 255)
    t["accent"], l = fit(0.62, chroma, accent, [white], TEXT, -0.01)
    t["onaccent"] = white
    t["accentcast"] = oklch(l - 0.16, chroma * 0.8, accent)
    t["loop"] = oklch(0.85, spark_chroma, spark)
    t["loopink"], _ = fit(0.36, 0.08, spark, [t["loop"]], TEXT + 1.0, -0.01)
    t["moss"] = oklch(0.72, 0.12, leaf)
    t["moss2"] = oklch(0.62, 0.115, leaf + 6)
    t["onmoss"] = t["ink"]
    t["soil"] = oklch(0.37, 0.04, 55)
    t["soilcast"] = oklch(0.27, 0.035, 50)
    t["field"] = t["paper"]
    # Unused by a view in light: the decor's stones and its leaves' veins.
    t["rim"] = oklch(0.78, 0.035, paper)
    t["cast"] = oklch(0.80, 0.04, paper)
    t["bubble"] = oklch(0.88, 0.12, drift)
    t["error"] = error(t["paper"], True)
    t["sky"] = [
        [oklch(l, 0.045, leaf + 30) for l in (0.39, 0.345, 0.30)],
        [oklch(l, 0.045, 45) for l in (0.93, 0.89, 0.85)],
        [oklch(l, 0.055, leaf - 18) for l in (0.945, 0.905, 0.865)],
        [oklch(l, 0.06, 60) for l in (0.925, 0.885, 0.845)],
    ]
    night = oklch(0.24, 0.03, leaf + 20)
    t["phased"] = [
        (night, oklch(0.165, 0.02, leaf + 20), night),
        (t["soil"], t["soilcast"], t["cast"]),
        (t["soil"], t["soilcast"], t["cast"]),
        (t["soil"], t["soilcast"], t["cast"]),
    ]
    return t


def dark(paper, accent, chroma, spark, spark_chroma, leaf, drift):
    t = {}
    # The clearing at night: a deep warm shade, faintly tinted by the coat.
    t["paper"] = oklch(0.255, 0.016, accent)
    t["paper2"] = oklch(0.305, 0.02, accent)
    t["ink"] = oklch(0.95, 0.014, paper)
    t["ink2"], _ = fit(0.78, 0.028, accent, [t["paper"], t["paper2"]], TEXT + 0.2, 0.01)
    t["hint"] = oklch(0.85, 0.02, accent)
    t["accent"] = oklch(0.77, chroma * 0.8, accent)
    t["onaccent"], _ = fit(0.22, 0.04, accent, [t["accent"]], TEXT + 1.0, -0.01)
    t["accentcast"] = oklch(0.48, chroma * 0.8, accent)
    t["loop"] = oklch(0.87, spark_chroma * 0.9, spark)
    t["loopink"], _ = fit(0.36, 0.08, spark, [t["loop"]], TEXT + 1.0, -0.01)
    t["moss"] = oklch(0.62, 0.11, leaf)
    t["moss2"] = oklch(0.54, 0.10, leaf + 6)
    t["onmoss"], _ = fit(0.22, 0.04, leaf, [t["moss"]], TEXT, -0.01)
    t["soil"] = oklch(0.175, 0.02, 55)
    t["soilcast"] = oklch(0.125, 0.015, 50)
    t["field"] = oklch(0.35, 0.022, accent)
    # The input's rim, and the decor's stones.
    t["rim"] = oklch(0.62, 0.03, paper)
    t["cast"] = oklch(0.15, 0.012, accent)
    t["bubble"] = oklch(0.88, 0.13, drift)
    t["error"] = error(t["paper"], False)
    t["sky"] = [
        [oklch(l, 0.03, leaf + 30) for l in (0.225, 0.20, 0.175)],
        [oklch(l, 0.05, 40) for l in (0.34, 0.305, 0.27)],
        [oklch(l, 0.05, leaf) for l in (0.33, 0.295, 0.26)],
        [oklch(l, 0.055, 55) for l in (0.34, 0.305, 0.27)],
    ]
    night = oklch(0.28, 0.03, leaf + 20)
    t["phased"] = [
        (night, t["soilcast"], t["cast"]),
        (t["soil"], t["soilcast"], t["cast"]),
        (t["soil"], t["soilcast"], t["cast"]),
        (t["soil"], t["soilcast"], t["cast"]),
    ]
    return t


FIELDS = [
    "paper", "paper2", "ink", "ink2", "hint", "accent", "onaccent", "accentcast",
    "loop", "loopink", "moss", "moss2", "onmoss", "soil", "soilcast", "field",
    "rim", "cast", "bubble", "error",
]


def pairs(t):
    return [
        ("ink_paper", t["ink"], t["paper"]),
        ("ink2_paper", t["ink2"], t["paper"]),
        ("ink2_paper2", t["ink2"], t["paper2"]),
        ("onaccent_accent", t["onaccent"], t["accent"]),
        ("loopink_loop", t["loopink"], t["loop"]),
        ("onmoss_moss", t["onmoss"], t["moss"]),
        ("field_soil", t["field"], t["soil"]),
        ("ink_field", t["ink"], t["field"]),
        ("hint_field", t["hint"], t["field"]),
        ("rim_soil", t["rim"], t["soil"]),
    ]


def rust(c):
    return "Rgb::hex(0x%02X%02X%02X)" % c


def const(name):
    return name.upper().replace(" ", "_")


def main():
    out = [
        "// Generated by scripts/tiggy-tokens.py: run it again rather than",
        "// editing a value by hand.",
        "",
        "//! The tiggy's habitat palette: its four themes, one per coat, each in",
        "//! light and dark, with the contrast ratios the generator measured.",
        "",
        "use crate::ui::design::color::Rgb;",
        "use crate::ui::design::palette::{Phased, ThemeTokens, Tokens};",
        "",
    ]
    measured = []
    for name, *choices in THEMES:
        for mode, make in (("light", light), ("dark", dark)):
            t = make(*choices)
            out.append(f"const {const(name)}_{mode.upper()}: Tokens = Tokens {{")
            for field in FIELDS:
                rust_name = "loop_" if field == "loop" else field
                out.append(f"    {rust_name}: {rust(t[field])},")
            out.append("    sky: [")
            for bands in t["sky"]:
                out.append("        [" + ", ".join(rust(b) for b in bands) + "],")
            out.append("    ],")
            out.append("    phased: [")
            for soil, soilcast, skycast in t["phased"]:
                out.append("        Phased {")
                out.append(f"            soil: {rust(soil)},")
                out.append(f"            soilcast: {rust(soilcast)},")
                out.append(f"            skycast: {rust(skycast)},")
                out.append("        },")
            out.append("    ],")
            out.append("};")
            out.append("")
            for pair, a, b in pairs(t):
                measured.append((name, mode == "dark", pair, round(contrast(a, b), 2)))
    out.append("/// Amber (the default), Snow, Golden and Midnight, in the order of the")
    out.append("/// tiggy's colour variants (`creature::kind::TIGGY`).")
    out.append("pub const TIGGY_THEMES: [ThemeTokens; 4] = [")
    for name, *_ in THEMES:
        out.append("    ThemeTokens {")
        out.append(f'        name: "{name}",')
        out.append(f"        light: {const(name)}_LIGHT,")
        out.append(f"        dark: {const(name)}_DARK,")
        out.append("    },")
    out.append("];")
    out.append("")
    out.append("/// The ratios the generator measured, per theme and mode, to check")
    out.append("/// the table against: (theme, dark, pair, ratio).")
    out.append("#[cfg(test)]")
    out.append("pub const MEASURED: &[(&str, bool, &str, f64)] = &[")
    for name, dark_, pair, ratio in measured:
        out.append(f'    ("{name}", {str(dark_).lower()}, "{pair}", {ratio}),')
    out.append("];")
    print("\n".join(out))


if __name__ == "__main__":
    main()
