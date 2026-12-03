"""Melow constants (single source for every melow_* module).

Melow is a cool melon in sunglasses: a round melon body that is its head and body at once, a curly little
stem with a leaf on top (its hair, it flicks it), dark glossy sunglasses it always wears (it lowers them to
look over them and pushes them back up), eyebrows over the frame, a relaxed little smile, little noodle arms
with elbows and four-fingered hands (finger guns, a shaka, a snap), little legs and long flat feet it glides
on. Units are Blender meters, Z up, the creature faces -Y, its left is +X (bones _L), the origin on the
ground between its feet. The body is soft and slow: a little squash and stretch (rounder and smoother than
Tiggy's), the upper half rides the crown bone over the middle so the melon leans and tilts as one round mass.
"""

import math

import numpy as np

# ---------------------------------------------------------------- the body: a melon, a soft ellipsoid with shallow ribs
BODY_C = (0.0, 0.0, 0.420)
BODY_R = (0.330, 0.312, 0.300)
DIMPLE = ((0.0, 0.0, 0.757), 0.050, 0.026)    # the stem end: a soft cup under the stem (centre, radius, blend)
BLOSSOM = ((0.0, 0.0, 0.088), 0.040, 0.020)   # the blossom end underneath
RIB_N = 10                                     # shallow meridional grooves (the melon's sutures)
RIB_AMP = 0.0030
RIB_W = 0.10                                   # groove half-width, a fraction of the spacing
CENTER = (0.0, 0.0, 0.420)     # rays and UV0 directions start here (the surface is star-shaped from it)
NU, NV = 192, 96               # azimuth round +Z x latitude from the bottom
U_SEAM_DEG = 90.0              # the seam down the back (+Y)
BODY_BOTTOM = BODY_C[2] - BODY_R[2]

# ---------------------------------------------------------------- face (front of the melon)
EYE_W, EYE_H, EYE_D = 0.078, 0.086, 0.026
EYE_PROTRUDE = 0.005
EYE_X, EYE_Z = 0.094, 0.560      # high behind the lenses: lowered a little, the glasses show them
MOUTH_Z = 0.366
MOUTH_W = 0.064
CHEEK_X, CHEEK_Z, CHEEK_W, CHEEK_H = 0.188, 0.420, 0.072, 0.042   # out from under the lenses
# eyebrows: bars over the glasses' frame, authored for the left side
BROW_X, BROW_Z = 0.104, 0.652
BROW_LEN, BROW_R = 0.072, 0.0115
BROW_ARC = 0.006               # how much the middle of a brow is higher than its ends

# ---------------------------------------------------------------- the sunglasses: big flat-top wayfarers
# Chunky, about two thirds of the face across: a thick brow bar (a ledge it looks over), the outer top corners swept
# up, the lenses narrowing to a round bottom; mirror lenses with a sunset in them (the shader). A real frame in
# relief: rims with a flat back, a rounded front and a bevel down to the lenses set in them, a saddle bridge, hinges
# at the outer top corners and short thin temples round the melon's sides, all of it off the rind.
GL_Z = 0.526                   # the lenses' centre height
LENS_X = 0.108                 # each lens's centre
LENS_W, LENS_H = 0.176, 0.118
LENS_GAP = 0.020               # the lenses' back is at least this far in front of the rind
LENS_T = 0.004                 # lens thickness
RIM_W_TOP, RIM_W_BOT = 0.030, 0.017     # the frame's width round the lens: the brow bar on top, thinner below
RIM_BACK = 0.008               # the frame's back this far behind the lenses' back (the lenses sit in it)...
RIM_FRONT = (0.014, 0.009)     # ...its front this far in front of it: the brow bar's, the bottom's (a deep ledge)
RIM_D = RIM_BACK + RIM_FRONT[0]   # the frame's depth (toward the viewer) at the brow bar
BRIDGE_W = 0.016               # the bridge: a saddle between the brow bars, this tall
TEMPLE_H, TEMPLE_T = 0.0120, 0.0072     # a temple's height and thickness at its hinge: a thin rounded rod...
TEMPLE_TIP = 0.58              # ...tapering to this much of it at its rounded tip
TEMPLE_END = (61.0, -0.018)    # where a temple ends: degrees round from the front (short of the melon's outline
                               # from the front, so it never sticks out of it), its drop from the hinge
