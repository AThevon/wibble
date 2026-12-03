"""Tiggy constants (single source for every tiggy_* module).

Tiggy is a round young tiger cub, cocky and mischievous: one chubby rounded mass for its head and body,
round ears, stripes, a cream muzzle and belly, whiskers, little arms with paws, little legs, and a tail
that tells its mood. Units are Blender meters, Z up, the creature faces -Y, its left is +X (bones _L),
the origin on the ground between its feet. The body is soft: it squashes and stretches a little
(livelier than the stone, less than the jelly), the head rides the crown bone over the neck.
"""

import math

import numpy as np

# ---------------------------------------------------------------- the body: a smooth union of rounded blobs
# (centre, radii) ellipsoids and (centre, radius) spheres, blended with a polynomial smooth minimum
BELLY = ((0.0, 0.006, 0.285), (0.290, 0.250, 0.225))
HEAD = ((0.0, -0.012, 0.566), (0.312, 0.245, 0.230))
RUFF = ((0.226, -0.072, 0.492), (0.104, 0.090, 0.078))         # cheek fluff, mirrored
TUFTS = [((0.318, -0.070, 0.478), 0.026), ((0.300, -0.062, 0.440), 0.022), ((0.318, -0.084, 0.516), 0.019)]
PADS = ((0.040, -0.228, 0.476), 0.048)                         # the whisker pads of the muzzle, mirrored
CHIN = ((0.0, -0.214, 0.433), 0.042)
K_NECK, K_RUFF, K_TUFT, K_MUZZLE = 0.115, 0.045, 0.026, 0.030
CENTER = (0.0, 0.0, 0.36)      # rays and UV0 directions start here (the surface is star-shaped from it)
NU, NV = 192, 96               # theta (around +X) x phi (from +X to -X)
U_SEAM_DEG = 270.0             # the seam under the belly
BODY_BOTTOM = BELLY[0][2] - BELLY[1][2]

# ---------------------------------------------------------------- face (front of the head)
EYE_W, EYE_H, EYE_D = 0.118, 0.136, 0.040
EYE_PROTRUDE = 0.010
EYE_X, EYE_Z = 0.106, 0.592
NOSE_C = (0.0, -0.286, 0.516)
NOSE_W, NOSE_H, NOSE_D = 0.052, 0.034, 0.024
MOUTH_Z = 0.468
MOUTH_W = 0.060
CHEEK_X, CHEEK_Z, CHEEK_W, CHEEK_H = 0.160, 0.512, 0.062, 0.036
# whiskers: three a side, (root, tip) authored for the left side; thin ribbons that face the viewer
WHISKERS = [((0.074, -0.262, 0.492), (0.222, -0.240, 0.522)),
            ((0.078, -0.262, 0.476), (0.236, -0.238, 0.476)),
            ((0.074, -0.258, 0.460), (0.218, -0.232, 0.430))]
WHISKER_W = (0.0050, 0.0016)

# ---------------------------------------------------------------- ears (round, half sunk into the head)
EAR_C = (0.172, 0.012, 0.758)
EAR_R = (0.088, 0.030, 0.084)  # half width, half thickness, half height (before the tilt)
EAR_OUT_DEG = 22.0             # rolled out toward its side
EAR_BACK_DEG = 8.0             # a little back
EAR_SINK = 0.024               # how far the ear's base is sunk into the head

# ---------------------------------------------------------------- limbs
ARM_ROOT = (0.205, -0.120, 0.325)
ARM_DIR = (0.46, -0.30, -0.836)
ARM_LEN = 0.090                # root to wrist (the arm bone)
HAND_C = 0.140                 # root to the paw's centre along the arm
ARM_R0, ARM_R1 = 0.048, 0.043
PAW_R = (0.056, 0.052, 0.058)
HIP = (0.120, -0.020, 0.160)
ANKLE = (0.126, -0.032, 0.052)
LEG_R0, LEG_R1 = 0.056, 0.050
FOOT_C = (0.130, -0.058, 0.036)
FOOT_R = (0.062, 0.078, 0.038)
FOOT_SOLE_Z = 0.003

# ---------------------------------------------------------------- tail: five bones, curling up on its right side
TAIL_PTS = [(-0.040, 0.170, 0.190), (-0.130, 0.270, 0.150), (-0.250, 0.300, 0.170), (-0.340, 0.280, 0.250),
            (-0.375, 0.230, 0.350), (-0.360, 0.170, 0.450)]
