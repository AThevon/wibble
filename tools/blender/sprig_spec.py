"""Sprig constants (single source for every sprig_* module).

Sprig is a little potted plant that walks: a round-bellied clay pot that is its head and body at once, a sweet
simple face on the pot's front, little stubby arms on the pot's sides and little legs under it; out of the pot's
soil a few big round leaves and a closed flower bud on a stem (its hair: they lag and bounce). It turns toward
the light, basks, blooms when a task is done, droops when ignored and perks up when watered. Units are Blender
meters, Z up, the creature faces -Y, its left is +X (bones _L), the origin on the ground between its feet.

The pot is clay: stiffer than the jelly's gummy body, a soft squash and stretch only; its upper half (the rim,
the soil and the plant) rides the crown bone over its middle so it tilts and leans as one pot.
"""

import math

import numpy as np

# ---------------------------------------------------------------- the pot: a surface of revolution round +Z
# its profile (r, z) from the middle of its bottom, out and up the belly, over the rolled rim and down the inside
# wall to under the soil, then in to the axis (a closed outline: the pot is a closed shell under its soil)
POT_CTRL = [
    (0.000, 0.100), (0.080, 0.099), (0.140, 0.100), (0.172, 0.106), (0.205, 0.124), (0.243, 0.160),
    (0.272, 0.212), (0.286, 0.270), (0.283, 0.328), (0.267, 0.384), (0.243, 0.428), (0.228, 0.456),
    (0.232, 0.474), (0.252, 0.488), (0.262, 0.505), (0.256, 0.523), (0.240, 0.532), (0.222, 0.528),
    (0.212, 0.515), (0.208, 0.500), (0.205, 0.488), (0.120, 0.486), (0.000, 0.486),
]
RIM_Z = (0.462, 0.534)        # the rolled rim, outside and in
SOIL_Z = 0.506                # the soil's level at its edge (it is crowned a little toward the middle)
SOIL_R = 0.211                # the soil's disc, a hair into the inside wall
SOIL_CROWN = 0.010
NU = 160                      # segments round the pot
NV = 140                      # samples along its profile
U_SEAM_DEG = 90.0             # the seam down its back (+Y)
CENTER = (0.0, 0.0, 0.300)
BODY_BOTTOM = 0.099
BODY_TOP = 0.534
BELLY_R = 0.286
BELLY_Z = 0.270

# ---------------------------------------------------------------- face (the pot's front belly)
EYE_W, EYE_H, EYE_D = 0.074, 0.084, 0.024
EYE_PROTRUDE = 0.005
EYE_X, EYE_Z = 0.086, 0.326
MOUTH_Z = 0.252
MOUTH_W = 0.068
CHEEK_X, CHEEK_Z, CHEEK_W, CHEEK_H = 0.166, 0.272, 0.070, 0.044
FACE_C = (0.0, 0.300)          # the face's middle (x, z) on the front
BAND_Z = (0.418, 0.438)        # the painted band under the rim's neck
GLAZE_LINE = 0.170             # the glaze dipped down to about here (a wavy drip line), the raw clay foot under it

# ---------------------------------------------------------------- the stem and the bud (its hair)
STEM_PTS = [(0.000, 0.004, 0.490), (0.003, 0.004, 0.580), (0.010, 0.002, 0.666), (0.009, 0.000, 0.726),
            (0.000, -0.002, 0.778)]
STEM_R = (0.0135, 0.0122, 0.0110, 0.0100, 0.0094)
STEM_BONES = ["stem_01", "stem_02", "stem_03"]
STEM_JOINTS = [0, 1, 2, 4]     # STEM_PTS indices of the three bones' heads and the last tail
BUD_BASE = STEM_PTS[-1]
BUD_H = 0.084                  # the closed bud's height (the petals' tips meet there)
BUD_R = 0.034                  # its widest radius
PETALS = 5
PETAL_OPEN_DEG = 72.0          # how far each petal turns out about its base when the flower is open
PETAL_SPAN_DEG = 62.0          # each petal wraps this far either side of its middle round the closed bud
HEART_R = 0.020                # the flower's heart, inside the closed bud
SEPAL_LEN = 0.036