TEMPLE_GAP = 0.004             # a temple stays this far off the rind, the glasses on, pushed up, lowered, cocked
GLASSES_PIVOT = (0.0, 0.030, 0.548)     # the glasses bone's head: mid-melon, a little under the hinges
GLASSES_SLIDE = (0.0, 0.150, 0.470)     # lowered, they turn about this point inside the melon: they slide round it
GLASSES_DOWN_DEG = 4.5         # lowered all the way: turned this much about GLASSES_SLIDE, the rest of the way slid
GLASSES_REF_DEG = 9.0          # straight down: the brow bar drops as far as this turn alone would take it (~7 cm); a
                               # wrapped frame turned that far tips into a V, its middle dropping more than its ends

# ---------------------------------------------------------------- the stem (a curl) and its leaf (its hair)
STEM_PTS = [(0.000, 0.000, 0.706), (0.004, 0.002, 0.748), (0.020, 0.004, 0.784), (0.047, 0.004, 0.792),
            (0.064, 0.002, 0.771), (0.054, 0.000, 0.750)]
STEM_R = (0.0150, 0.0130, 0.0112, 0.0098, 0.0088, 0.0080)
STEM_BONES = ["stem_01", "stem_02", "stem_03"]
STEM_JOINTS = [0, 1, 3, 5]     # STEM_PTS indices of the three bones' heads and the last tail
LEAF_BASE = (-0.004, -0.008, 0.724)
LEAF_CTRL = ((-0.034, -0.034, 0.792), (-0.108, -0.056, 0.826))   # a quiff: up and over toward screen left
LEAF_TIP = (-0.152, -0.044, 0.786)
LEAF_NORMAL = ((0.10, -0.78, 0.62), (0.42, -0.70, 0.58))          # its face toward the viewer, base to tip
LEAF_W = 0.074                 # widest across
LEAF_T = 0.0028

# ---------------------------------------------------------------- arms: noodles with an elbow, four-fingered hands
# the shoulder on its side 15 degrees forward of its widest line, 16 mm under the rind (the arm's root rounds out
# of it as a little shoulder): a swing reads in front of it and beside it, never sliding behind the melon; the arm
# hangs out from it far enough that its upper half shows past the rind from the front and in three quarters
ARM_ROOT = (0.302, -0.080, 0.430)
ARM_DIR = (0.40, -0.18, -0.90)
UPPER, FORE = 0.098, 0.088     # shoulder to elbow, elbow to wrist: little arms, the hands about the lower third
HAND_C = 0.030                 # wrist to the palm's centre
ARM_R = (0.0245, 0.0220, 0.0195)        # at the shoulder, the elbow, the wrist: chunky enough to read small
PALM_R = (0.019, 0.029, 0.031)          # hand frame: back-to-palm, across (thumb side), along
FINGERS = {
    # name: (offset in the hand frame from the palm centre: back, thumb side, along), direction, length, radius
    "thumb": ((-0.004, 0.024, -0.002), (0.0, 0.80, 0.60), 0.024, 0.0080),
    "index": ((0.000, 0.0155, 0.024), (0.0, 0.18, 0.98), 0.031, 0.0075),
    "middle": ((0.000, 0.0, 0.027), (0.0, 0.0, 1.0), 0.032, 0.0075),
    "pinky": ((0.000, -0.0155, 0.023), (0.0, -0.20, 0.98), 0.025, 0.0070),
}
FINGER_NAMES = ["thumb", "index", "middle", "pinky"]

# ---------------------------------------------------------------- legs and feet (long and flat: it glides on them)
HIP = (0.112, -0.025, 0.185)
ANKLE = (0.118, -0.035, 0.052)
LEG_R = (0.0235, 0.0215)
FOOT_C = (0.122, -0.072, 0.031)
FOOT_R = (0.046, 0.076, 0.030)
FOOT_SOLE_Z = 0.003

