"""Caillou constants (single source for every caillou_* module).

Caillou is a living pebble-geode: a smooth rounded stone shell, warm grey with faint speckles, a geode
opening on its top, tilted toward the viewer, full of faceted crystals, little arms and legs, a face like the jelly's.
Units are Blender meters, Z up, the creature faces -Y, its left is +X (bones _L), the origin on the
ground between its feet. The shell is rigid: the life is in tilts, rolls, limbs, face and crystals.
"""

import math

# ---------------------------------------------------------------- shell (an analytic superellipsoid)
ZC = 0.385                     # shell centre height (and the cog bone's head)
SHELL_A = 0.335                # half width (x)
SHELL_B = 0.245                # half depth (y): a pebble, flatter front to back
SHELL_C_TOP, SHELL_C_BOT = 0.290, 0.270
SHELL_N = 2.25                 # superellipse exponent: rounder than a box, fuller than an egg
BOTTOM_WIDEN = 0.045           # the lower half a little wider: it sits heavy
NU, NV = 192, 96               # theta (around +X) x phi (from +X to -X); poles hidden under the arms
U_SEAM_DEG = 270.0             # theta seam at the bottom (-Z)

# the geode: a bowl cut in the top, its axis leaning toward the viewer, so the desktop's camera (in front,
# pitched 6 degrees down) looks into it: the cracked rim and the lit bowl wall show behind the crystals,
# which still stand up over the head (they grow along CRYSTAL_UP, not the bowl's axis)
GEODE_TILT_DEG = -20.0
GEODE_AXIS = (0.0, math.sin(math.radians(GEODE_TILT_DEG)), math.cos(math.radians(GEODE_TILT_DEG)))
CRYSTAL_TILT_DEG = 4.0
CRYSTAL_UP = (0.0, math.sin(math.radians(CRYSTAL_TILT_DEG)), math.cos(math.radians(CRYSTAL_TILT_DEG)))
GEODE_ALPHA_DEG = 31.0         # half angle of the opening, seen from the shell centre
GEODE_DEPTH = 0.085            # bowl depth at its centre
GEODE_LIP = 0.007              # the rounded lip standing proud of the shell round the opening
RIM_BAND_DEG = (25.5, 34.0)    # the agate band (mask R), inside and outside the cut

# ---------------------------------------------------------------- face (front, upper middle)
EYE_W, EYE_H, EYE_D = 0.108, 0.128, 0.036
EYE_PROTRUDE = 0.010
EYE_X, EYE_Z = 0.104, 0.455
MOUTH_Z = 0.372
MOUTH_W = 0.058
CHEEK_X, CHEEK_Z, CHEEK_W, CHEEK_H = 0.172, 0.392, 0.064, 0.038
SPECKLE_COUNT = 120
SPECKLE_D = (0.006, 0.014)

# ---------------------------------------------------------------- limbs
ARM_ROOT = (0.316, -0.015, 0.318)
ARM_DOWN_DEG, ARM_FWD_DEG = 38.0, 8.0
ARM_LEN = 0.060                # root to wrist (the arm bone)
HAND_C = 0.104                 # root to the mitten's centre along the arm
ARM_R0, ARM_R1, HAND_R = 0.035, 0.033, 0.042
HIP = (0.120, -0.010, 0.195)
ANKLE = (0.122, -0.014, 0.062)
LEG_R = 0.041
FOOT_C = (0.126, -0.026, 0.036)
FOOT_R = (0.056, 0.068, 0.037)
FOOT_SOLE_Z = 0.003