# ---------------------------------------------------------------- the leaves: three big round ones out of the soil
# name: (base in the soil, the blade's base, the blade's tip, the blade's face normal (toward the viewer and up),
#        the blade's width)
LEAVES = {
    "L": ((0.026, -0.008, 0.505), (0.074, -0.034, 0.560), (0.272, -0.072, 0.655), (-0.24, -0.78, 0.58), 0.168),
    "R": ((-0.026, -0.006, 0.505), (-0.070, -0.030, 0.574), (-0.252, -0.064, 0.712), (0.27, -0.78, 0.56), 0.158),
    "B": ((0.004, 0.024, 0.505), (0.016, 0.040, 0.590), (0.046, 0.074, 0.770), (0.05, -0.93, 0.36), 0.146),
}
LEAF_NAMES = ["L", "R", "B"]
LEAF_T = 0.0026
PETIOLE_R = (0.0070, 0.0055)

# ---------------------------------------------------------------- arms: stubby, on the pot's sides, mitten hands
ARM_ROOT = (0.262, -0.036, 0.336)
ARM_DIR = (0.34, -0.16, -0.93)
UPPER, FORE = 0.062, 0.054     # shoulder to elbow, elbow to wrist: short and chunky, the mittens at its belly
HAND_C = 0.026                 # wrist to the palm's centre
ARM_R = (0.0375, 0.0345, 0.0315)
PALM_R = (0.0300, 0.0360, 0.0330)        # hand frame: back-to-palm, across (thumb side), along
FINGERS = {
    # stubby nubs of a mitten, round and short: (offset in the hand frame from the palm centre: back, thumb side,
    # along), direction, length, radius
    "thumb": ((-0.004, 0.026, -0.003), (0.0, 0.82, 0.57), 0.012, 0.0115),
    "index": ((0.000, 0.0155, 0.022), (0.0, 0.16, 0.99), 0.010, 0.0110),
    "middle": ((0.000, -0.0005, 0.025), (0.0, 0.0, 1.0), 0.011, 0.0110),
    "pinky": ((0.000, -0.0165, 0.021), (0.0, -0.18, 0.98), 0.009, 0.0104),
}
FINGER_NAMES = ["thumb", "index", "middle", "pinky"]

# ---------------------------------------------------------------- legs and feet (short legs, round little feet)
HIP = (0.100, -0.022, 0.150)
ANKLE = (0.104, -0.030, 0.050)
LEG_R = (0.0255, 0.0235)
FOOT_C = (0.108, -0.052, 0.029)
FOOT_R = (0.050, 0.064, 0.030)
FOOT_SOLE_Z = 0.003

# ---------------------------------------------------------------- materials and objects
MATERIALS = ["M_body", "M_soil", "M_feet", "M_eye_L", "M_eye_R", "M_stem", "M_leaf", "M_bud", "M_petal"]
OBJECTS = ["sprig_body", "sprig_soil", "sprig_eye_L", "sprig_eye_R", "sprig_stem", "sprig_leaves", "sprig_bud",
           "sprig_petals", "sprig_arms", "sprig_hands", "sprig_legs"]
MATERIAL_SLOTS = {"M_body": "pot", "M_soil": "soil", "M_feet": "limb", "M_eye_L": "iris", "M_eye_R": "iris",
                  "M_stem": "stem", "M_leaf": "leaf", "M_bud": "stem", "M_petal": "petal"}