# ---------------------------------------------------------------- the juice box (sip_juice)
JUICE_REST = (0.0, 0.0, 0.380)  # at the cog, inside the melon, out of sight in every other clip
JUICE_SIZE = (0.060, 0.044, 0.086)  # about its hand's size: it reads at desktop size
STRAW_R = 0.0058
# the straw out of a corner of its top, bent toward the viewer: its points from the top's middle (the last its tip)
JUICE_STRAW = [(0.013, -0.006, -0.004), (0.013, -0.006, 0.030), (0.010, -0.014, 0.044), (0.007, -0.028, 0.048)]

# ---------------------------------------------------------------- materials and objects
MATERIALS = ["M_body", "M_feet", "M_eye_L", "M_eye_R", "M_brow", "M_stem", "M_leaf", "M_glasses_frame",
             "M_glasses_lens", "M_prop"]
OBJECTS = ["melow_body", "melow_eye_L", "melow_eye_R", "melow_brows", "melow_stem", "melow_leaf",
           "melow_glasses_frame", "melow_glasses_lens", "melow_arms", "melow_hands", "melow_legs", "melow_juice"]
MATERIAL_SLOTS = {"M_body": "rind", "M_feet": "limb", "M_eye_L": "iris", "M_eye_R": "iris", "M_brow": "stem",
                  "M_stem": "stem", "M_leaf": "leaf", "M_glasses_frame": "frame"}

# ---------------------------------------------------------------- palette and variants
VARIANT_SLOTS = ["rind", "stripe", "net", "cheek", "limb", "stem", "leaf", "frame", "iris"]
VARIANTS = {
    # id: (English name, French name, slot colours in VARIANT_SLOTS order)
    "honeydew": ("Honeydew", "Melon miel",
                 ["#CFE5A2", "#C4DD95", "#CFE5A2", "#EDC79C", "#4F8A3A", "#6B5B34", "#5FA046", "#1E2233", "#4E7A3A"]),
    "watermelon": ("Watermelon", "Pastèque",
                   ["#3E8A44", "#1C4F27", "#3E8A44", "#FF6F7D", "#A8D46F", "#6A5530", "#4E9C3B", "#E5333F",
                    "#3B2A22"]),
    "cantaloupe": ("Cantaloupe", "Cantaloup",
                   ["#D9A86F", "#CDA46C", "#F4E4C4", "#FF9468", "#5E9440", "#7A6034", "#5D9A3F", "#1E9C96",
                    "#6A4A2A"]),
    "canary": ("Canary", "Melon jaune",
               ["#F6D13A", "#EEC531", "#F6D13A", "#FF9C7E", "#4F9A3E", "#6E5A2C", "#58A442", "#5B3FA8", "#3E6FA8"]),
}
DEFAULT_VARIANT = "honeydew"
PALETTE = {slot: VARIANTS[DEFAULT_VARIANT][2][i] for i, slot in enumerate(VARIANT_SLOTS)}
FIXED_COLORS = {"pupil": "#1A1A20", "sclera": "#FFFDF6", "mouth_interior": "#6A2C34", "shadow": "#1C2018",
                "lens": "#221A3E", "lens_sky": "#FF8A4C", "speckle": "#FFFFFF", "juice": "#FF8A3D",
                "juice_label": "#FFF4E0", "straw": "#FF5A6A", "dust": "#E8DCCB"}
SPECKLE_MIX = 0.32             # the speckles are the rind mixed this much toward fixed.speckle


def hex_to_srgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) / 255.0 for i in (0, 2, 4))


def srgb_to_linear(c):
    return tuple(x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c)


def hex_lin(h, a=1.0):
    return srgb_to_linear(hex_to_srgb(h)) + (a,)


# ---------------------------------------------------------------- the body's distance field (numpy, vectorised)
def _ell(p, c, r):
    q = (p - np.asarray(c)) / np.asarray(r)
    k0 = np.linalg.norm(q, axis=-1)
    k1 = np.linalg.norm(q / np.asarray(r), axis=-1)
    return k0 * (k0 - 1.0) / np.maximum(k1, 1e-9)


