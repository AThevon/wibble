"""Jelly constants from docs/creature.md (single source for every module).

Units are Blender meters, Z up, the creature faces -Y. Creature left is +X.
"""

import math

# ---------------------------------------------------------------- geometry
C = (0.0, 0.0, 0.310)          # hole centre (x, z) uses C[0], C[2]
R_IN = 0.125                   # inner radius (narrowest aperture radius)
SQUIRCLE_N = 2.4
NU, NV = 128, 64               # final ring grid (64 x 32 authored, x2 like subsurf level 1)
U_SEAM = 1.5 * math.pi         # u seam at the belly bottom (270 degrees)
V_SEAM = 0.5 * math.pi         # v seam on the back (y > 0)

# Outer contour, right half (x, z). Mirrored for the left half.
CONTOUR_RIGHT = [
    # gumdrop (docs/creature.md), second art review: the old dome was already 73% of its widest 15 px
    # under the top (a fridge). Now a superellipse (exponent 2.2) from its widest, 0.322 at the
    # pillars (z 0.23), to the top: the flanks taper all the way up and the crown is round.
    # Same height, base and hole.
    (0.000, 0.767), (0.044, 0.764), (0.075, 0.757), (0.117, 0.740), (0.155, 0.715),
    (0.183, 0.690), (0.209, 0.660), (0.236, 0.620), (0.266, 0.560), (0.288, 0.500),
    (0.303, 0.440), (0.313, 0.380), (0.320, 0.300), (0.322, 0.230), (0.310, 0.130),
    (0.262, 0.090), (0.120, 0.083), (0.000, 0.083),
]


def half_depth(u):
    """b(u): 0.18 at the crown, 0.14 at the belly."""
    return 0.16 + 0.02 * math.sin(u)


# eyes larger and lower than first set (baby schema, art-direction reviews), a little wider apart
# so the white shows round the iris and the gaze reads; eye bones follow
EYE_W, EYE_H, EYE_D = 0.115, 0.140, 0.040
EYE_PROTRUDE = 0.012
EYE_X, EYE_Z = 0.098, 0.600
# mouth 18 mm higher than first set so the top freckles no longer read as nostrils at its corners
MOUTH_Z = 0.518
MOUTH_W = 0.056
CHEEK_X, CHEEK_Z, CHEEK_W, CHEEK_H = 0.135, 0.525, 0.060, 0.035
# a horseshoe open at the top: no freckle between 60 and 120 deg, where the top pair read as a
# moustache at the mouth's corners (second art review)
FRECKLE_COUNT = 10
FRECKLE_RING = 0.184            # first set at 0.195; pulled in so the top pair clears the mouth corners
FRECKLE_PHASE_DEG = 57.0       # freckle 0 sits at u = 57 deg, ids run clockwise seen from the front
FRECKLE_STEP_DEG = 294.0 / 9.0  # ... to freckle 9 at u = 123 deg
FRECKLE_D = (0.022, 0.030)
FRECKLE_JITTER = 0.004
FOOT_C = (0.165, -0.015, 0.040)
FOOT_R = (0.065, 0.070, 0.045)  # 0.13 wide: they carry it, not roll it
FOOT_SOLE_Z = 0.003
FOOT_TOP = 0.100                # upper half radius: top at z 0.14, sunk 0.055 m into the belly
NUB_ROOT = (0.300, 0.0, 0.330)
NUB_DOWN_DEG = 35.0
NUB_R, NUB_HALF_LEN = 0.036, 0.060   # thick enough to carry a gesture at 150 pt (art review)
NUB_UV_BOX = ((0.20, 0.88), (0.30, 0.96))   # mask-free atlas box (back of the ring) for nub UV0
NUB_UV1 = (5.0, 5.0)                          # nub TEXCOORD_1, far outside the mouth decal
STEM_PTS = [(0, 0.010, 0.745), (0, 0.025, 0.800), (0, -0.005, 0.855), (0, 0, 0.896)]
STEM_RADIUS = 0.013
LOOP_C = (0.0, 0.0, 0.948)
LOOP_MAJOR, LOOP_MINOR = 0.040, 0.012
FILM_R = 0.128
TOTAL_HEIGHT = 1.000

# ---------------------------------------------------------------- materials
MATERIALS = ["M_body", "M_feet", "M_eye_L", "M_eye_R", "M_antenna_stem",
             "M_antenna_loop", "M_film"]
OBJECTS = ["jelly_body", "jelly_eye_L", "jelly_eye_R", "jelly_feet", "jelly_nubs",
           "jelly_antenna_stem", "jelly_antenna_loop", "jelly_film"]