# ---------------------------------------------------------------- palette and variants
VARIANT_SLOTS = ["pot", "band", "cheek", "limb", "soil", "stem", "leaf", "petal", "heart", "iris"]
VARIANTS = {
    # id: (English name, French name, slot colours in VARIANT_SLOTS order, glaze 0..1 (how glossy the glazed part))
    "terracotta": ("Terracotta", "Terre cuite",
                   ["#D9773F", "#F6DDB4", "#FF8C7A", "#C66A36", "#5C3F2C", "#5DA83A", "#6CC24A", "#FFD23F",
                    "#F08C2A", "#4A2E1E"], 0.18),
    "glazed": ("Glazed", "Céramique",
               ["#3F7FCB", "#F4F6FA", "#FF9AAE", "#3570B8", "#4C3527", "#3B7A39", "#2F7A3C", "#FFFFFF",
                "#FFCF3A", "#1E2E4E"], 0.92),
    "moss": ("Moss", "Mousse",
             ["#8C9883", "#CBD5BA", "#FF9CA0", "#7A8672", "#4E3B2B", "#7DB43B", "#A8D94B", "#FF8DBA",
              "#FFE27A", "#3E4A30"], 0.28),
    "dusk": ("Dusk", "Crépuscule",
             ["#52525D", "#8676B8", "#E98AAE", "#62626F", "#2E2521", "#2D6B66", "#2B7B78", "#9D6FE2",
              "#FFD27A", "#7ED6CC"], 0.48),
}
DEFAULT_VARIANT = "terracotta"
PALETTE = {slot: VARIANTS[DEFAULT_VARIANT][2][i] for i, slot in enumerate(VARIANT_SLOTS)}
FIXED_COLORS = {"pupil": "#1A1A20", "sclera": "#FFFDF6", "mouth_interior": "#6A2C34", "shadow": "#1C2018",
                "pollen": "#FFE36A", "water": "#8FD3F4", "crumb": "#6B4A32", "dust": "#E8DCCB"}


def hex_to_srgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) / 255.0 for i in (0, 2, 4))


def srgb_to_linear(c):
    return tuple(x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c)


def hex_lin(h, a=1.0):
    return srgb_to_linear(hex_to_srgb(h)) + (a,)


# ---------------------------------------------------------------- the pot's profile and its distance field
def _catmull(pts, per):
    P = [np.array(p, dtype=float) for p in pts]
    P = [2 * P[0] - P[1]] + P + [2 * P[-1] - P[-2]]
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for k in range(per):
            t = k / per
            t2, t3 = t * t, t * t * t
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    out.append(P[-2])
    return np.array(out)


def _profile(n=NV):
    """The profile resampled to n points evenly by arc length: (n, 2) of (r, z), and the arc length (0..1)."""
    dense = _catmull(POT_CTRL, 40)
    dense[0, 0] = 0.0
    dense[-1, 0] = 0.0
    seg = np.linalg.norm(np.diff(dense, axis=0), axis=1)
    acc = np.concatenate([[0.0], np.cumsum(seg)])
    t = np.linspace(0.0, acc[-1], n)
    r = np.interp(t, acc, dense[:, 0])
    z = np.interp(t, acc, dense[:, 1])
    return np.stack([np.maximum(r, 0.0), z], axis=1), t / acc[-1]


PROFILE, PROFILE_S = _profile()
_DENSE, _ = _profile(900)


def profile_at(s):
    """(r, z) of the profile at its arc length fraction s (0 the bottom's middle, 1 under the soil)."""
    s = np.asarray(s, dtype=float)
    return np.stack([np.interp(s, PROFILE_S, PROFILE[:, 0]), np.interp(s, PROFILE_S, PROFILE[:, 1])], axis=-1)


def _seg_dist2(q, A, B):
    """Distance from 2D points q (..., 2) to segments A->B (M, 2): (..., M)."""
    ab = B - A
    aq = q[..., None, :] - A
    t = np.clip((aq * ab).sum(-1) / np.maximum((ab * ab).sum(-1), 1e-12), 0.0, 1.0)
    d = aq - t[..., None] * ab
    return np.sqrt((d * d).sum(-1))


def _closed_outline():
    """The pot's half section as a closed outline in (r, z): the profile, then down the axis back to its start."""
    return np.concatenate([_DENSE, _DENSE[:1]], axis=0)


_OUT = _closed_outline()
_A, _B = _OUT[:-1], _OUT[1:]


def body_sdf(p):
    """Signed distance (negative inside) of the pot (closed by its soil) at points p (..., 3)."""
    p = np.asarray(p, dtype=float)
    q = np.stack([np.sqrt(p[..., 0] ** 2 + p[..., 1] ** 2), p[..., 2]], axis=-1)
    flat = q.reshape(-1, 2)
    out = np.empty(len(flat))
    for a in range(0, len(flat), 4096):
        qq = flat[a:a + 4096]
        d = _seg_dist2(qq, _A, _B).min(axis=1)
        # inside: crossings of a ray toward +r
        za, zb = _A[:, 1], _B[:, 1]
        ra, rb = _A[:, 0], _B[:, 0]
        cond = (za[None, :] > qq[:, 1:2]) != (zb[None, :] > qq[:, 1:2])
        with np.errstate(divide="ignore", invalid="ignore"):
            rx = ra[None, :] + (qq[:, 1:2] - za[None, :]) * (rb - ra)[None, :] / (zb - za)[None, :]
        inside = (cond & (qq[:, 0:1] < rx)).sum(axis=1) % 2 == 1
        out[a:a + 4096] = np.where(inside, -d, d)
    return out.reshape(p.shape[:-1])