def _sph(p, c, r):
    return np.linalg.norm(p - np.asarray(c), axis=-1) - r


def _smax(a, b, k):
    h = np.maximum(k - np.abs(a - b), 0.0) / k
    return np.maximum(a, b) + h * h * k * 0.25


def face_weight(p):
    """1 over the face (round the glasses, the cheeks and the mouth), 0 off it; soft edged."""
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    e = np.sqrt((x / 0.235) ** 2 + ((z - 0.500) / 0.150) ** 2)
    return (1.0 - np.clip((e - 0.75) / 0.30, 0.0, 1.0)) * np.clip((-y - 0.10) / 0.10, 0.0, 1.0)


def rib_groove(p):
    """0..1: how much of a groove (the melon's sutures) is here, faded at the poles and off the face."""
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    a = np.arctan2(y, x) - math.radians(U_SEAM_DEG)
    t = a * RIB_N / (2.0 * math.pi) + 0.5          # half a spacing off: the face sits between two grooves
    dd = np.abs(t - np.round(t))
    g = np.exp(-(dd / RIB_W) ** 2)
    zn = np.clip((z - BODY_C[2]) / BODY_R[2], -1.0, 1.0)
    fade = np.clip(1.0 - zn * zn, 0.0, 1.0) ** 0.6
    return g * fade * (1.0 - 0.9 * face_weight(p))


def body_sdf(p):
    """Signed distance (approximate, negative inside) of the melon at points p (..., 3)."""
    d = _ell(p, BODY_C, BODY_R)
    d = d + RIB_AMP * rib_groove(p)
    d = _smax(d, -_sph(p, DIMPLE[0], DIMPLE[1]), DIMPLE[2])
    d = _smax(d, -_sph(p, BLOSSOM[0], BLOSSOM[1]), BLOSSOM[2])
    return d


def march(dirs, origin=CENTER, t_far=0.6):
    """Outer surface points along unit directions from `origin`: sphere-traced inward, then bisected."""
    dirs = np.asarray(dirs, dtype=float)
    o = np.asarray(origin, dtype=float)
    t = np.full(dirs.shape[:-1], t_far)
    for _ in range(80):
        d = body_sdf(o + dirs * t[..., None])
        t = t - np.maximum(d * 0.8, 2e-4) * (d > 1e-5)
    lo = np.maximum(t - 0.004, 0.0)
    hi = t + 0.004
    for _ in range(24):
        mid = 0.5 * (lo + hi)
        inside = body_sdf(o + dirs * mid[..., None]) < 0.0
        lo = np.where(inside, mid, lo)
        hi = np.where(inside, hi, mid)
    t = 0.5 * (lo + hi)
    return o + dirs * t[..., None], t


def uv_to_dirs(U, V):
    """UV0 of the body (U round +Z from the seam down its back, V from the bottom pole to the top) to directions."""
    th = math.radians(U_SEAM_DEG) + 2.0 * math.pi * np.asarray(U, dtype=float)
    ph = math.pi * np.asarray(V, dtype=float)
    s = np.sin(ph)
    return np.stack([s * np.cos(th), s * np.sin(th), -np.cos(ph)], axis=-1)


def body_normal(p, eps=0.0015):
    p = np.asarray(p, dtype=float)
    n = np.zeros_like(p)
    for k in range(3):
        e = np.zeros(3)
        e[k] = eps
        n[..., k] = body_sdf(p + e) - body_sdf(p - e)
    return n / np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-12)


def front_point(x, z):
    """The body's front surface point at (x, z), by sphere tracing along +Y from in front."""
    p = np.array([[x, -0.8, z]], dtype=float)
    for _ in range(300):
        d = body_sdf(p)
        if d[0] < 1e-5:
            break
        p[0, 1] += max(d[0] * 0.8, 1e-4)
    return tuple(float(v) for v in p[0])


