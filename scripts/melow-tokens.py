#!/usr/bin/env python3
"""Writes src/ui/design/habitat/melow_tokens.rs: the melow's four themes.

    scripts/melow-tokens.py > src/ui/design/habitat/melow_tokens.rs

The melow lives on a laid-back beach at golden hour. Its palette is made
here from a few choices per melon, in OKLCH (lightness, chroma, hue): the
hue of its papers (a warm sand tinted by the melon: honeydew's green,
watermelon's pink, cantaloupe's peach, canary's butter), the hue and
chroma of its accent (the melon's own colour, deep enough for white text:
the primary button, a selected entry, the decor's starfish), the hue of
the spark that answers it (`loop`: the focus ring, a hot counter; a
beach towel's coral, a rind's green, the sea's teal, the sky's blue) and
the hue of the beach grass and the palm (`moss`). Each colour that
carries text is then moved in lightness, a step at a time, until it reads
on what it sits on (4.6:1 for text, 3:1 for a boundary), and every ratio
the tests check is measured and written beside the table, as for the
other habitats (scripts/design-tokens.py, scripts/caillou-tokens.py,
scripts/tiggy-tokens.py).

The sky is three flat stripes, a retro sunset's, per hour: indigo at
night, lilac to peach at dawn, a summer blue by day, gold to coral at the
golden hour. The ground is the sea, deep and calm, its foam (`bubble`)
where it meets the sky; the papers in dark are a night swim's slate.
"""

import colorsys
import math

# name, paper hue, accent hue, accent chroma, spark hue, spark chroma,
# leaf hue
THEMES = [
    ("Honeydew", 112, 150, 0.13, 32, 0.13, 132),
    ("Watermelon", 28, 22, 0.175, 150, 0.13, 142),
    ("Cantaloupe", 68, 50, 0.15, 195, 0.10, 128),
    ("Canary", 96, 80, 0.15, 245, 0.11, 138),
]
TEXT = 4.6
BOUNDARY = 3.2
# The night beach's slate, under every melon in dark.
NIGHT = 228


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


def sea(l, c, h, against, step=-0.01):
    """The sea at that hour: as deep as it needs to be for what lies on it
    (the input, the grass) to stand out 3.2:1."""
    color, _ = fit(l, c, h, against, BOUNDARY, step)
    return color


def light(paper, accent, chroma, spark, spark_chroma, leaf):
    t = {}
    t["paper"] = oklch(0.978, 0.012, paper)
    t["paper2"] = oklch(0.942, 0.022, paper)
    t["ink"] = oklch(0.28, 0.035, NIGHT)
    t["ink2"], _ = fit(0.5, 0.035, NIGHT, [t["paper"], t["paper2"]], TEXT + 0.2, -0.01)
    t["hint"] = t["ink2"]
    white = (255, 255, 255)
    t["accent"], l = fit(0.64, chroma, accent, [white], TEXT, -0.01)
    t["onaccent"] = white
    t["accentcast"] = oklch(l - 0.15, chroma * 0.8, accent)
    t["loop"] = oklch(0.86, spark_chroma, spark)
    t["loopink"], _ = fit(0.38, 0.08, spark, [t["loop"]], TEXT + 1.0, -0.01)
    t["moss"] = oklch(0.76, 0.12, leaf)
    t["moss2"] = oklch(0.66, 0.11, leaf + 8)
    t["onmoss"] = t["ink"]
    t["field"] = t["paper"]
    # The sea by day, deep enough for the input and the grass on it.
    t["soil"] = sea(0.46, 0.075, 218, [t["field"], t["moss"]])
    t["soilcast"] = oklch(0.27, 0.05, 225)
    # The decor's gulls by day; the input's rim is the dark's only.
    t["rim"] = oklch(0.52, 0.03, NIGHT)
    t["cast"] = oklch(0.83, 0.035, paper)
    # The sea's foam, and what drifts on the sky.
    t["bubble"] = oklch(0.975, 0.018, 95)
    t["error"] = error(t["paper"], True)
    # A retro sunset's three flat stripes per hour, top to bottom.
    t["sky"] = [
        [oklch(0.38, 0.06, 278), oklch(0.335, 0.055, 270), oklch(0.29, 0.05, 258)],
        [oklch(0.925, 0.04, 318), oklch(0.905, 0.05, 40), oklch(0.89, 0.06, 78)],
        [oklch(0.94, 0.035, 228), oklch(0.925, 0.04, 210), oklch(0.91, 0.04, paper + 8)],
        [oklch(0.915, 0.08, 88), oklch(0.875, 0.09, 62), oklch(0.84, 0.085, 38)],
    ]
    night = sea(0.255, 0.05, 250, [t["field"], t["moss"]])
    dawn = sea(0.46, 0.07, 285, [t["field"], t["moss"]])
    dusk = sea(0.46, 0.08, 345, [t["field"], t["moss"]])
    t["phased"] = [
        (night, oklch(0.17, 0.035, 250), night),
        (dawn, oklch(0.27, 0.05, 285), t["cast"]),
        (t["soil"], t["soilcast"], t["cast"]),
        (dusk, oklch(0.27, 0.06, 345), oklch(0.76, 0.06, 45)),
    ]
    return t