def soil_top(r, a):
    """The soil's top at radius r, azimuth a (arrays; sprig_geo.soil_height)."""
    u = np.minimum(1.0, r / SOIL_R)
    lump = 0.0022 * np.sin(7.0 * a + 13.0 * r) * np.sin(5.0 * a - 31.0 * r + 1.3)
    lump += 0.0013 * np.sin(17.0 * a + 41.0 * r + 0.7)
    edge = 1.0 - np.maximum(0.0, (u - 0.9) / 0.1)
    return SOIL_Z + SOIL_CROWN * (1.0 - u * u) + lump * (0.4 + 0.6 * edge)


def pot_rest(pts, Dc, Dk):
    """Posed points (n, 3) taken back to the pot's rest: the pot is skinned on the cog and the crown (their deform
    matrices Dc, Dk, 4x4), blended by its rest height (sprig_rig.body_weights), so the blend is inverted in a few
    fixed-point rounds from the crown's."""
    P = np.concatenate([np.asarray(pts, dtype=float), np.ones((len(pts), 1))], axis=1)
    x = P @ np.linalg.inv(Dk).T
    for _ in range(5):
        t = np.clip((x[:, 2] - 0.215) / (0.395 - 0.215), 0.0, 1.0)
        w = (t * t * (3.0 - 2.0 * t))[:, None, None]
        A = (1.0 - w) * Dc[None] + w * Dk[None]
        x = np.linalg.solve(A, P[:, :, None])[:, :, 0]
    return x[:, :3]


def pot_depth(pts, Dc, Dk):
    """How deep posed points (n, 3) are in the pot's solid: its wall, its rim and the soil in it (the cavity over
    the soil is air). Returns (depth, region): depth > 0 inside, region 0 outside, 1 the wall or the rim, 2 the
    soil."""
    x = pot_rest(pts, Dc, Dk)
    depth, region = np.zeros(len(x)), np.zeros(len(x), dtype=int)
    r = np.hypot(x[:, 0], x[:, 1])
    near = (x[:, 2] < BODY_TOP + 0.004) & (r < BELLY_R + 0.004)
    if not near.any():
        return depth, region
    idx = np.where(near)[0]
    wall = -body_sdf(x[idx])
    rr = r[idx]
    top = soil_top(rr, np.arctan2(x[idx, 1], x[idx, 0]))
    soil = np.where((rr < SOIL_R) & (x[idx, 2] > SOIL_Z - 0.030), top - x[idx, 2], -1.0)
    d = np.maximum(wall, soil)
    depth[idx] = np.maximum(d, 0.0)
    region[idx] = np.where(d <= 0.0, 0, np.where(soil > wall, 2, 1))
    return depth, region


def body_normal(p, eps=0.0015):
    p = np.asarray(p, dtype=float)
    n = np.zeros_like(p)
    for k in range(3):
        e = np.zeros(3)
        e[k] = eps
        n[..., k] = body_sdf(p + e) - body_sdf(p - e)
    return n / np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-12)


def radius_at(z):
    """The pot's outer radius at height z (on its belly, below the rim)."""
    zs = PROFILE[:, 1]
    rs = PROFILE[:, 0]
    k = int(np.argmax(PROFILE[:, 1] >= RIM_Z[0]))
    return float(np.interp(z, zs[:k], rs[:k]))


def front_point(x, z):
    """The pot's front surface point at (x, z) (y toward the viewer is -Y)."""
    r = radius_at(z)
    y = -math.sqrt(max(r * r - x * x, 0.0))
    return (float(x), float(y), float(z))


def side_point(z, sx=1.0):
    return sx * radius_at(z)