def side_point(z, sx=1.0):
    p = np.array([[sx * 0.8, 0.0, z]], dtype=float)
    for _ in range(300):
        d = body_sdf(p)
        if d[0] < 1e-5:
            break
        p[0, 0] -= sx * max(d[0] * 0.8, 1e-4)
    return float(p[0, 0])


def top_point(x=0.0, y=0.0):
    p = np.array([[x, y, 1.2]], dtype=float)
    for _ in range(300):
        d = body_sdf(p)
        if d[0] < 1e-5:
            break
        p[0, 2] -= max(d[0] * 0.8, 1e-4)
    return float(p[0, 2])


def surface_along(o, d):
    """The body's surface along direction d from inside point o."""
    p, _ = march(np.asarray([d], dtype=float), origin=o)
    return tuple(float(v) for v in p[0])


# ---------------------------------------------------------------- small vector helpers (pure python)
def _add(p, d, k):
    return tuple(p[i] + d[i] * k for i in range(3))


def _norm(v):
    L = math.sqrt(sum(x * x for x in v))
    return tuple(x / L for x in v)


def _r(v, n=4):
    return tuple(round(float(x), n) for x in v)


def _mirror(c):
    return (-c[0], c[1], c[2])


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
    """(base, tip) of a finger at rest in world space."""
    from mathutils import Vector
    off, d, length, _ = FINGERS[name]
    F = hand_frame(sx)
    base = Vector(palm_centre(sx)) + F @ Vector(off)
    dirw = (F @ Vector(d)).normalized()
    return tuple(base), tuple(base + dirw * length)


def leaf_point(s):
    """The leaf's midrib at s (0 its base, 1 its tip): a cubic curve through LEAF_CTRL."""
    b, (c1, c2), t = LEAF_BASE, LEAF_CTRL, LEAF_TIP
    u = 1.0 - s
    return tuple(u ** 3 * b[k] + 3 * u * u * s * c1[k] + 3 * u * s * s * c2[k] + s ** 3 * t[k] for k in range(3))


HEAD_TOP = None
TOTAL_HEIGHT = None


def _heights():
    global HEAD_TOP, TOTAL_HEIGHT
    HEAD_TOP = top_point(0.08, 0.0)
    stem_top = max(p[2] + r for p, r in zip(STEM_PTS, STEM_R))
    leaf_top = max(leaf_point(k / 40.0)[2] for k in range(41)) + 0.012
    TOTAL_HEIGHT = max(HEAD_TOP, stem_top, leaf_top)


_heights()
_MOUTH = front_point(0.0, MOUTH_Z)
CLING_X = side_point(0.42)


def brow_point(sx):
    """The brow's centre on the face at rest (on the rind, a hair proud of it)."""
    p = front_point(sx * BROW_X, BROW_Z)
    return (p[0], p[1] - 0.004, p[2])


# ---------------------------------------------------------------- rig
# name, parent, head, tail, deform. Positions rounded to 0.1 mm so the meta and the tests read clean.
NECK = (0.0, 0.0, 0.415)
_SJ = [_r(STEM_PTS[k]) for k in STEM_JOINTS]
_BL, _BR = brow_point(1.0), brow_point(-1.0)
_WRIST = {sx: arm_point(sx, UPPER + FORE) for sx in (1.0, -1.0)}


def _finger_bones():
    out = []
    for side, sx in (("L", 1.0), ("R", -1.0)):
        for n in FINGER_NAMES:
            b, t = finger_base_tip(sx, n)
            out.append(("%s_%s" % (n, side), "hand_" + side, _r(b), _r(t), True))
    return out


