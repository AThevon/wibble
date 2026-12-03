#!/usr/bin/env python3
"""Writes src/ui/design/habitat/caillou_tokens.rs: the caillou's four themes.

    scripts/caillou-tokens.py > src/ui/design/habitat/caillou_tokens.rs

The caillou's palette is made here from a few choices per stone, in OKLCH
(lightness, chroma, hue): the hue of its stone (the pale papers, the
riverbed's slate), the hue of its crystals (the accent, the text's tint,
the decor's crystals and flecks) and the hue of the spark that answers
them (`loop`: the focus ring, a hot counter). Each colour that carries
text is then moved in lightness, a step at a time, until it reads on
what it sits on (4.6:1 for text, 3:1 for a boundary), and every ratio the
tests check is measured and written beside the table, as for the jelly
(scripts/design-tokens.py).

The sky is a cave's wall: three flat strata per hour, cool and deep at
night, rose sand at dawn, the stone tinted by its crystals by day, ochre
at dusk. The ground is the riverbed.
"""

import colorsys
import math

# name, stone hue, crystal hue, crystal chroma, spark hue
THEMES = [
    ("Amethyst", 62, 305, 0.155, 95),
    ("Citrine", 78, 62, 0.135, 170),
    ("Aquamarine", 235, 192, 0.095, 45),
    ("Rose quartz", 32, 355, 0.135, 160),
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


def error(paper, light):
    lightness = 48 if light else 68
    step = -1 if light else 1
    color = hsl(8, 70 if light else 80, lightness)
    while contrast(color, paper) < TARGET_ERROR and 10 < lightness < 95:
        lightness += step
        color = hsl(8, 70 if light else 80, lightness)
    return color


TARGET_ERROR = 4.6


def light(stone, crystal, chroma, spark):
    t = {}
    t["paper"] = oklch(0.975, 0.007, stone)
    t["paper2"] = oklch(0.932, 0.013, stone)
    t["ink"] = oklch(0.27, 0.035, crystal)
    t["ink2"], _ = fit(0.48, 0.032, crystal, [t["paper"], t["paper2"]], TEXT + 0.2, -0.01)
    t["hint"] = t["ink2"]
    white = (255, 255, 255)
    t["accent"], l = fit(0.56, chroma, crystal, [white], TEXT, -0.01)
    t["onaccent"] = white
    t["accentcast"] = oklch(l - 0.17, chroma * 0.8, crystal)
    t["loop"] = oklch(0.86, 0.13, spark)
    t["loopink"], _ = fit(0.36, 0.08, spark, [t["loop"]], TEXT + 1.0, -0.01)
    t["moss"] = oklch(0.75, 0.075, 135)
    t["moss2"] = oklch(0.69, 0.085, 128)
    t["onmoss"] = t["ink"]
    t["soil"] = oklch(0.37, 0.024, crystal)
    t["soilcast"] = oklch(0.25, 0.02, crystal)
    t["field"] = t["paper"]
    # Unused by a view in light: the pebbles of the decor wear it.
    t["rim"] = oklch(0.74, 0.02, stone)
    t["cast"] = oklch(0.77, 0.018, stone)
    t["bubble"] = oklch(0.74, chroma * 0.75, crystal)
    t["error"] = error(t["paper"], True)
    t["sky"] = [
        [oklch(l, 0.04, crystal) for l in (0.38, 0.34, 0.30)],
        [oklch(l, 0.035, 22) for l in (0.925, 0.885, 0.845)],
        [oklch(l, 0.03, crystal) for l in (0.935, 0.898, 0.86)],
        [oklch(l, 0.042, 72) for l in (0.925, 0.885, 0.845)],
    ]
    night = oklch(0.23, 0.02, crystal)
    t["phased"] = [
        (night, oklch(0.16, 0.015, crystal), night),
        (t["soil"], t["soilcast"], t["cast"]),
        (t["soil"], t["soilcast"], t["cast"]),
        (t["soil"], t["soilcast"], t["cast"]),
    ]
    return t


def dark(stone, crystal, chroma, spark):
    t = {}
    # A graphite stone, faintly tinted by its crystals, so it sits with
    # the cave's dark wall rather than against it.
    t["paper"] = oklch(0.255, 0.011, crystal)
    t["paper2"] = oklch(0.30, 0.013, crystal)
    t["ink"] = oklch(0.945, 0.012, crystal)
    t["ink2"], _ = fit(0.77, 0.022, crystal, [t["paper"], t["paper2"]], TEXT + 0.2, 0.01)
    t["hint"] = oklch(0.84, 0.016, crystal)
    t["accent"] = oklch(0.75, chroma * 0.75, crystal)
    t["onaccent"], _ = fit(0.22, 0.03, crystal, [t["accent"]], TEXT + 1.0, -0.01)
    t["accentcast"] = oklch(0.47, chroma * 0.8, crystal)
    t["loop"] = oklch(0.87, 0.12, spark)
    t["loopink"], _ = fit(0.36, 0.08, spark, [t["loop"]], TEXT + 1.0, -0.01)
    t["moss"] = oklch(0.63, 0.085, 135)
    t["moss2"] = oklch(0.57, 0.08, 128)
    t["onmoss"], _ = fit(0.22, 0.04, 135, [t["moss"]], TEXT, -0.01)
    t["soil"] = oklch(0.175, 0.014, crystal)
    t["soilcast"] = oklch(0.125, 0.01, crystal)
    t["field"] = oklch(0.345, 0.016, crystal)
    # The input's rim, and the pebbles of the decor.
    t["rim"] = oklch(0.6, 0.02, stone)
    t["cast"] = oklch(0.145, 0.01, stone)
    t["bubble"] = oklch(0.87, chroma * 0.45, crystal)
    t["error"] = error(t["paper"], False)
    t["sky"] = [
        [oklch(l, 0.02, crystal) for l in (0.215, 0.195, 0.175)],
        [oklch(l, 0.05, 22) for l in (0.33, 0.295, 0.26)],
        [oklch(l, 0.045, crystal) for l in (0.315, 0.285, 0.255)],
        [oklch(l, 0.05, 66) for l in (0.33, 0.295, 0.26)],
    ]
    night = oklch(0.275, 0.018, crystal)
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
        "// Generated by scripts/caillou-tokens.py: run it again rather than",
        "// editing a value by hand.",
        "",
        "//! The caillou's habitat palette: its four themes, one per stone, each",
        "//! in light and dark, with the contrast ratios the generator measured.",
        "",
        "use crate::ui::design::color::Rgb;",
        "use crate::ui::design::palette::{Phased, ThemeTokens, Tokens};",
        "",
    ]
    measured = []
    for name, stone, crystal, chroma, spark in THEMES:
        for mode, make in (("light", light), ("dark", dark)):
            t = make(stone, crystal, chroma, spark)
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
    out.append("/// Amethyst (the default), Citrine, Aquamarine and Rose quartz, in the")
    out.append("/// order of the caillou's colour variants (`creature::kind::CAILLOU`).")
    out.append("pub const CAILLOU_THEMES: [ThemeTokens; 4] = [")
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