def surface_along(o, d):
    """The pot's surface along direction d from inside point o (bisection on the distance field)."""
    o = np.asarray(o, dtype=float)
    d = np.asarray(d, dtype=float)
    d = d / np.linalg.norm(d)
    lo, hi = 0.0, 0.8
    for _ in range(48):
        mid = 0.5 * (lo + hi)
        if body_sdf(o + d * mid) < 0.0:
            lo = mid
        else:
            hi = mid
    p = o + d * 0.5 * (lo + hi)
    return tuple(float(v) for v in p)


def face_weight(p):
    """1 over the face (the eyes, the cheeks and the mouth), 0 off it; soft edged."""
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    e = np.sqrt((x / 0.215) ** 2 + ((z - FACE_C[1]) / 0.115) ** 2)
    return (1.0 - np.clip((e - 0.75) / 0.30, 0.0, 1.0)) * np.clip((-y - 0.10) / 0.10, 0.0, 1.0)


# ---------------------------------------------------------------- small vector helpers (pure python)
def _add(p, d, k):
    return tuple(p[i] + d[i] * k for i in range(3))


def _norm(v):
    L = math.sqrt(sum(x * x for x in v))
    return tuple(x / L for x in v)


def _r(v, n=4):
    return tuple(round(float(x), n) for x in v)


def arm_dir(sx):
    d = _norm(ARM_DIR)
    return (sx * d[0], d[1], d[2])


def arm_point(sx, k):
    """The rest arm's point k meters down from the shoulder (k past UPPER + FORE is in the hand)."""
    root = (sx * ARM_ROOT[0], ARM_ROOT[1], ARM_ROOT[2])
    return _add(root, arm_dir(sx), k)


def hand_frame(sx):
    """The rest hand's frame (columns: back of the hand, thumb side, along the fingers) on side sx; the back of
    the hand faces out, the thumb toward the viewer, the fingers down along the arm."""
    from mathutils import Matrix, Vector
    z = Vector(arm_dir(sx))
    x = Vector((sx, 0.0, 0.0))
    x = (x - z * x.dot(z)).normalized()
    y = z.cross(x) if sx > 0 else x.cross(z)
    return Matrix((x, y, z)).transposed()


def palm_centre(sx):
    return arm_point(sx, UPPER + FORE + HAND_C)


def finger_base_tip(sx, name):
    from mathutils import Vector
    off, d, length, _ = FINGERS[name]
    F = hand_frame(sx)
    base = Vector(palm_centre(sx)) + F @ Vector(off)
    dirw = (F @ Vector(d)).normalized()
    return tuple(base), tuple(base + dirw * length)


def leaf_point(name, s):
    """A leaf's midrib at s (0 its blade's base, 1 its tip): a gentle arc, bowed up in its middle."""
    _, b, t, n, _ = LEAVES[name]
    b, t, n = np.array(b), np.array(t), np.array(_norm(n))
    p = b + (t - b) * s
    return tuple(p + n * 0.020 * math.sin(math.pi * s) * (1.0 - 0.3 * s))


def leaf_tip(name):
    return leaf_point(name, 1.0)


def bud_point(h):
    """The closed bud's axis point h meters up from its base (at rest)."""
    return (BUD_BASE[0], BUD_BASE[1], BUD_BASE[2] + h)


def bud_radius(h):
    """The closed bud's radius at h meters up from its base: a plump teardrop with a little point."""
    u = min(max(h / BUD_H, 0.0), 1.0)
    return BUD_R * (math.sin(math.pi * min(1.0, u * 1.0)) ** 0.62) * (1.0 - 0.22 * u) * (0.55 + 0.45 * min(1, u * 3))


HEAD_TOP = BODY_TOP
TOTAL_HEIGHT = BUD_BASE[2] + BUD_H


def _heights():
    global TOTAL_HEIGHT
    top = BUD_BASE[2] + BUD_H
    for nm in LEAF_NAMES:
        for k in range(41):
            top = max(top, leaf_point(nm, k / 40.0)[2] + 0.012)
    TOTAL_HEIGHT = top


_heights()
_MOUTH = front_point(0.0, MOUTH_Z)
CLING_X = radius_at(BELLY_Z)