# ---------------------------------------------------------------- crystals
# (bone, ox, oy, radius, length, tip, tilt deg, tilt azimuth deg, spin deg) in the geode frame:
# ox along +X (creature left), oy along the bowl's back axis, azimuth 0 = +X, 90 = back, 270 = front
CRYSTALS = [
    ("crystal_mid", 0.000, 0.000, 0.046, 0.200, 0.055, 6.0, 270.0, 10.0),
    ("crystal_mid", -0.016, -0.056, 0.030, 0.125, 0.036, 16.0, 258.0, 40.0),
    ("crystal_L", 0.060, 0.006, 0.037, 0.160, 0.044, 24.0, 0.0, 25.0),
    ("crystal_R", -0.062, 0.010, 0.035, 0.148, 0.042, 26.0, 180.0, 5.0),
    ("crystal_L", 0.104, -0.020, 0.025, 0.094, 0.030, 44.0, 350.0, 15.0),
    ("crystal_R", -0.105, -0.016, 0.024, 0.088, 0.029, 46.0, 192.0, 30.0),
    ("crystal_back", 0.022, 0.066, 0.032, 0.135, 0.040, 22.0, 82.0, 0.0),
    ("crystal_back", -0.044, 0.060, 0.026, 0.104, 0.033, 30.0, 122.0, 20.0),
    ("crystal_L", 0.064, -0.068, 0.019, 0.060, 0.022, 30.0, 318.0, 0.0),
    ("crystal_R", -0.058, -0.072, 0.018, 0.056, 0.021, 32.0, 222.0, 10.0),
    ("crystal_back", 0.084, 0.056, 0.019, 0.064, 0.024, 42.0, 40.0, 0.0),
    ("crystal_back", -0.088, 0.050, 0.018, 0.060, 0.022, 44.0, 140.0, 0.0),
]
CRYSTAL_SINK = 0.022           # each crystal's foot sunk into the bowl floor
CRYSTAL_BONES = ["crystal_mid", "crystal_L", "crystal_R", "crystal_back"]
# bristle = 1: the clusters splay open and stand taller (world-axis degrees, along-bone stretch);
# bristle = -1 folds them in (roll, sleep, hiding). Clips and the runtime use the same numbers.
BRISTLE = {
    "crystal_mid": {"rot": (0.0, 0.0, 0.0), "lscale": 1.16, "loc_along_axis": 0.012},
    "crystal_L": {"rot": (0.0, 16.0, 0.0), "lscale": 1.12, "loc_along_axis": 0.006},
    "crystal_R": {"rot": (0.0, -16.0, 0.0), "lscale": 1.12, "loc_along_axis": 0.006},
    "crystal_back": {"rot": (-14.0, 0.0, 0.0), "lscale": 1.10, "loc_along_axis": 0.004},
}
FOLD = {
    "crystal_mid": {"rot": (0.0, 0.0, 0.0), "lscale": 0.88, "loc_along_axis": -0.016},
    "crystal_L": {"rot": (0.0, -9.0, 0.0), "lscale": 0.90, "loc_along_axis": -0.010},
    "crystal_R": {"rot": (0.0, 9.0, 0.0), "lscale": 0.90, "loc_along_axis": -0.010},
    "crystal_back": {"rot": (8.0, 0.0, 0.0), "lscale": 0.92, "loc_along_axis": -0.008},
}

# ---------------------------------------------------------------- materials and objects
MATERIALS = ["M_body", "M_crystal", "M_feet", "M_eye_L", "M_eye_R"]
OBJECTS = ["caillou_body", "caillou_crystals", "caillou_eye_L", "caillou_eye_R", "caillou_arms",
           "caillou_legs", "caillou_pebble"]

# ---------------------------------------------------------------- palette and variants
VARIANT_SLOTS = ["stone", "speckle", "rim", "cavity", "crystal", "crystal_glow", "cheek", "limbs", "iris"]
VARIANTS = {
    # id: (English name, French name, slot colours in VARIANT_SLOTS order)
    "amethyst": ("Amethyst", "Améthyste",
                 ["#A59C94", "#6F665F", "#EEE6F4", "#47305F", "#9A6AD8", "#D9BCFF", "#F2899C", "#807163",
                  "#7A5CC6"]),
    "citrine": ("Citrine", "Citrine",
                ["#C9B899", "#8F7C5D", "#FFF4DC", "#6A4718", "#F2A63A", "#FFE08C", "#F0897A", "#A18C66",
                 "#C07A2A"]),
    "aquamarine": ("Aquamarine", "Aigue-marine",
                   ["#8E9BA5", "#5C6873", "#E2F4F3", "#1C4C54", "#4CC0BC", "#A9F6EE", "#F0919F", "#5F7281",
                    "#2E8E94"]),
    "rose_quartz": ("Rose quartz", "Quartz rose",
                    ["#DAD1CB", "#A79B95", "#FFF0F4", "#7B3D53", "#F1A2BE", "#FFD8E6", "#F27C95", "#AB998E",
                     "#C65E7E"]),
}
DEFAULT_VARIANT = "amethyst"
PALETTE = {slot: VARIANTS[DEFAULT_VARIANT][2][i] for i, slot in enumerate(VARIANT_SLOTS)}
FIXED_COLORS = {"pupil": "#1C1726", "sclera": "#FFF8EF", "mouth_interior": "#55263C", "shadow": "#1E1A22",
                "dust": "#CFC4B8"}