TAIL_R = (0.040, 0.037, 0.034, 0.033, 0.034, 0.030)   # radius at each point (a fluffy, slightly fatter tip)
TAIL_BONES = ["tail_01", "tail_02", "tail_03", "tail_04", "tail_05"]

# ---------------------------------------------------------------- the pebble it knocks off the edge
PEBBLE_REST = (0.0, 0.0, 0.300)  # at the cog's head, inside the belly, out of sight in every other clip
PEBBLE_R = (0.040, 0.034, 0.030)

# ---------------------------------------------------------------- the toy it plays with (its own play, tiggy.play.json)
# No mesh: the runtime draws its yarn or its feather (their props) at socket_toy while its play holds it. The bone
# carries the toy's whole path through each play clip (in its paws, on its head, its nose, in its mouth, in the air),
# baked from where the paws are (tiggy_clips_toys.py); at rest it lies where the toy lies when an act starts: on the
# floor TOY_STAND from its middle, the way it faces (the play's approach stand_m), its centre TOY_R up (the drawn
# ball's radius, 0.04 m times the runtime's MARBLE_SCALE 1.4)
TOY_R = 0.056
TOY_STAND = 0.30
TOY_REST = (TOY_STAND, 0.0, TOY_R)

# ---------------------------------------------------------------- materials and objects
MATERIALS = ["M_body", "M_feet", "M_eye_L", "M_eye_R", "M_nose", "M_whisker", "M_prop"]
OBJECTS = ["tiggy_body", "tiggy_eye_L", "tiggy_eye_R", "tiggy_nose", "tiggy_whiskers", "tiggy_ears",
           "tiggy_arms", "tiggy_legs", "tiggy_tail", "tiggy_pebble"]
MATERIAL_SLOTS = {"M_body": "fur", "M_feet": "fur", "M_eye_L": "iris", "M_eye_R": "iris", "M_nose": "nose",
                  "M_whisker": "whisker"}

# ---------------------------------------------------------------- palette and variants
VARIANT_SLOTS = ["fur", "stripe", "cream", "skin", "nose", "cheek", "whisker", "iris"]
VARIANTS = {
    # id: (English name, French name, slot colours in VARIANT_SLOTS order)
    "amber": ("Amber", "Ambre",
              ["#F08A2E", "#4A2A1C", "#FFF0D9", "#F2A8A0", "#D9737A", "#FF8C8C", "#FFF8EE", "#7FB23A"]),
    "snow": ("Snow", "Neige",
             ["#F4F1EC", "#5D6E84", "#FFFFFF", "#F4B8BE", "#E58C9C", "#FF9AA8", "#B8C2CF", "#4C9BE0"]),
    "golden": ("Golden", "Doré",
               ["#F2CC7E", "#A8622E", "#FFF6E2", "#F0B2A2", "#D88478", "#FF9C88", "#FFF8EC", "#3FA88C"]),
    "midnight": ("Midnight", "Minuit",
                 ["#3C3A44", "#6B4A72", "#9C96A6", "#B9848E", "#8E5E6E", "#E0788C", "#D8D4DE", "#B8D84A"]),
}
DEFAULT_VARIANT = "amber"
PALETTE = {slot: VARIANTS[DEFAULT_VARIANT][2][i] for i, slot in enumerate(VARIANT_SLOTS)}
FIXED_COLORS = {"pupil": "#1A1420", "sclera": "#FFF9F0", "mouth_interior": "#5A2232", "shadow": "#1E1A22",
                "pebble": "#9A938C", "dust": "#E8DCCB", "fang": "#FFFDF8"}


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


def _smin(a, b, k):
    h = np.maximum(k - np.abs(a - b), 0.0) / k
    return np.minimum(a, b) - h * h * k * 0.25


def _mirror(c):
    return (-c[0], c[1], c[2])


def body_sdf(p):
    """Signed distance (approximate, negative inside) of the head-body mass at points p (..., 3)."""
    d = _smin(_ell(p, *BELLY), _ell(p, *HEAD), K_NECK)
    for c in (RUFF[0], _mirror(RUFF[0])):
        d = _smin(d, _ell(p, c, RUFF[1]), K_RUFF)
    for c, r in TUFTS:
        for cc in (c, _mirror(c)):
            d = _smin(d, _sph(p, cc, r), K_TUFT)
    muzzle = _smin(_sph(p, PADS[0], PADS[1]), _sph(p, _mirror(PADS[0]), PADS[1]), 0.02)
    muzzle = _smin(muzzle, _sph(p, *CHIN), 0.03)
    return _smin(d, muzzle, K_MUZZLE)