# ---------------------------------------------------------------- rig
# name, parent, head, tail, deform. Positions rounded to 0.1 mm so the meta and the tests read clean.
NECK = (0.0, 0.0, 0.300)
_SJ = [_r(STEM_PTS[k]) for k in STEM_JOINTS]
_WRIST = {sx: arm_point(sx, UPPER + FORE) for sx in (1.0, -1.0)}
PETAL_BASE_H = 0.006           # the petals' hinge ring this far over the bud's base
PETAL_RING = 0.017             # and this far from its axis


def petal_azimuth(k):
    """Petal k's azimuth round the bud (radians), the first toward the viewer."""
    return -math.pi / 2 + 2 * math.pi * k / PETALS + 0.31


def petal_hinge(k):
    a = petal_azimuth(k)
    return (BUD_BASE[0] + PETAL_RING * math.cos(a), BUD_BASE[1] + PETAL_RING * math.sin(a),
            BUD_BASE[2] + PETAL_BASE_H)


def petal_axis(k):
    """The axis petal k turns about to open (its hinge's tangent, so + turns its tip outward)."""
    a = petal_azimuth(k)
    return (-math.sin(a), math.cos(a), 0.0)


def _finger_bones():
    out = []
    for side, sx in (("L", 1.0), ("R", -1.0)):
        for n in FINGER_NAMES:
            b, t = finger_base_tip(sx, n)
            out.append(("%s_%s" % (n, side), "hand_" + side, _r(b), _r(t), True))
    return out


def _leaf_bones():
    out = []
    for nm in LEAF_NAMES:
        base, bb, tip, _, _ = LEAVES[nm]
        out.append(("leaf_%s_01" % nm, "crown", _r(base), _r(bb), True))
        out.append(("leaf_%s_02" % nm, "leaf_%s_01" % nm, _r(bb), _r(leaf_tip(nm)), True))
    return out


def _petal_bones():
    out = []
    for k in range(PETALS):
        h = petal_hinge(k)
        tip = bud_point(BUD_H * 0.92)
        out.append(("petal_%d" % (k + 1), "bud", _r(h), _r(tip), True))
    return out


_FB = _finger_bones()
_LB = _leaf_bones()
_PB = _petal_bones()
BONES = [
    ("root", None, (0, 0, 0), (0, 0, 0.10), False),
    ("cog", "root", (0, 0, 0.200), (0, 0, 0.290), True),
    ("crown", "cog", NECK, (0.0, 0.0, 0.480), True),
    ("stem_01", "crown", _SJ[0], _SJ[1], True),
    ("stem_02", "stem_01", _SJ[1], _SJ[2], True),
    ("stem_03", "stem_02", _SJ[2], _SJ[3], True),
    ("bud", "stem_03", _SJ[3], _r(bud_point(BUD_H * 0.5)), True),
] + _PB + _LB + [
    ("eye_L", "crown", (EYE_X, -0.20, EYE_Z), (EYE_X, -0.25, EYE_Z), True),
    ("eye_R", "crown", (-EYE_X, -0.20, EYE_Z), (-EYE_X, -0.25, EYE_Z), True),
    ("arm_L_01", "cog", _r(arm_point(1.0, 0.0)), _r(arm_point(1.0, UPPER)), True),
    ("arm_L_02", "arm_L_01", _r(arm_point(1.0, UPPER)), _r(_WRIST[1.0]), True),
    ("hand_L", "arm_L_02", _r(_WRIST[1.0]), _r(arm_point(1.0, UPPER + FORE + HAND_C + PALM_R[2])), True),
    ("arm_R_01", "cog", _r(arm_point(-1.0, 0.0)), _r(arm_point(-1.0, UPPER)), True),
    ("arm_R_02", "arm_R_01", _r(arm_point(-1.0, UPPER)), _r(_WRIST[-1.0]), True),
    ("hand_R", "arm_R_02", _r(_WRIST[-1.0]), _r(arm_point(-1.0, UPPER + FORE + HAND_C + PALM_R[2])), True),
] + _FB + [
    ("leg_L", "cog", HIP, ANKLE, True),
    ("foot_L", "leg_L", ANKLE, (ANKLE[0] + 0.003, -0.100, 0.030), True),
    ("leg_R", "cog", (-HIP[0], HIP[1], HIP[2]), (-ANKLE[0], ANKLE[1], ANKLE[2]), True),
    ("foot_R", "leg_R", (-ANKLE[0], ANKLE[1], ANKLE[2]), (-ANKLE[0] - 0.003, -0.100, 0.030), True),
    # where its own play has the toy it plays with (sprig_clips_toys.py): the watering can's centre, the
    # dandelion puff's; no mesh rides it (the engine draws the toy at socket_toy), at the origin in every other clip
    ("toy", "root", (0.0, 0.0, 0.0), (0.0, 0.0, 0.06), False),
    ("ctrl_gaze", "root", (0.6, 0, 0.90), (0.6, 0, 0.95), False),
    ("ctrl_lid_L", "root", (0.6, 0, 0.80), (0.6, 0, 0.85), False),
    ("ctrl_lid_R", "root", (0.7, 0, 0.80), (0.7, 0, 0.85), False),
    ("ctrl_mouth", "root", (0.6, 0, 0.70), (0.6, 0, 0.75), False),
    ("ctrl_fx", "root", (0.6, 0, 0.60), (0.6, 0, 0.65), False),
    ("ctrl_bloom", "root", (0.6, 0, 0.50), (0.6, 0, 0.55), False),
    ("ctrl_light", "root", (0.7, 0, 0.50), (0.7, 0, 0.55), False),
]
BONE_NAMES = [b[0] for b in BONES]
CONNECTED = {"stem_02", "stem_03", "bud", "arm_L_02", "hand_L", "arm_R_02", "hand_R"} | \
    {"leaf_%s_02" % n for n in LEAF_NAMES}