# ---------------------------------------------------------------- palette
PALETTE = {
    # slot: (default name, hex)
    "body": ("Periwinkle", "#8C9BF2"),
    "freckle": ("Night Violet", "#5560D0"),
    "lining": ("Peach Milk", "#FFC9A8"),
    "cheek": ("Strawberry Milk", "#FF8FA3"),
    "feet": ("Deep Indigo", "#3D3A8C"),
    "loop": ("Lime Soda", "#C8F06B"),
    "iris_left": ("Honey", "#F5B83D"),
    "iris_right": ("Honey", "#F5B83D"),
}
FIXED_COLORS = {
    "pupil": "#17142B", "sclera": "#FFF7EC", "mouth_interior": "#5B2340",
    "film_base": "#E8F4FF", "shadow": "#1A1830", "sss_tint": "#D07AE6",
    "freckle_glow": "#A9B1FF",
}
THEMES = {
    "Periwinkle": ["#8C9BF2", "#5560D0", "#FFC9A8", "#FF8FA3", "#3D3A8C", "#C8F06B", "#F5B83D"],
    "Matcha": ["#9CCB8A", "#4F8A5B", "#FFE6B8", "#FF9F9F", "#2F4F3A", "#FFD36B", "#C29152"],
    "Apricot": ["#F7B27A", "#C8663A", "#FFF0D6", "#FF7F8A", "#6A3550", "#8FE3E0", "#3E8FD8"],
    "Midnight": ["#4A4E8F", "#9AA4FF", "#F2C7E8", "#FF8FB8", "#1E1C3D", "#FFE08A", "#8CF0C8"],
}


def hex_to_srgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) / 255.0 for i in (0, 2, 4))


def srgb_to_linear(c):
    return tuple(x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c)


def hex_lin(h, a=1.0):
    return srgb_to_linear(hex_to_srgb(h)) + (a,)


# ---------------------------------------------------------------- rig
# name, parent, head, tail, deform
BONES = [
    ("root", None, (0, 0, 0), (0, 0, 0.10), False),
    ("cog", "root", (0, 0, 0.310), (0, 0, 0.400), True),
    ("belly_bar", "cog", (0, 0, 0.180), (0, 0, 0.100), True),
    ("pillar_L", "cog", (0.215, 0, 0.180), (0.215, 0, 0.420), True),
    ("pillar_R", "cog", (-0.215, 0, 0.180), (-0.215, 0, 0.420), True),
    ("hole", "cog", (0, 0, 0.310), (0, -0.080, 0.310), True),
    ("film_center", "hole", (0, 0, 0.310), (0, -0.050, 0.310), True),
    ("crown", "cog", (0, 0, 0.450), (0, 0, 0.700), True),
    ("cheek_L", "crown", (0.135, -0.150, 0.525), (0.135, -0.200, 0.525), True),
    ("cheek_R", "crown", (-0.135, -0.150, 0.525), (-0.135, -0.200, 0.525), True),
    ("eye_L", "crown", (EYE_X, -0.170, EYE_Z), (EYE_X, -0.220, EYE_Z), True),
    ("eye_R", "crown", (-EYE_X, -0.170, EYE_Z), (-EYE_X, -0.220, EYE_Z), True),
    ("antenna_01", "crown", (0, 0.010, 0.745), (0, 0.025, 0.790), True),
    ("antenna_02", "antenna_01", (0, 0.025, 0.790), (0, 0.015, 0.830), True),
    ("antenna_03", "antenna_02", (0, 0.015, 0.830), (0, -0.005, 0.865), True),
    ("antenna_04", "antenna_03", (0, -0.005, 0.865), (0, 0, 0.896), True),
    ("antenna_loop", "antenna_04", (0, 0, 0.896), (0, 0, 1.000), True),
    ("arm_L_01", "pillar_L", (0.290, 0, 0.335), (0.335, 0, 0.290), True),
    ("hand_L", "arm_L_01", (0.335, 0, 0.290), (0.372, 0, 0.255), True),
    ("arm_R_01", "pillar_R", (-0.290, 0, 0.335), (-0.335, 0, 0.290), True),
    ("hand_R", "arm_R_01", (-0.335, 0, 0.290), (-0.372, 0, 0.255), True),
    ("leg_L", "cog", (0.165, 0, 0.110), (0.165, 0, 0.050), True),
    ("foot_L", "leg_L", (0.165, 0, 0.050), (0.165, -0.070, 0.020), True),
    ("leg_R", "cog", (-0.165, 0, 0.110), (-0.165, 0, 0.050), True),
    ("foot_R", "leg_R", (-0.165, 0, 0.050), (-0.165, -0.070, 0.020), True),
    ("ctrl_gaze", "root", (0.6, 0, 0.90), (0.6, 0, 0.95), False),
    ("ctrl_lid_L", "root", (0.6, 0, 0.80), (0.6, 0, 0.85), False),
    ("ctrl_lid_R", "root", (0.7, 0, 0.80), (0.7, 0, 0.85), False),
    ("ctrl_mouth", "root", (0.6, 0, 0.70), (0.6, 0, 0.75), False),
    ("ctrl_fx", "root", (0.6, 0, 0.60), (0.6, 0, 0.65), False),
    ("ctrl_film", "root", (0.6, 0, 0.50), (0.6, 0, 0.55), False),
]
BONE_NAMES = [b[0] for b in BONES]
CONNECTED = {"antenna_02", "antenna_03", "antenna_04", "antenna_loop"}
CTRL_BONES = [b for b in BONE_NAMES if b.startswith("ctrl_")]
SIM_OWNED = ["antenna_02", "antenna_03", "antenna_04", "antenna_loop",
             "cheek_L", "cheek_R", "film_center"]