def hex_to_srgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) / 255.0 for i in (0, 2, 4))


def srgb_to_linear(c):
    return tuple(x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c)


def hex_lin(h, a=1.0):
    return srgb_to_linear(hex_to_srgb(h)) + (a,)


# ---------------------------------------------------------------- analytic shell (pure math)
def _smoothstep(a, b, x):
    t = min(1.0, max(0.0, (x - a) / (b - a)))
    return t * t * (3.0 - 2.0 * t)


def shell_radius(d):
    """Distance from the shell centre (0, 0, ZC) to the plain shell (no geode) along unit direction d."""
    dx, dy, dz = d
    c = SHELL_C_BOT + (SHELL_C_TOP - SHELL_C_BOT) * _smoothstep(-0.3, 0.3, dz)
    w = 1.0 + BOTTOM_WIDEN * (1.0 - _smoothstep(-0.6, 0.4, dz))
    n = SHELL_N
    s = abs(dx / (SHELL_A * w)) ** n + abs(dy / (SHELL_B * w)) ** n + abs(dz / c) ** n
    return 1.0 / s ** (1.0 / n)


def shell_point(d):
    r = shell_radius(d)
    return (d[0] * r, d[1] * r, ZC + d[2] * r)


def front_point(x, z):
    """The plain shell's front surface point at (x, z), by bisection along -Y."""
    lo, hi = 0.0, 0.6
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        p = (x, -mid, z - ZC)
        L = math.sqrt(p[0] ** 2 + p[1] ** 2 + p[2] ** 2)
        inside = L < shell_radius((p[0] / L, p[1] / L, p[2] / L))
        lo, hi = (mid, hi) if inside else (lo, mid)
    return (x, -0.5 * (lo + hi), z)


def side_point(z, sx=1.0):
    lo, hi = 0.0, 0.6
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        p = (sx * mid, 0.0, z - ZC)
        L = math.sqrt(p[0] ** 2 + p[2] ** 2)
        inside = L < shell_radius((p[0] / L, 0.0, p[2] / L))
        lo, hi = (mid, hi) if inside else (lo, mid)
    return sx * 0.5 * (lo + hi)


def arm_dir(sx):
    a, b = math.radians(ARM_DOWN_DEG), math.radians(ARM_FWD_DEG)
    return (sx * math.cos(a) * math.cos(b), -math.cos(a) * math.sin(b), -math.sin(a))


def _add(p, d, k):
    return tuple(p[i] + d[i] * k for i in range(3))


def _norm(v):
    L = math.sqrt(sum(x * x for x in v))
    return tuple(x / L for x in v)


def _cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def _dot(a, b):
    return sum(a[i] * b[i] for i in range(3))


def geode_k(d):
    """Angle between d and the geode axis, as a fraction of the opening's half angle."""
    c = max(-1.0, min(1.0, _dot(d, GEODE_AXIS)))
    return math.degrees(math.acos(c)) / GEODE_ALPHA_DEG


def geode_offset(k):
    """Radial change of the shell at geode fraction k: the bowl inside, the lip round the cut."""
    depth = GEODE_DEPTH * max(0.0, 1.0 - k * k) ** 0.6 if k < 1.0 else 0.0
    lip = GEODE_LIP * math.exp(-((k - 1.0) / 0.09) ** 2)
    return lip - depth


def surface_radius(d):
    return shell_radius(d) + geode_offset(geode_k(d))