_FB = _finger_bones()
BONES = [
    ("root", None, (0, 0, 0), (0, 0, 0.10), False),
    ("cog", "root", (0, 0, 0.300), (0, 0, 0.400), True),
    ("crown", "cog", NECK, (0.0, 0.0, 0.700), True),
    ("stem_01", "crown", _SJ[0], _SJ[1], True),
    ("stem_02", "stem_01", _SJ[1], _SJ[2], True),
    ("stem_03", "stem_02", _SJ[2], _SJ[3], True),
    ("leaf", "stem_01", _r(LEAF_BASE), _r(LEAF_TIP), True),
    ("eye_L", "crown", (EYE_X, -0.20, EYE_Z), (EYE_X, -0.25, EYE_Z), True),
    ("eye_R", "crown", (-EYE_X, -0.20, EYE_Z), (-EYE_X, -0.25, EYE_Z), True),
    ("brow_L", "crown", _r(_BL), _r((_BL[0] + BROW_LEN / 2, _BL[1], _BL[2])), True),
    ("brow_R", "crown", _r(_BR), _r((_BR[0] - BROW_LEN / 2, _BR[1], _BR[2])), True),
    ("glasses", "crown", GLASSES_PIVOT, (0.0, -0.250, GLASSES_PIVOT[2]), True),
    ("arm_L_01", "cog", _r(arm_point(1.0, 0.0)), _r(arm_point(1.0, UPPER)), True),
    ("arm_L_02", "arm_L_01", _r(arm_point(1.0, UPPER)), _r(_WRIST[1.0]), True),
    ("hand_L", "arm_L_02", _r(_WRIST[1.0]), _r(arm_point(1.0, UPPER + FORE + HAND_C + PALM_R[2])), True),
    ("arm_R_01", "cog", _r(arm_point(-1.0, 0.0)), _r(arm_point(-1.0, UPPER)), True),
    ("arm_R_02", "arm_R_01", _r(arm_point(-1.0, UPPER)), _r(_WRIST[-1.0]), True),
    ("hand_R", "arm_R_02", _r(_WRIST[-1.0]), _r(arm_point(-1.0, UPPER + FORE + HAND_C + PALM_R[2])), True),
] + _FB + [
    ("leg_L", "cog", HIP, ANKLE, True),
    ("foot_L", "leg_L", ANKLE, (ANKLE[0] + 0.003, -0.110, 0.030), True),
    ("leg_R", "cog", (-HIP[0], HIP[1], HIP[2]), (-ANKLE[0], ANKLE[1], ANKLE[2]), True),
    ("foot_R", "leg_R", (-ANKLE[0], ANKLE[1], ANKLE[2]), (-ANKLE[0] - 0.003, -0.110, 0.030), True),
    ("juice", "cog", JUICE_REST, (JUICE_REST[0], JUICE_REST[1], JUICE_REST[2] + 0.05), True),
    # where its own play has the toy it plays with (melow_clips_toys.py): the beach ball's centre, a juice box's;
    # no mesh rides it (the engine draws the toy at socket_toy), at the origin in every other clip
    ("toy", "root", (0.0, 0.0, 0.0), (0.0, 0.0, 0.06), False),
    ("ctrl_gaze", "root", (0.6, 0, 0.90), (0.6, 0, 0.95), False),
    ("ctrl_lid_L", "root", (0.6, 0, 0.80), (0.6, 0, 0.85), False),
    ("ctrl_lid_R", "root", (0.7, 0, 0.80), (0.7, 0, 0.85), False),
    ("ctrl_mouth", "root", (0.6, 0, 0.70), (0.6, 0, 0.75), False),
    ("ctrl_fx", "root", (0.6, 0, 0.60), (0.6, 0, 0.65), False),
    ("ctrl_glasses", "root", (0.6, 0, 0.50), (0.6, 0, 0.55), False),
]
BONE_NAMES = [b[0] for b in BONES]
CONNECTED = {"stem_02", "stem_03", "arm_L_02", "hand_L", "arm_R_02", "hand_R"}
CTRL_BONES = [b for b in BONE_NAMES if b.startswith("ctrl_")]
FINGER_BONES = [b[0] for b in _FB]
SIM_OWNED = []