# name, parent bone, world rest position, contact normal (socket +Y) or None
SOCKETS = [
    ("socket_mouth", "crown", (0, -0.160, MOUTH_Z), None),
    ("socket_hand_L", "hand_L", (0.372, -0.010, 0.250), None),
    ("socket_hand_R", "hand_R", (-0.372, -0.010, 0.250), None),
    ("socket_grab", "hole", (0, 0, 0.432), None),
    ("socket_cling_L", "pillar_L", (0.316, 0, 0.260), (1, 0, 0)),
    ("socket_cling_R", "pillar_R", (-0.316, 0, 0.260), (-1, 0, 0)),
    ("socket_cling_top", "antenna_loop", (0, 0, 0.948), (0, 0, 1)),
    ("socket_bubble", "film_center", (0, 0, 0.310), None),
    ("socket_chat", "crown", (0, 0, 1.060), None),
]

# Data-bone channel semantics (deltas of glTF local translation from bind).
CTRL_SEMANTICS = {
    "ctrl_gaze": {"x": "gaze x -1..1 (+ = creature left / screen right)",
                  "y": "gaze y -1..1 (+ = up)",
                  "z": "wet look 0..1 (sad: three highlight dots along the lower lid, clearcoat x1.5)",
                  "scale_x": "pupil size multiplier: radius = clamp(0.38 * scale_x, 0.24, 0.68) in lens "
                             "half-width units (see eye_units)"},
    "ctrl_lid_L": {"x": "upper lid 0..1 (0 open)", "y": "lower lid 0..1",
                   "z": "eye shape enum (0 open,1 happy,2 closed,3 dizzy,4 wide,5 sparkle)",
                   "rotation": "lid tilt about glTF local +Z, radians, + = counter-clockwise seen by the viewer"},
    "ctrl_lid_R": {"x": "upper lid 0..1", "y": "lower lid 0..1", "z": "eye shape enum",
                   "rotation": "lid tilt, same convention"},
    "ctrl_mouth": {"x": "shape enum (0 smile,1 o,2 wobbly,3 open smile,4 yawn,5 chew,6 flat,7 pout)",
                   "y": "openness 0..1",
                   "z": "width and curve -1..1: width = MOUTH_W * (1 + 0.35 z); for shape 0 the arc is signed, "
                        "z < -0.33 turns the smile into a frown (see face.mouth_curve)"},
    "ctrl_fx": {"x": "blush 0..1", "y": "freckle level 0..1; values >= 1 are a chase, fract = phase",
                "z": "inner light 0..1"},
    "ctrl_film": {"x": "coverage 0..1", "y": "bulge -1..1",
                  "z": "mode enum (0 calm,1 think,2 sad,3 muted,4 glassy,5 flash,6 beat)"},
}
ENUM_CHANNELS = {("ctrl_lid_L", 2), ("ctrl_lid_R", 2), ("ctrl_mouth", 0), ("ctrl_film", 2)}

FPS = 30
FOOTPRINT = {
    "body_box": {"width": 0.62, "height": 0.77, "z_min": 0.0, "z_max": 0.77},
    "antenna_box": {"width": 0.10, "height": 0.23, "z_min": 0.77, "z_max": 1.00},
    "ground_z": 0.0, "roll_radius": 0.33, "hole_counts_as_hit": True,
}