def ray_hit(origin, direction, t_max=1.0):
    """First point where the ray from outside the shell meets it (bisection on the inside test)."""
    def inside(t):
        p = (origin[0] + direction[0] * t, origin[1] + direction[1] * t, origin[2] + direction[2] * t - ZC)
        L = math.sqrt(_dot(p, p))
        return L < 1e-9 or L < surface_radius((p[0] / L, p[1] / L, p[2] / L))
    n = 400
    prev = 0.0
    for i in range(1, n + 1):
        t = t_max * i / n
        if inside(t):
            lo, hi = prev, t
            for _ in range(50):
                mid = 0.5 * (lo + hi)
                lo, hi = (lo, mid) if inside(mid) else (mid, hi)
            t = 0.5 * (lo + hi)
            return tuple(origin[j] + direction[j] * t for j in range(3))
        prev = t
    raise ValueError("ray missed the shell")


GEODE_E_X = (1.0, 0.0, 0.0)
GEODE_E_BACK = _norm(_cross(GEODE_AXIS, GEODE_E_X))     # in the bowl's plane, toward the back
CRYSTAL_E_BACK = _norm(_cross(CRYSTAL_UP, GEODE_E_X))   # the crystals' frame: their azimuth 90 is back


def geode_floor():
    r = surface_radius(GEODE_AXIS)
    return (0.0, GEODE_AXIS[1] * r, ZC + GEODE_AXIS[2] * r)


GEODE_FLOOR = geode_floor()


def _rot_about(v, axis, ang):
    """Rodrigues rotation of v about a unit axis."""
    c, s = math.cos(ang), math.sin(ang)
    cr = _cross(axis, v)
    d = _dot(axis, v)
    return tuple(v[i] * c + cr[i] * s + axis[i] * d * (1 - c) for i in range(3))


def crystal_geometry():
    """Each crystal grown from the bowl: (bone, base, axis, side, radius, length, tip)."""
    out = []
    for bone, ox, oy, rad, length, tip, tilt, az, spin in CRYSTALS:
        above = tuple(GEODE_FLOOR[i] + ox * GEODE_E_X[i] + oy * GEODE_E_BACK[i] + 0.4 * GEODE_AXIS[i]
                      for i in range(3))
        hit = ray_hit(above, tuple(-g for g in GEODE_AXIS), 0.8)
        lean = tuple(math.cos(math.radians(az)) * GEODE_E_X[i] + math.sin(math.radians(az)) * CRYSTAL_E_BACK[i]
                     for i in range(3))
        hinge = _norm(_cross(CRYSTAL_UP, lean))
        axis = _norm(_rot_about(CRYSTAL_UP, hinge, math.radians(tilt)))
        side0 = _norm(_cross(axis, (0.0, -1.0, 0.0)) if abs(axis[1]) < 0.9 else _cross(axis, (1.0, 0.0, 0.0)))
        side = _norm(_rot_about(side0, axis, math.radians(spin)))
        base = tuple(hit[i] - axis[i] * CRYSTAL_SINK for i in range(3))
        out.append((bone, base, axis, side, rad, length, tip))
    return out


CRYSTAL_GEOM = crystal_geometry()


def _cluster(bone):
    parts = [g for g in CRYSTAL_GEOM if g[0] == bone]
    head = tuple(sum(g[1][i] for g in parts) / len(parts) for i in range(3))
    axis = _norm(tuple(sum(g[2][i] * g[5] for g in parts) for i in range(3)))
    length = max(g[5] for g in parts)
    return head, _add(head, axis, 0.7 * length), axis


CLUSTERS = {b: _cluster(b) for b in CRYSTAL_BONES}
_mid = [g for g in CRYSTAL_GEOM if g[0] == "crystal_mid"][0]
CRYSTAL_TIP = _add(_mid[1], _mid[2], _mid[5] + _mid[6])    # the tallest crystal's point
CRYSTAL_TOP_Z = max(_add(g[1], g[2], g[5] + g[6])[2] for g in CRYSTAL_GEOM)
TOTAL_HEIGHT = CRYSTAL_TOP_Z
_mouth = front_point(0.0, MOUTH_Z)
CLING_X = side_point(0.360)