GRAB = _r(STEM_PTS[1])                          # picked up by its stem
CLING_TOP = _r(STEM_PTS[3])                     # hung from the top edge by its stem's curl, hooked over it
# name, parent bone, world rest position, contact normal (socket +Y) or None
SOCKETS = [
    ("socket_mouth", "crown", (0.0, round(_MOUTH[1], 4), MOUTH_Z), None),
    ("socket_hand_L", "hand_L", _r(palm_centre(1.0)), None),
    ("socket_hand_R", "hand_R", _r(palm_centre(-1.0)), None),
    ("socket_grab", "stem_01", GRAB, None),
    ("socket_cling_L", "cog", (round(CLING_X, 4), 0.0, 0.420), (1, 0, 0)),
    ("socket_cling_R", "cog", (-round(CLING_X, 4), 0.0, 0.420), (-1, 0, 0)),
    ("socket_cling_top", "stem_03", CLING_TOP, (0, 0, 1)),
    ("socket_bubble", "crown", (0.0, 0.0, round(TOTAL_HEIGHT + 0.05, 4)), None),
    ("socket_chat", "cog", (0.0, 0.0, 0.960), None),
    ("socket_glasses", "glasses", None, None),     # the bridge of the glasses (BRIDGE, below)
    ("socket_leaf_tip", "leaf", _r(LEAF_TIP), None),
    ("socket_toy", "toy", (0.0, 0.0, 0.0), None),
]



# ---------------------------------------------------------------- the glasses' surface: rigid, wrapped round the face
def _wrap_fit():
    """The lenses' back surface: the rind behind them fitted by a smooth bowl in x and z (y = c0 + c1 x^2 +
    c2 x^4 + dz (c3 + c4 x^2) + c5 dz^2, dz = z - GL_Z), a little flatter than the rind, set off it so its
    nearest point is LENS_GAP in front: big glasses that wrap round a round face, their ends never far off it."""
    xs = np.linspace(0.0, LENS_X + LENS_W / 2 + RIM_W_TOP, 12)
    zs = np.linspace(GL_Z - LENS_H / 2 - RIM_W_BOT, GL_Z + LENS_H / 2 + RIM_W_TOP, 9)
    rows, ys = [], []
    for x in xs:
        for z in zs:
            y = front_point(float(x), float(z))[1]
            if y < 0.0:
                dz = z - GL_Z
                rows.append([1.0, x * x, x ** 4, dz, dz * x * x, dz * dz])
                ys.append(y)
    A, y = np.array(rows), np.array(ys)
    c = np.linalg.lstsq(A, y, rcond=None)[0]
    c[1:] *= 0.86
    c[0] -= ((A @ c) - y).max() + LENS_GAP
    return c


_WRAP = _wrap_fit()


def glasses_back_y(x, z):
    """y of the lenses' back surface at (x, z), the glasses at rest: a bowl round the face, leaning back toward
    its top as the face does."""
    c, dz = _WRAP, z - GL_Z
    return c[0] + c[1] * x * x + c[2] * x ** 4 + dz * (c[3] + c[4] * x * x) + c[5] * dz * dz


_BZ = GL_Z + 0.30 * LENS_H     # the bridge, between the brow bars
BRIDGE = (0.0, round(glasses_back_y(0.0, _BZ) - 0.95 * RIM_FRONT[0], 4), round(_BZ, 4))   # on its front
SOCKETS = [(n, b, BRIDGE if n == "socket_glasses" else p, nrm) for n, b, p, nrm in SOCKETS]


def _turn_x(p, deg, c):
    a = math.radians(deg)
    q = np.asarray(p, dtype=float) - np.asarray(c)
    y = q[..., 1] * math.cos(a) - q[..., 2] * math.sin(a)
    z = q[..., 1] * math.sin(a) + q[..., 2] * math.cos(a)
    return np.stack([q[..., 0], y, z], axis=-1) + np.asarray(c)


def glasses_drop():
    """Lowered all the way, the glasses slide this far straight down (m, negative) on top of their turn
    (melow_clips.glasses_drop): the brow bar as low as GLASSES_REF_DEG of turn would take it."""
    def drop(deg):
        return float(_turn_x(BRIDGE, deg, GLASSES_SLIDE)[2] - BRIDGE[2])
    return drop(GLASSES_REF_DEG) - drop(GLASSES_DOWN_DEG)


GLASSES_TILT_MAX = 6.0         # the most the clips cock them (degrees about world Y): the temples and the forward
                               # slide are made to keep them off the rind lowered and cocked this much