def march(dirs, origin=CENTER, t_far=0.75):
    """Outer surface points along unit directions from `origin`: sphere-traced inward, then bisected."""
    dirs = np.asarray(dirs, dtype=float)
    o = np.asarray(origin, dtype=float)
    t = np.full(dirs.shape[:-1], t_far)
    for _ in range(90):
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
    """UV0 of the body (U around +X from the bottom seam, V from the +X pole to the -X pole) to directions."""
    th = math.radians(U_SEAM_DEG) + 2.0 * math.pi * np.asarray(U, dtype=float)
    ph = math.pi * np.asarray(V, dtype=float)
    return np.stack([np.cos(ph), np.sin(ph) * np.cos(th), np.sin(ph) * np.sin(th)], axis=-1)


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
    for _ in range(200):
        d = body_sdf(p)
        if d[0] < 1e-5:
            break
        p[0, 1] += max(d[0] * 0.8, 1e-4)
    return tuple(float(v) for v in p[0])


def side_point(z, sx=1.0):
    p = np.array([[sx * 0.8, 0.0, z]], dtype=float)
    for _ in range(200):
        d = body_sdf(p)
        if d[0] < 1e-5:
            break
        p[0, 0] -= sx * max(d[0] * 0.8, 1e-4)
    return float(p[0, 0])


def top_point(x=0.0, y=0.0):
    p = np.array([[x, y, 1.2]], dtype=float)
    for _ in range(200):
        d = body_sdf(p)
        if d[0] < 1e-5:
            break
        p[0, 2] -= max(d[0] * 0.8, 1e-4)
    return float(p[0, 2])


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


def _arm_point(sx, k):
    root = (sx * ARM_ROOT[0], ARM_ROOT[1], ARM_ROOT[2])
    return _add(root, arm_dir(sx), k)


def ear_frame(sx):
    """(centre, rotation matrix columns x y z) of the ear on side sx: z along the ear, y its front-back."""
    from mathutils import Matrix
    R = Matrix.Rotation(math.radians(-sx * EAR_OUT_DEG), 3, "Y") @ Matrix.Rotation(math.radians(-EAR_BACK_DEG),
                                                                                     3, "X")
    return (sx * EAR_C[0], EAR_C[1], EAR_C[2]), R


def ear_tip(sx):
    from mathutils import Vector
    c, R = ear_frame(sx)
    return tuple(Vector(c) + R @ Vector((0.0, 0.0, EAR_R[2])))


HEAD_TOP = None
TOTAL_HEIGHT = None


def _heights():
    global HEAD_TOP, TOTAL_HEIGHT
    HEAD_TOP = top_point()
    TOTAL_HEIGHT = max(HEAD_TOP, ear_tip(1.0)[2])


_heights()
_MOUTH = front_point(0.0, MOUTH_Z)
CLING_X = side_point(0.36)

# ---------------------------------------------------------------- rig
# name, parent, head, tail, deform. Positions rounded to 0.1 mm so the meta and the tests read clean.
_EL = ear_frame(1.0)
_ER = ear_frame(-1.0)


def _ear_bone(sx):
    from mathutils import Vector
    c, R = ear_frame(sx)
    base = Vector(c) + R @ Vector((0.0, 0.0, -0.45 * EAR_R[2]))
    tip = Vector(c) + R @ Vector((0.0, 0.0, EAR_R[2]))
    return _r(base), _r(tip)