def _arm_point(sx, k):
    root = (sx * ARM_ROOT[0], ARM_ROOT[1], ARM_ROOT[2])
    return _add(root, arm_dir(sx), k)


def _r(v, n=4):
    return tuple(round(x, n) for x in v)


# ---------------------------------------------------------------- the pebble
# A little pebble it juggles (idle_juggle): kept inside the shell, out of sight, by every other clip; the
# juggle brings it out from behind its back and loses it there again.
PEBBLE_REST = (0.0, 0.0, 0.25)
PEBBLE_R = (0.056, 0.049, 0.043)   # big enough to read on the desktop, small enough to hide in the shell

# ---------------------------------------------------------------- rig
# name, parent, head, tail, deform. Positions rounded to 0.1 mm so the meta and the tests read clean.
_G = GEODE_FLOOR
_GA = CRYSTAL_UP
BONES = [
    ("root", None, (0, 0, 0), (0, 0, 0.10), False),
    ("cog", "root", (0, 0, ZC), (0, 0, ZC + 0.10), True),
    ("geode", "cog", _r(_G), _r(_add(_G, _GA, 0.08)), True),
    ("crystal_mid", "geode", _r(CLUSTERS["crystal_mid"][0]), _r(CLUSTERS["crystal_mid"][1]), True),
    ("crystal_L", "geode", _r(CLUSTERS["crystal_L"][0]), _r(CLUSTERS["crystal_L"][1]), True),
    ("crystal_R", "geode", _r(CLUSTERS["crystal_R"][0]), _r(CLUSTERS["crystal_R"][1]), True),
    ("crystal_back", "geode", _r(CLUSTERS["crystal_back"][0]), _r(CLUSTERS["crystal_back"][1]), True),
    ("eye_L", "cog", (EYE_X, -0.20, EYE_Z), (EYE_X, -0.25, EYE_Z), True),
    ("eye_R", "cog", (-EYE_X, -0.20, EYE_Z), (-EYE_X, -0.25, EYE_Z), True),
    ("arm_L_01", "cog", _r(_arm_point(1.0, 0.0)), _r(_arm_point(1.0, ARM_LEN)), True),
    ("hand_L", "arm_L_01", _r(_arm_point(1.0, ARM_LEN)), _r(_arm_point(1.0, HAND_C + HAND_R)), True),
    ("arm_R_01", "cog", _r(_arm_point(-1.0, 0.0)), _r(_arm_point(-1.0, ARM_LEN)), True),
    ("hand_R", "arm_R_01", _r(_arm_point(-1.0, ARM_LEN)), _r(_arm_point(-1.0, HAND_C + HAND_R)), True),
    ("leg_L", "cog", HIP, ANKLE, True),
    ("foot_L", "leg_L", ANKLE, (ANKLE[0] + 0.003, -0.078, 0.030), True),
    ("leg_R", "cog", (-HIP[0], HIP[1], HIP[2]), (-ANKLE[0], ANKLE[1], ANKLE[2]), True),
    ("foot_R", "leg_R", (-ANKLE[0], ANKLE[1], ANKLE[2]), (-ANKLE[0] - 0.003, -0.078, 0.030), True),
    ("pebble", "cog", PEBBLE_REST, (PEBBLE_REST[0], PEBBLE_REST[1], PEBBLE_REST[2] + 0.05), True),
    ("ctrl_gaze", "root", (0.6, 0, 0.90), (0.6, 0, 0.95), False),
    ("ctrl_lid_L", "root", (0.6, 0, 0.80), (0.6, 0, 0.85), False),
    ("ctrl_lid_R", "root", (0.7, 0, 0.80), (0.7, 0, 0.85), False),
    ("ctrl_mouth", "root", (0.6, 0, 0.70), (0.6, 0, 0.75), False),
    ("ctrl_fx", "root", (0.6, 0, 0.60), (0.6, 0, 0.65), False),
    ("ctrl_geode", "root", (0.6, 0, 0.50), (0.6, 0, 0.55), False),
]
BONE_NAMES = [b[0] for b in BONES]
CONNECTED = set()
CTRL_BONES = [b for b in BONE_NAMES if b.startswith("ctrl_")]
SIM_OWNED = []