def dark(paper, accent, chroma, spark, spark_chroma, leaf):
    t = {}
    # A night swim: a deep slate, the melon's colour in its accent only.
    t["paper"] = oklch(0.26, 0.022, NIGHT)
    t["paper2"] = oklch(0.31, 0.026, NIGHT)
    t["ink"] = oklch(0.955, 0.014, paper)
    t["ink2"], _ = fit(0.78, 0.024, NIGHT, [t["paper"], t["paper2"]], TEXT + 0.2, 0.01)
    t["hint"] = oklch(0.85, 0.02, NIGHT)
    t["accent"] = oklch(0.78, chroma * 0.8, accent)
    t["onaccent"], _ = fit(0.22, 0.04, accent, [t["accent"]], TEXT + 1.0, -0.01)
    t["accentcast"] = oklch(0.48, chroma * 0.8, accent)
    t["loop"] = oklch(0.86, spark_chroma * 0.9, spark)
    t["loopink"], _ = fit(0.36, 0.08, spark, [t["loop"]], TEXT + 1.0, -0.01)
    t["moss"] = oklch(0.64, 0.11, leaf)
    t["moss2"] = oklch(0.55, 0.10, leaf + 8)
    t["onmoss"], _ = fit(0.22, 0.04, leaf, [t["moss"]], TEXT, -0.01)
    t["soil"] = oklch(0.2, 0.04, 235)
    t["soilcast"] = oklch(0.14, 0.03, 240)
    t["field"] = oklch(0.355, 0.026, NIGHT)
    # The input's rim, and the decor's gulls.
    t["rim"] = oklch(0.64, 0.03, NIGHT)
    t["cast"] = oklch(0.155, 0.018, NIGHT)
    # The foam by night: moonlit, not a line of light.
    t["bubble"] = oklch(0.66, 0.035, 215)
    t["error"] = error(t["paper"], False)
    t["sky"] = [
        [oklch(0.235, 0.045, 275), oklch(0.21, 0.04, 268), oklch(0.185, 0.035, 258)],
        [oklch(0.33, 0.05, 318), oklch(0.31, 0.055, 15), oklch(0.29, 0.05, 50)],
        [oklch(0.33, 0.045, 232), oklch(0.31, 0.045, 215), oklch(0.29, 0.04, 200)],
        [oklch(0.345, 0.06, 70), oklch(0.315, 0.065, 45), oklch(0.285, 0.06, 20)],
    ]
    t["phased"] = [
        (oklch(0.15, 0.035, 255), oklch(0.10, 0.025, 255), t["cast"]),
        (oklch(0.2, 0.045, 290), oklch(0.14, 0.035, 290), t["cast"]),
        (t["soil"], t["soilcast"], t["cast"]),
        (oklch(0.2, 0.05, 340), oklch(0.14, 0.04, 340), t["cast"]),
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
        "// Generated by scripts/melow-tokens.py: run it again rather than",
        "// editing a value by hand.",
        "",
        "//! The melow's habitat palette: its four themes, one per melon, each in",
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
    out.append("/// Honeydew (the default), Watermelon, Cantaloupe and Canary, in the")
    out.append("/// order of the melow's colour variants (`creature::kind::MELOW`).")
    out.append("pub const MELOW_THEMES: [ThemeTokens; 4] = [")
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