CTRL_BONES = [b for b in BONE_NAMES if b.startswith("ctrl_")]
FINGER_BONES = [b[0] for b in _FB]
LEAF_BONES = [b[0] for b in _LB]
PETAL_BONES = [b[0] for b in _PB]
SIM_OWNED = []

# its watering can (sprig_props.py), as it is built, upright, its spout toward +X: a body CAN_R round and CAN_H tall
# centred on its origin, a long gooseneck spout rising out of its lower side to a rose; the engine draws a can in its
# mitten CAN_HELD times that (DISH_SCALE 1.3 times render::toys' 2.1)
CAN_R = 0.0135
CAN_H = 0.044
CAN_SPOUT = [(CAN_R * 0.6, 0.0, -CAN_H * 0.22), (CAN_R * 1.4, 0.0, -CAN_H * 0.12), (CAN_R * 2.2, 0.0, CAN_H * 0.05),
             (CAN_R * 2.85, 0.0, CAN_H * 0.30), (CAN_R * 3.4, 0.0, CAN_H * 0.62)]
CAN_HELD = 1.3 * 2.1


def can_rose():
    """The rose's mouth at the spout's end (the can as built), and the way it points."""
    a, b = CAN_SPOUT[-2], CAN_SPOUT[-1]
    d = _norm(tuple(b[k] - a[k] for k in range(3)))
    return tuple(b[k] + d[k] * 0.0055 for k in range(3)), d


GRAB = (0.0, 0.020, 0.530)                    # picked up by the top of its pot, by the rim's middle
CLING_TOP = _r(STEM_PTS[3])                   # hung from the top edge by its stem hooked over it, under the bud
# name, parent bone, world rest position, contact normal (socket +Y) or None
SOCKETS = [
    ("socket_mouth", "crown", (0.0, round(_MOUTH[1], 4), MOUTH_Z), None),
    ("socket_hand_L", "hand_L", _r(palm_centre(1.0)), None),
    ("socket_hand_R", "hand_R", _r(palm_centre(-1.0)), None),
    ("socket_grab", "crown", GRAB, None),
    ("socket_cling_L", "cog", (round(CLING_X, 4), 0.0, BELLY_Z), (1, 0, 0)),
    ("socket_cling_R", "cog", (-round(CLING_X, 4), 0.0, BELLY_Z), (-1, 0, 0)),
    ("socket_cling_top", "stem_03", CLING_TOP, (0, 0, 1)),
    ("socket_bubble", "crown", (0.0, 0.0, round(TOTAL_HEIGHT + 0.05, 4)), None),
    ("socket_chat", "cog", (0.0, 0.0, 1.000), None),
    ("socket_bud", "bud", _r(bud_point(0.024)), None),
    ("socket_soil", "crown", (0.0, -0.06, round(SOIL_Z + SOIL_CROWN * 0.6, 4)), None),
    ("socket_leaf_L", "leaf_L_02", _r(leaf_point("L", 0.55)), None),
    ("socket_leaf_R", "leaf_R_02", _r(leaf_point("R", 0.55)), None),
    ("socket_toy", "toy", (0.0, 0.0, 0.0), None),
    # the mouth of its watering can's rose, as the can is held at socket_toy (the drops of a pour come from there)
    ("socket_spout", "toy", _r(tuple(v * CAN_HELD for v in can_rose()[0])), None),
]