def glasses_lowered(p, down, fwd=0.0, tilt=0.0):
    """Points p of the glasses at rest, the glasses lowered `down` (0..1, below 0 pushed up) and cocked `tilt`
    degrees as melow_clips.glasses() keys them (fwd: melow_clips.GLASSES_FWD), in the crown's frame."""
    k = down if down <= 0.0 else 1.0 - (1.0 - min(down, 1.0)) ** 1.6
    P, C = np.array(GLASSES_PIVOT), np.array(GLASSES_SLIDE)
    q = _turn_x(np.asarray(p, dtype=float) - P, GLASSES_DOWN_DEG * k, (0.0, 0.0, 0.0))
    t = math.radians(tilt)
    q = np.stack([q[..., 0] * math.cos(t) + q[..., 2] * math.sin(t), q[..., 1],
                  -q[..., 0] * math.sin(t) + q[..., 2] * math.cos(t)], axis=-1)
    return q + _turn_x(P, GLASSES_DOWN_DEG * k, C) + np.array([0.0, -fwd * k, glasses_drop() * k])

CTRL_SEMANTICS = {
    "ctrl_gaze": {"x": "gaze x -1..1 (+ = creature left / screen right)", "y": "gaze y -1..1 (+ = up)",
                  "z": "wet look 0..1", "scale_x": "pupil size multiplier (as the jelly's)"},
    "ctrl_lid_L": {"x": "upper lid 0..1 (0 open)", "y": "lower lid 0..1",
                   "z": "eye shape enum (0 open,1 happy,2 closed,3 dizzy,4 wide,5 sparkle)",
                   "rotation": "lid tilt about glTF local +Z, radians, + = counter-clockwise seen by the viewer"},
    "ctrl_lid_R": {"x": "upper lid 0..1", "y": "lower lid 0..1", "z": "eye shape enum",
                   "rotation": "lid tilt, same convention"},
    "ctrl_mouth": {"x": "shape enum (0 smile,1 o,2 wobbly,3 open smile,4 yawn,5 chew,6 flat,7 pout); Melow's "
                        "smile (0) is a small relaxed one, a touch higher at its left corner (screen right); 7 is "
                        "its lips round a straw (sip_juice); no 8",
                   "y": "openness 0..1", "z": "width and curve -1..1 (as the jelly's, MOUTH_W is Melow's)"},
    "ctrl_fx": {"x": "blush 0..1 (mask G, the cheeks)",
                "y": "rind sheen 0..1 (the jelly's freckle channel): a cool glossy sheen over the rind, pleased "
                     "with itself; values >= 1 are a sweep of light across the rind from its left to its right, "
                     "fract = phase",
                "z": "unused (0)"},
    "ctrl_glasses": {"x": "lens glint 0..1: the sunset in the lenses brightens; values >= 1 are a 'ting' "
                          "of light sweeping across both lenses from its left to its right, fract = phase",
                     "y": "see-through 0..1: 0 the lenses dark (the eyes hidden behind them), toward 1 the eyes show "
                          "faintly through them (a surprise, a wink behind the shades)",
                     "z": "unused (0)"},
}
ENUM_CHANNELS = {("ctrl_lid_L", 2), ("ctrl_lid_R", 2), ("ctrl_mouth", 0)}

FPS = 30
ROLL_RADIUS = 0.31
SQUASH_LIMITS = (0.88, 1.12)
FOOTPRINT = {
    "body_box": {"width": 0.66, "height": 0.72, "z_min": 0.0, "z_max": 0.72},
    "stem_box": {"width": 0.22, "height": 0.10, "z_min": 0.70, "z_max": round(TOTAL_HEIGHT, 3),
                 "note": "the stem's curl over its left (screen right), the leaf over its right (screen left)"},
    "arms_band": {"width": 0.80, "z_min": 0.15, "z_max": 0.46},
    "window": {"width": 1.2, "height": 1.5, "note": "the jelly's: room for the arms, a glide's lean, a spin"},
    "ground_z": 0.0, "roll_radius": ROLL_RADIUS,
}