EAR_BONE_L = _ear_bone(1.0)
EAR_BONE_R = _ear_bone(-1.0)
NECK = (0.0, -0.010, 0.430)
BONES = [
    ("root", None, (0, 0, 0), (0, 0, 0.10), False),
    ("cog", "root", (0, 0, 0.300), (0, 0, 0.400), True),
    ("crown", "cog", NECK, (0.0, -0.010, 0.700), True),
    ("cheek_L", "crown", _r(RUFF[0]), _r((RUFF[0][0] + 0.06, RUFF[0][1], RUFF[0][2])), True),
    ("cheek_R", "crown", _r(_mirror(RUFF[0])), _r((-RUFF[0][0] - 0.06, RUFF[0][1], RUFF[0][2])), True),
    ("eye_L", "crown", (EYE_X, -0.20, EYE_Z), (EYE_X, -0.25, EYE_Z), True),
    ("eye_R", "crown", (-EYE_X, -0.20, EYE_Z), (-EYE_X, -0.25, EYE_Z), True),
    ("ear_L", "crown", EAR_BONE_L[0], EAR_BONE_L[1], True),
    ("ear_R", "crown", EAR_BONE_R[0], EAR_BONE_R[1], True),
    ("whisker_L", "crown", _r(WHISKERS[1][0]), _r(WHISKERS[1][1]), True),
    ("whisker_R", "crown", _r(_mirror(WHISKERS[1][0])), _r(_mirror(WHISKERS[1][1])), True),
    ("arm_L_01", "cog", _r(_arm_point(1.0, 0.0)), _r(_arm_point(1.0, ARM_LEN)), True),
    ("hand_L", "arm_L_01", _r(_arm_point(1.0, ARM_LEN)), _r(_arm_point(1.0, HAND_C + PAW_R[2])), True),
    ("arm_R_01", "cog", _r(_arm_point(-1.0, 0.0)), _r(_arm_point(-1.0, ARM_LEN)), True),
    ("hand_R", "arm_R_01", _r(_arm_point(-1.0, ARM_LEN)), _r(_arm_point(-1.0, HAND_C + PAW_R[2])), True),
    ("leg_L", "cog", HIP, ANKLE, True),
    ("foot_L", "leg_L", ANKLE, (ANKLE[0] + 0.003, -0.100, 0.030), True),
    ("leg_R", "cog", (-HIP[0], HIP[1], HIP[2]), (-ANKLE[0], ANKLE[1], ANKLE[2]), True),
    ("foot_R", "leg_R", (-ANKLE[0], ANKLE[1], ANKLE[2]), (-ANKLE[0] - 0.003, -0.100, 0.030), True),
    ("tail_01", "cog", TAIL_PTS[0], TAIL_PTS[1], True),
    ("tail_02", "tail_01", TAIL_PTS[1], TAIL_PTS[2], True),
    ("tail_03", "tail_02", TAIL_PTS[2], TAIL_PTS[3], True),
    ("tail_04", "tail_03", TAIL_PTS[3], TAIL_PTS[4], True),
    ("tail_05", "tail_04", TAIL_PTS[4], TAIL_PTS[5], True),
    ("pebble", "cog", PEBBLE_REST, (PEBBLE_REST[0], PEBBLE_REST[1], PEBBLE_REST[2] + 0.05), True),
    ("toy", "root", TOY_REST, (TOY_REST[0], TOY_REST[1], TOY_REST[2] + 0.05), False),
    ("ctrl_gaze", "root", (0.6, 0, 0.90), (0.6, 0, 0.95), False),
    ("ctrl_lid_L", "root", (0.6, 0, 0.80), (0.6, 0, 0.85), False),
    ("ctrl_lid_R", "root", (0.7, 0, 0.80), (0.7, 0, 0.85), False),
    ("ctrl_mouth", "root", (0.6, 0, 0.70), (0.6, 0, 0.75), False),
    ("ctrl_fx", "root", (0.6, 0, 0.60), (0.6, 0, 0.65), False),
    ("ctrl_tail", "root", (0.6, 0, 0.50), (0.6, 0, 0.55), False),
]
BONE_NAMES = [b[0] for b in BONES]
CONNECTED = {"tail_02", "tail_03", "tail_04", "tail_05"}
CTRL_BONES = [b for b in BONE_NAMES if b.startswith("ctrl_")]
SIM_OWNED = []