CTRL_SEMANTICS = {
    "ctrl_gaze": {"x": "gaze x -1..1 (+ = creature left / screen right)", "y": "gaze y -1..1 (+ = up)",
                  "z": "wet look 0..1", "scale_x": "pupil size multiplier (as the jelly's)"},
    "ctrl_lid_L": {"x": "upper lid 0..1 (0 open)", "y": "lower lid 0..1",
                   "z": "eye shape enum (0 open,1 happy,2 closed,3 dizzy,4 wide,5 sparkle)",
                   "rotation": "lid tilt about glTF local +Z, radians, + = counter-clockwise seen by the viewer"},
    "ctrl_lid_R": {"x": "upper lid 0..1", "y": "lower lid 0..1", "z": "eye shape enum",
                   "rotation": "lid tilt, same convention"},
    "ctrl_mouth": {"x": "shape enum (0 smile,1 o,2 wobbly,3 open smile,4 yawn,5 chew,6 flat,7 pout); Sprig's "
                        "smile (0) is a small sweet curve; 7 its lips pursed to blow (the dandelion) or to drink; no 8",
                   "y": "openness 0..1", "z": "width and curve -1..1 (as the jelly's, MOUTH_W is Sprig's)"},
    "ctrl_fx": {"x": "blush 0..1 (mask G, the cheeks)",
                "y": "sunlit glow 0..1 (the jelly's freckle channel): the leaves lit through warmer and the pot "
                     "warmed, basking",
                "z": "wet 0..1: the soil darker and glossy, the pot's clay darkened a little where it is raw (the "
                     "foot), after watering; it dries back over the clip"},
    "ctrl_bloom": {"x": "the flower open 0..1, as the clip keys the petals (0 the closed bud): the shader may warm "
                        "the bud's tip as it opens",
                   "y": "pollen 0..1: the heart's glow and its dusting of pollen (a pop of pollen at a bloom)",
                   "z": "unused (0)"},
    "ctrl_light": {"x": "the clip's lean toward the light across, -1..1 (+ toward the creature's left / screen "
                        "right): what its stem, bud and leaves are turned to in the clip (light_lean)",
                   "y": "the clip's lean up toward the light, -1..1 (+ the light overhead: the leaves spread and "
                        "lift)",
                   "z": "held 0..1: 1 the clip owns the leaves and stem (folded, hugged, asleep): the engine adds "
                        "no lean of its own; 0 free to turn toward the pointer as toward the sun (light_lean)"},
}
ENUM_CHANNELS = {("ctrl_lid_L", 2), ("ctrl_lid_R", 2), ("ctrl_mouth", 0)}

FPS = 30
ROLL_RADIUS = 0.30
SQUASH_LIMITS = (0.93, 1.07)
FOOTPRINT = {
    "body_box": {"width": 0.58, "height": 0.535, "z_min": 0.0, "z_max": 0.535,
                 "note": "the pot from its feet to its rim"},
    "plant_box": {"width": 0.56, "height": 0.33, "z_min": 0.50, "z_max": round(TOTAL_HEIGHT, 3),
                  "note": "its leaves out to either side over the rim, the stem and its bud in the middle"},
    "arms_band": {"width": 0.74, "z_min": 0.12, "z_max": 0.40},
    "window": {"width": 1.2, "height": 1.5, "note": "the jelly's: room for its leaves, a lean, a hop"},
    "ground_z": 0.0, "roll_radius": ROLL_RADIUS,
}