# name, parent bone, world rest position, contact normal (socket +Y) or None
SOCKETS = [
    ("socket_mouth", "cog", (0.0, round(_mouth[1], 4), MOUTH_Z), None),
    ("socket_hand_L", "hand_L", _r(_arm_point(1.0, HAND_C + HAND_R)), None),
    ("socket_hand_R", "hand_R", _r(_arm_point(-1.0, HAND_C + HAND_R)), None),
    ("socket_grab", "cog", (0.0, 0.0, 0.600), None),
    ("socket_cling_L", "cog", (round(CLING_X, 4), 0.0, 0.360), (1, 0, 0)),
    ("socket_cling_R", "cog", (-round(CLING_X, 4), 0.0, 0.360), (-1, 0, 0)),
    ("socket_cling_top", "crystal_mid", _r(CRYSTAL_TIP), (0, 0, 1)),
    ("socket_bubble", "geode", _r(_add(_G, _GA, 0.10)), None),
    ("socket_chat", "cog", (0.0, 0.0, 0.900), None),
    # its own play (caillou_clips_toys.py): a mitten's centre, where it holds a pebble or a crystal shard
    ("socket_palm_L", "hand_L", _r(_arm_point(1.0, HAND_C)), None),
    ("socket_palm_R", "hand_R", _r(_arm_point(-1.0, HAND_C)), None),
]

CTRL_SEMANTICS = {
    "ctrl_gaze": {"x": "gaze x -1..1 (+ = creature left / screen right)", "y": "gaze y -1..1 (+ = up)",
                  "z": "wet look 0..1",
                  "scale_x": "pupil size multiplier (as the jelly's)"},
    "ctrl_lid_L": {"x": "upper lid 0..1 (0 open)", "y": "lower lid 0..1",
                   "z": "eye shape enum (0 open,1 happy,2 closed,3 dizzy,4 wide,5 sparkle)",
                   "rotation": "lid tilt about glTF local +Z, radians, + = counter-clockwise seen by the viewer"},
    "ctrl_lid_R": {"x": "upper lid 0..1", "y": "lower lid 0..1", "z": "eye shape enum",
                   "rotation": "lid tilt, same convention"},
    "ctrl_mouth": {"x": "shape enum (0 smile,1 o,2 wobbly,3 open smile,4 yawn,5 chew,6 flat,7 pout)",
                   "y": "openness 0..1", "z": "width and curve -1..1 (as the jelly's, MOUTH_W is Caillou's)"},
    "ctrl_fx": {"x": "blush 0..1 (mask G, the cheeks)",
                "y": "crystal light 0..1 (the jelly's freckle channel: what lights the jelly's freckles lights "
                     "Caillou's crystals); values >= 1 are a chase over the crystal ids, fract = phase",
                "z": "inner light 0..1: the geode's bowl glowing from inside (mask A)"},
    "ctrl_geode": {"x": "bristle -1..1: 1 the crystals splay open and stand taller, -1 folded in (the clips bake "
                        "the same pose into the crystal_* bones; see crystals.bristle)",
                   "y": "flicker 0..1: how much the crystal light jitters (panic)",
                   "z": "crystal mode enum (0 calm,1 twinkle,2 flicker,3 breathe,4 flash,5 dim)"},
}
ENUM_CHANNELS = {("ctrl_lid_L", 2), ("ctrl_lid_R", 2), ("ctrl_mouth", 0), ("ctrl_geode", 2)}
CRYSTAL_MODES = ["calm", "twinkle", "flicker", "breathe", "flash", "dim"]

FPS = 30
ROLL_RADIUS = 0.30
FOOTPRINT = {
    "body_box": {"width": 0.70, "height": 0.68, "z_min": 0.0, "z_max": 0.68},
    "crystal_box": {"width": 0.30, "height": 0.12, "z_min": 0.64, "z_max": 0.77},
    "arms_band": {"width": 0.82, "z_min": 0.16, "z_max": 0.36},
    "window": {"width": 1.2, "height": 1.2, "note": "room for the arms, a tumble and the crystals"},
    "ground_z": 0.0, "roll_radius": ROLL_RADIUS,
}