GRAB = (0.0, 0.040, round(top_point(0.0, 0.04) - 0.012, 4))   # the scruff, top and back of the head
CLING_TOP = (0.0, -0.030, 0.845)    # where its raised paws grip the top edge, over its head (hang_top_loop)
# name, parent bone, world rest position, contact normal (socket +Y) or None
SOCKETS = [
    ("socket_mouth", "crown", (0.0, round(_MOUTH[1], 4), MOUTH_Z), None),
    ("socket_hand_L", "hand_L", _r(_arm_point(1.0, HAND_C + PAW_R[2])), None),
    ("socket_hand_R", "hand_R", _r(_arm_point(-1.0, HAND_C + PAW_R[2])), None),
    ("socket_grab", "crown", GRAB, None),
    ("socket_cling_L", "cog", (round(CLING_X, 4), 0.0, 0.360), (1, 0, 0)),
    ("socket_cling_R", "cog", (-round(CLING_X, 4), 0.0, 0.360), (-1, 0, 0)),
    ("socket_cling_top", "crown", CLING_TOP, (0, 0, 1)),
    ("socket_bubble", "crown", (0.0, 0.0, round(HEAD_TOP + 0.05, 4)), None),
    ("socket_chat", "cog", (0.0, 0.0, 0.960), None),
    ("socket_tail_tip", "tail_05", TAIL_PTS[5], None),
    ("socket_toy", "toy", TOY_REST, None),
]

CTRL_SEMANTICS = {
    "ctrl_gaze": {"x": "gaze x -1..1 (+ = creature left / screen right)", "y": "gaze y -1..1 (+ = up)",
                  "z": "wet look 0..1",
                  "scale_x": "pupil size multiplier (as the jelly's); under 0.75 the shader may narrow the "
                             "pupil toward a cat's slit (smug, bright), over 1.3 round and wide (hunting, cute)"},
    "ctrl_lid_L": {"x": "upper lid 0..1 (0 open)", "y": "lower lid 0..1",
                   "z": "eye shape enum (0 open,1 happy,2 closed,3 dizzy,4 wide,5 sparkle)",
                   "rotation": "lid tilt about glTF local +Z, radians, + = counter-clockwise seen by the viewer"},
    "ctrl_lid_R": {"x": "upper lid 0..1", "y": "lower lid 0..1", "z": "eye shape enum",
                   "rotation": "lid tilt, same convention"},
    "ctrl_mouth": {"x": "shape enum (0 smile,1 o,2 wobbly,3 open smile,4 yawn,5 chew,6 flat,7 pout,8 roar); "
                        "Tiggy's smile (0) is a cat's mouth under the nose, two little arcs from the philtrum; "
                        "8 is new: a wide open roar, two little fangs on top, the tongue",
                   "y": "openness 0..1", "z": "width and curve -1..1 (as the jelly's, MOUTH_W is Tiggy's)"},
    "ctrl_fx": {"x": "blush 0..1 (mask G, the cheeks)",
                "y": "fur glint 0..1 (the jelly's freckle channel): a warm sheen over the fur, proud or happy; "
                     "values >= 1 are a sweep of light across the fur from its left to its right, fract = phase",
                "z": "eye shine 0..1: a cat's eyes catching the light (the pupils glow the iris colour; "
                     "mischief, stalking, the dark)"},
    "ctrl_tail": {"x": "swish 0..1: how much tail swish the runtime may add over the clip's own (the mood's "
                       "energy: 0 the clip's tail alone, 1 a lively swish)",
                  "y": "puff 0..1: the fur bristles, startled; the shader swells the tail (COLOR_0.b of the "
                       "tail) and roughens the fur's edge; the clips also bake a uniform scale of tail_01",
                  "z": "tail mood enum (0 relaxed,1 proud,2 swish,3 puffed,4 wrapped,5 low,6 lash)"},
}
ENUM_CHANNELS = {("ctrl_lid_L", 2), ("ctrl_lid_R", 2), ("ctrl_mouth", 0), ("ctrl_tail", 2)}
TAIL_MOODS = ["relaxed", "proud", "swish", "puffed", "wrapped", "low", "lash"]

FPS = 30
ROLL_RADIUS = 0.32
SQUASH_LIMITS = (0.86, 1.14)
FOOTPRINT = {
    "body_box": {"width": 0.68, "height": 0.80, "z_min": 0.0, "z_max": 0.80},
    "ears_box": {"width": 0.48, "height": 0.08, "z_min": 0.76, "z_max": round(TOTAL_HEIGHT, 3)},
    "arms_band": {"width": 0.80, "z_min": 0.12, "z_max": 0.40},
    "tail_box": {"x_min": -0.42, "x_max": -0.30, "z_min": 0.12, "z_max": 0.50,
                 "note": "the tail curls up on its right side (screen left facing right)"},
    "window": {"width": 1.2, "height": 1.5, "note": "the jelly's: room for the arms, the tail, a pounce"},
    "ground_z": 0.0, "roll_radius": ROLL_RADIUS,
}
