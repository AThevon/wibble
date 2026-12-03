#!/usr/bin/env python3
"""Writes src/ui/design/habitat/sprig_tokens.rs: the sprig's four themes.

    scripts/sprig-tokens.py > src/ui/design/habitat/sprig_tokens.rs

The sprig lives on a sunny windowsill, in a small greenhouse in the
morning. Its palette is made here from a few choices per pot, in OKLCH
(lightness, chroma, hue): the hue of its papers (a linen tinted by the
pot: terracotta's warm cream, the glaze's porcelain, the moss's sage, the
dusk's lavender grey), the hue and chroma of its accent (the pot, or for
dusk its violet flower, deep enough for white text: the primary button,
a selected entry, the sprout marking it, the seed packet's flower), the
hue of the spark that answers it (`loop`: a flower's colour, the focus
ring, a hot counter: sunny yellow, apricot, pink, lamplight amber), the
hue of its leaves (`moss`: the fern, the fallen leaves and the seedling)
and the wood of its sill (`soil`: oak, a weathered blue-grey paint, an
old olive-grey board, a dark walnut). Each colour that carries text is
then moved in lightness, a step at a time, until it reads on what it sits
on (4.6:1 for text, 3:1 for a boundary), and every ratio the tests check
is measured and written beside the table, as for the other habitats
(scripts/design-tokens.py, scripts/caillou-tokens.py,
scripts/tiggy-tokens.py, scripts/melow-tokens.py).

The sky is three flat panes of the greenhouse's glass per hour: a deep
blue-green night, mint, butter and peach at dawn, glass tinted blue then
green over a sunlit linen by day, honey, rose and mauve at dusk. The
ground is the sill, its top (`bubble`, the morning sun on it) over its
front board; the papers in dark are the greenhouse at night, each tinted
by its pot.
"""

import colorsys
import math

# name, paper hue, accent hue, accent chroma, spark hue, spark chroma,
# leaf hue, leaf lightness, sill hue, sill chroma
THEMES = [
    ("Terracotta", 68, 42, 0.15, 95, 0.15, 142, 0.76, 60, 0.072),
    ("Glazed", 235, 258, 0.135, 62, 0.12, 156, 0.72, 245, 0.035),
    ("Moss", 128, 140, 0.085, 355, 0.11, 125, 0.80, 100, 0.04),
    ("Dusk", 300, 302, 0.14, 78, 0.13, 182, 0.70, 40, 0.045),
]
TEXT = 4.6
BOUNDARY = 3.2
# The botanical ink: a deep leaf green, near black.
INK = 158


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


def sill(l, c, h, against, step=-0.01):
    """The sill at that hour: as deep as it needs to be for what lies on
    it (the input, the leaves) to stand out 3.2:1."""
    color, _ = fit(l, c, h, against, BOUNDARY, step)
    return color


def light(paper, accent, chroma, spark, spark_chroma, leaf, leaf_l, wood, wood_c):
    t = {}
    t["paper"] = oklch(0.978, 0.011, paper)
    t["paper2"] = oklch(0.945, 0.02, paper)
    t["ink"] = oklch(0.27, 0.035, INK)
    t["ink2"], _ = fit(0.5, 0.03, INK, [t["paper"], t["paper2"]], TEXT + 0.2, -0.01)
    t["hint"] = t["ink2"]
    white = (255, 255, 255)
    t["accent"], l = fit(0.62, chroma, accent, [white], TEXT, -0.01)
    t["onaccent"] = white
    t["accentcast"] = oklch(l - 0.15, chroma * 0.8, accent)
    t["loop"] = oklch(0.86, spark_chroma, spark)
    t["loopink"], _ = fit(0.38, 0.08, spark, [t["loop"]], TEXT + 1.0, -0.01)
    t["moss"] = oklch(leaf_l, 0.14, leaf)
    t["moss2"] = oklch(leaf_l - 0.1, 0.12, leaf + 8)
    t["onmoss"], _ = fit(0.27, 0.035, INK, [t["moss"]], TEXT, -0.01)
    t["field"] = t["paper"]
    # The sill by day, deep enough for the input and the leaves on it.
    t["soil"] = sill(0.5, wood_c, wood, [t["field"], t["moss"]])
    t["soilcast"] = oklch(0.3, wood_c * 0.8, wood)
    t["rim"] = oklch(0.52, 0.03, INK)
    t["cast"] = oklch(0.85, 0.03, paper)
    # The morning sun: on the sill's top, in the beams, the pollen.
    t["bubble"] = oklch(0.975, 0.035, 95)
    t["error"] = error(t["paper"], True)
    # The greenhouse's glass, three flat panes per hour, top to bottom.
    t["sky"] = [
        [oklch(0.37, 0.05, 235), oklch(0.335, 0.045, 215), oklch(0.3, 0.04, 195)],
        [oklch(0.94, 0.03, 150), oklch(0.93, 0.045, 92), oklch(0.91, 0.055, 62)],
        [oklch(0.95, 0.028, 205), oklch(0.94, 0.032, 170), oklch(0.93, 0.03, paper + 20)],
        [oklch(0.91, 0.06, 82), oklch(0.875, 0.055, 25), oklch(0.84, 0.05, 340)],
    ]
    night = sill(0.3, wood_c * 0.8, wood + 10, [t["field"], t["moss"]])
    dawn = sill(0.46, wood_c, wood - 10, [t["field"], t["moss"]])
    dusk = sill(0.44, wood_c, wood - 20, [t["field"], t["moss"]])
    t["phased"] = [
        (night, oklch(0.18, wood_c * 0.6, wood + 10), night),
        (dawn, oklch(0.28, wood_c * 0.8, wood - 10), t["cast"]),
        (t["soil"], t["soilcast"], t["cast"]),
        (dusk, oklch(0.27, wood_c * 0.8, wood - 20), oklch(0.74, 0.05, 20)),
    ]
    return t


def dark(paper, accent, chroma, spark, spark_chroma, leaf, leaf_l, wood, wood_c):
    t = {}
    # The greenhouse at night, tinted by the pot.
    t["paper"] = oklch(0.255, 0.02, paper)
    t["paper2"] = oklch(0.305, 0.024, paper)
    t["ink"] = oklch(0.955, 0.012, paper)
    t["ink2"], _ = fit(0.78, 0.022, paper, [t["paper"], t["paper2"]], TEXT + 0.2, 0.01)
    t["hint"] = oklch(0.85, 0.02, paper)
    t["accent"] = oklch(0.77, chroma * 0.8, accent)
    t["onaccent"], _ = fit(0.22, 0.04, accent, [t["accent"]], TEXT + 1.0, -0.01)
    t["accentcast"] = oklch(0.47, chroma * 0.8, accent)
    t["loop"] = oklch(0.86, spark_chroma * 0.9, spark)
    t["loopink"], _ = fit(0.36, 0.08, spark, [t["loop"]], TEXT + 1.0, -0.01)
    t["moss"] = oklch(leaf_l - 0.12, 0.12, leaf)
    t["moss2"] = oklch(leaf_l - 0.21, 0.1, leaf + 8)
    t["onmoss"], _ = fit(0.22, 0.04, leaf, [t["moss"]], TEXT, -0.01)
    t["soil"] = oklch(0.2, wood_c * 0.7, wood)
    t["soilcast"] = oklch(0.14, wood_c * 0.5, wood)
    t["field"] = oklch(0.35, 0.024, paper)
    t["rim"] = oklch(0.64, 0.03, paper)
    t["cast"] = oklch(0.15, 0.016, paper)
    # Moonlight on the sill: dim, never a line of light.
    t["bubble"] = oklch(0.6, 0.03, 200)
    t["error"] = error(t["paper"], False)
    t["sky"] = [
        [oklch(0.23, 0.04, 230), oklch(0.205, 0.035, 215), oklch(0.185, 0.03, 195)],
        [oklch(0.32, 0.035, 150), oklch(0.305, 0.045, 85), oklch(0.29, 0.05, 55)],
        [oklch(0.33, 0.035, 210), oklch(0.31, 0.035, 175), oklch(0.29, 0.03, paper)],
        [oklch(0.34, 0.05, 75), oklch(0.31, 0.05, 20), oklch(0.285, 0.045, 340)],
    ]
    t["phased"] = [
        (oklch(0.15, wood_c * 0.6, wood), oklch(0.1, wood_c * 0.4, wood), t["cast"]),
        (oklch(0.19, wood_c * 0.7, wood - 10), oklch(0.13, wood_c * 0.5, wood - 10), t["cast"]),
        (t["soil"], t["soilcast"], t["cast"]),
        (oklch(0.19, wood_c * 0.7, wood - 20), oklch(0.13, wood_c * 0.5, wood - 20), t["cast"]),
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
        "// Generated by scripts/sprig-tokens.py: run it again rather than",
        "// editing a value by hand.",
        "",
        "//! The sprig's habitat palette: its four themes, one per pot, each in",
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
    out.append("/// Terracotta (the default), Glazed, Moss and Dusk, in the order of the")
    out.append("/// sprig's colour variants (`creature::kind::SPRIG`).")
    out.append("pub const SPRIG_THEMES: [ThemeTokens; 4] = [")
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
