"""Tiggy's clips, authored as sparse key poses (creature_anim conventions).

Tiggy is a cocky tiger cub: quick and snappy where the stone was slow, sure of itself. Its timing is a
cat's: a still, coiled anticipation, a snap into the pose in 2 to 4 frames, an overshoot, and a settle;
the tail and the ears follow through after everything (they lag, swing past and settle late). The body
is soft: it squashes into a landing and stretches into a leap, within SQUASH_LIMITS.
Clips are authored for the screen-right side (creature left, +X); every channel of a one-shot clip is
keyed at frame 0 from rest.
"""

import math

import numpy as np
from mathutils import Matrix, Vector

import creature_anim as CA
import tiggy_spec as S


class Clip(CA.Clip):
    spec = S
    own = False   # True for the clips only Tiggy has


def own_clip(*a, **kw):
    c = Clip(*a, **kw)
    c.own = True
    return c


COG_Z = 0.300


# ================================================================ body
def body(c, f, tilt=None, lean=None, turn=None, x=None, y=None, z=None, i="ease", layer="main"):
    """The body about its middle. tilt + rolls the top toward screen right, lean + toward the viewer, turn +
    turns the face toward screen right; x y z move it (meters)."""
    rot = None if tilt is None and lean is None and turn is None else (lean, tilt, turn)
    loc = None if x is None and y is None and z is None else (x, y, z)
    c.k("cog", f, rot=rot, loc=loc, i=i, layer=layer)


def squash(c, f, s, i="ease", layer="sq", wide=None):
    """Squash (s < 1) or stretch (s > 1) on Z, the volume kept across, the feet kept on the floor."""
    lo, hi = S.SQUASH_LIMITS
    assert lo - 1e-9 <= s <= hi + 1e-9, "%s: squash %.3f outside %s" % (c.name, s, S.SQUASH_LIMITS)
    side = wide if wide is not None else 1.0 / math.sqrt(s)
    c.k("cog", f, scale=(side, side, s), loc=(0, 0, -COG_Z * (1.0 - s)), i=i, layer=layer)


def squash_track(c, keys, layer="sq"):
    for f, s, i in keys:
        squash(c, f, s, i=i, layer=layer)


def hop(c, f, h, i="ease", layer="main"):
    c.k("root", f, loc=(0, 0, h), i=i, layer=layer)


def jump(c, f_off, f_top, f_land, h, layer="main"):
    """A ballistic hop: fast off the floor, slow at the top, fast into the landing."""
    hop(c, f_off, 0.0, i="out", layer=layer)
    hop(c, f_top, h, i="in", layer=layer)
    hop(c, f_land, 0.0, layer=layer)


def head(c, f, down=None, tilt=None, turn=None, i="ease", layer="main"):
    """The head over the neck: down + nods the chin down, tilt + cocks the top toward screen right, turn +
    turns the face toward screen right (degrees)."""
    c.k("crown", f, rot=(down, tilt, turn), i=i, layer=layer)


# ---------------------------------------------------------------- the body on the floor in any pose
_SAMPLES = None


def _body_samples():
    global _SAMPLES
    if _SAMPLES is None:
        rng = np.random.default_rng(3)
        d = rng.normal(size=(1500, 3))
        d /= np.linalg.norm(d, axis=1, keepdims=True)
        p, _ = S.march(d)
        _SAMPLES = [Vector((q[0], q[1], q[2] - COG_Z)) for q in p]
    return _SAMPLES


RIG_INFO = None   # creature_anim.RigInfo of the built rig, set by build_tiggy before the clips are built


def _foot_samples():
    pts = []
    for sx in (1.0, -1.0):
        c = Vector((sx * S.FOOT_C[0], S.FOOT_C[1], S.FOOT_C[2]))
        for a in range(0, 360, 20):
            for b in range(-90, 91, 15):
                ra, rb = math.radians(a), math.radians(b)
                p = c + Vector((S.FOOT_R[0] * math.cos(rb) * math.cos(ra), S.FOOT_R[1] * math.cos(rb) * math.sin(ra),
                                S.FOOT_R[2] * math.sin(rb)))
                p.z = max(p.z, S.FOOT_SOLE_Z)
                pts.append(p)
    return pts


def _leg_samples():
    pts = []
    for sx in (1.0, -1.0):
        ank = Vector((sx * S.ANKLE[0], S.ANKLE[1], S.ANKLE[2]))
        hip = Vector((sx * S.HIP[0], S.HIP[1], S.HIP[2]))
        for t in (0.0, 0.5):
            c = ank + (hip - ank) * t
            for a in range(0, 360, 30):
                for b in range(-90, 91, 30):
                    ra, rb = math.radians(a), math.radians(b)
                    pts.append(c + S.LEG_R1 * Vector((math.cos(rb) * math.cos(ra), math.cos(rb) * math.sin(ra),
                                                      math.sin(rb))))
    return pts


_LEG_PTS = _leg_samples()


def keep_on_floor(c, clearance=0.003, rounds=3):
    """Lifts the body wherever its pose would put it, or a foot that is not planted, under the floor (an
    in-between of two floor keys at different tilts, a lean with a squash, a foot let go too early): a
    per-frame lift of the cog on the `floor` layer, nothing where all is clear."""
    info = RIG_INFO
    body_pts = _body_samples()
    feet = _foot_samples()
    N = c.N
    total = [0.0] * (N + 1)
    for _ in range(rounds):
        out = CA.evaluate(c, info)
        lifts = []
        for f in range(N + 1):
            cache = {}
            M = CA._pose_mats(info, out, "cog", f, cache) @ info.rest["cog"].inverted()
            low = min((M @ (p + Vector((0.0, 0.0, COG_Z)))).z for p in body_pts)
            for side in ("L", "R"):
                Mf = CA._pose_mats(info, out, "foot_" + side, f, cache) @ info.rest["foot_" + side].inverted()
                low = min(low, min((Mf @ p).z for p in feet if (p.x > 0) == (side == "L")))
                Ml = CA._pose_mats(info, out, "leg_" + side, f, cache) @ info.rest["leg_" + side].inverted()
                low = min(low, min((Ml @ p).z for p in _LEG_PTS if (p.x > 0) == (side == "L")))
            lifts.append(max(0.0, clearance - low))
        if max(lifts) <= 1e-4:
            break
        total = [t + l for t, l in zip(total, lifts)]
        c.tracks.pop(("cog", "floor", "loc"), None)
        for f, lift in enumerate(total):
            if c.hold_last and f == N:
                break
            c.k("cog", f, loc=(0.0, 0.0, lift), i="linear", layer="floor")


def floor_z(lean=0.0, tilt=0.0, turn=0.0, clearance=0.003):
    """cog z offset that puts the body's lowest point `clearance` over the floor for a lean, tilt and turn."""
    R = CA.world_rot_matrix((lean, tilt, turn))
    low = min((R @ p).z for p in _body_samples())
    return (clearance - low) - COG_Z


# ================================================================ limbs
def arm(c, side, f, raise_=0.0, fwd=0.0, roll=0.0, hand=0.0, hand_fwd=0.0, ls=None, i="ease", layer="main"):
    """raise_ + lifts the paw out and up in the screen plane, fwd + swings it toward the viewer."""
    sg = 1.0 if side == "L" else -1.0
    ls = 1.0 if ls is None else ls
    main = layer == "main"
    c.k("arm_%s_01" % side, f, rot=(roll, -sg * raise_, -sg * fwd), loc=(0, 0, 0) if main else None,
        lscale=(1.0, ls, 1.0) if main else None, i=i, layer=layer)
    c.k("hand_" + side, f, rot=(0.0, -sg * hand, -sg * hand_fwd), lscale=(1.0, 1.0 / ls, 1.0) if main else None,
        i=i, layer=layer)


def arms(c, f, **kw):
    arm(c, "L", f, **kw)
    arm(c, "R", f, **kw)


ARM_WARN = []


def to_body(p, lean=0.0, tilt=0.0, turn=0.0, x=0.0, y=0.0, z=0.0, hop=0.0, sq=1.0, side=1.0):
    """A world point (authored for the left side) where the body has this pose, back in the body's rest frame
    (where arm_to aims): what a paw must reach in the body's frame to touch it. `side` mirrors the pose's
    sideways parts for the right side (an authored-left target mirrored with an asymmetric body pose)."""
    H = Vector((0.0, 0.0, COG_Z))
    R = CA.world_rot_matrix((lean, side * tilt, side * turn))
    w = Vector(p) - H - Vector((side * x, y, z + hop))
    q = R.inverted() @ w
    sx = 1.0 / math.sqrt(sq)
    return tuple(H + Vector((q.x / sx, q.y / sx, q.z / sq)))


def arm_to(c, side, f, target, root=None, bend=0.0, i="ease", layer="main", max_ls=1.9, curl=0.0, body=None,
           clamp=False):
    """The paw's centre to `target` (authored for the left side, in the body's rest frame; with `body`, a dict
    of to_body's pose words, a world point): the shoulder slides to `root` (default its rest), the arm aims
    and stretches, the paw bends `bend` degrees (+ toward the viewer) and curls `curl` degrees (+ the pads
    turned down, as a swipe)."""
    sg = 1.0 if side == "L" else -1.0
    rest_root = Vector(S.ARM_ROOT)
    root = rest_root if root is None else Vector(root)
    slide = root - rest_root
    if slide.length > 0.20 + 1e-9:
        ARM_WARN.append("%s f%d %s: shoulder slides %.3f m" % (c.name, f, side, slide.length))
    if body is not None:
        # the target is a world point for this side: mirror it into the left side's frame
        target = to_body((target[0], target[1], target[2]), side=sg, **body)
    t = Vector(target)
    d = t - root
    hand_part = S.HAND_C - S.ARM_LEN
    if clamp and d.length > hand_part + max_ls * S.ARM_LEN:
        d = d.normalized() * (hand_part + (max_ls - 1e-6) * S.ARM_LEN)   # as far as the little arm goes
    ls = (d.length - hand_part) / S.ARM_LEN
    if not 0.45 <= ls <= max_ls + 1e-9 and not clamp:
        ARM_WARN.append("%s f%d %s: arm stretch %.2f to reach %s from %s" % (
            c.name, f, side, ls, tuple(round(v, 3) for v in target), tuple(round(v, 3) for v in root)))
    ls = min(max(ls, 0.45), max_ls)
    rest = Vector(S.arm_dir(1.0))
    q = rest.rotation_difference(d.normalized())
    e = q.to_euler("XYZ")
    rot = tuple(math.degrees(v) for v in e)
    rot = (rot[0], sg * rot[1], sg * rot[2])
    c.k("arm_%s_01" % side, f, rot=rot, loc=(sg * slide.x, slide.y, slide.z), lscale=(1.0, ls, 1.0), i=i,
        layer=layer)
    # the paw keeps its shape: undo the arm's stretch along its axis
    c.k("hand_" + side, f, rot=(curl, -sg * bend, 0.0), lscale=(1.0, 1.0 / ls, 1.0), i=i, layer=layer)


def arm_rest(c, side, f, i="ease", layer="main"):
    c.k("arm_%s_01" % side, f, rot=(0, 0, 0), loc=(0, 0, 0), lscale=(1, 1, 1), i=i, layer=layer)
    c.k("hand_" + side, f, rot=(0, 0, 0), lscale=(1, 1, 1), i=i, layer=layer)


def arms_rest(c, f, i="ease", layer="main"):
    arm_rest(c, "L", f, i=i, layer=layer)
    arm_rest(c, "R", f, i=i, layer=layer)


def front(x, z, out=0.05):
    """A point `out` meters in front of the body's front surface at (x, z)."""
    p = S.front_point(x, z)
    return (p[0], p[1] - out, p[2])


def shoulder(fwd=0.0, up=0.0, inward=0.0):
    """A shoulder slid round the body (authored for the left side): fwd toward the viewer, up, inward."""
    r = S.ARM_ROOT
    return (r[0] - inward, r[1] - fwd, r[2] + up)


def cross_arms(c, f, i="ease", layer="main", snug=1.0):
    """Arms crossed over the chest, the left forearm in front (a cocky 'I meant to do that')."""
    arm_to(c, "L", f, (-0.025 * snug, -0.318, 0.338), root=shoulder(0.09, 0.02, 0.05), bend=-10.0, curl=25.0, i=i,
           layer=layer)
    arm_to(c, "R", f, (-0.030 * snug, -0.296, 0.302), root=shoulder(0.085, 0.0, 0.05), bend=-10.0, curl=25.0, i=i,
           layer=layer)


def hands_on_hips(c, f, i="ease", layer="main"):
    for side in ("L", "R"):
        arm_to(c, side, f, (0.292, -0.110, 0.238), root=shoulder(0.0, 0.0, 0.0), bend=30.0, curl=-40.0, i=i,
               layer=layer)


def paws_down(c, f, body, spread=0.17, y=-0.27, z=0.050, i="ease", layer="main", root_fwd=0.06):
    """Both front paws on the floor in front of it (a crouch, a stalk, a landing); `body` the body's pose words
    at that frame (to_body)."""
    for side in ("L", "R"):
        arm_to(c, side, f, (spread, y, z), root=shoulder(root_fwd, -0.02, 0.0), bend=-25.0, curl=-35.0, i=i,
               layer=layer, body=body)


def leg(c, side, f, out=0.0, kick=0.0, lift=0.0, foot_up=0.0, foot_roll=0.0, i="ease", layer="main"):
    """Unplanted leg: out + swings the foot outward, kick + toward the viewer, lift raises it."""
    sg = 1.0 if side == "L" else -1.0
    c.k("leg_" + side, f, rot=(-kick, -sg * out, 0.0), loc=(0, 0, lift), i=i, layer=layer)
    c.k("foot_" + side, f, rot=(-foot_up, -sg * foot_roll, 0.0), i=i, layer=layer)


def legs(c, f, **kw):
    leg(c, "L", f, **kw)
    leg(c, "R", f, **kw)


def stand(c, f=0, w=1.0):
    c.plant("L", f, w=w, off=(0, 0, 0))
    c.plant("R", f, w=w, off=(0, 0, 0))


def plant_both(c, f, w=None, off=None, i="ease"):
    for side in ("L", "R"):
        o = None
        if off is not None:
            o = (off[0] * (1 if side == "L" else -1), off[1], off[2])
        c.plant(side, f, w=w, off=o, i=i)


def tiptoe(c, f, deg, i="ease"):
    """Up on its toes: the feet tip about their toes (the heels rise), still planted."""
    lift = 0.07 * math.sin(math.radians(deg))
    for side in ("L", "R"):
        c.k("foot_" + side, f, rot=(deg, 0.0, 0.0), i=i)
    plant_both(c, f, off=(0.0, 0.0, lift), i=i)


def tuck(c, f, amount=1.0, i="ease"):
    """Limbs pulled in (a ball, a curl): legs up under it, arms in against the chest."""
    for side, sg in (("L", 1.0), ("R", -1.0)):
        c.k("leg_" + side, f, loc=(-sg * 0.02 * amount, -0.02 * amount, 0.075 * amount), rot=(-25.0 * amount, 0, 0),
            scale=(1.0 - 0.25 * amount,) * 3, i=i)
        c.k("foot_" + side, f, rot=(-30.0 * amount, 0.0, 0.0), i=i)
    for side in ("L", "R"):
        arm_to(c, side, f, (0.10 + 0.17 * (1 - amount), -0.27 + 0.10 * (1 - amount), 0.30 - 0.10 * (1 - amount)),
               root=shoulder(0.05 * amount, 0.0, 0.03 * amount), bend=-20.0 * amount, curl=30.0 * amount, i=i)


# ================================================================ ears, whiskers
def ear(c, side, f, back=0.0, out=0.0, twist=0.0, i="ease", layer="main"):
    """back + tips the ear back (flattening), out + rolls it out to its side (airplane ears), twist + turns its
    opening outward."""
    sg = 1.0 if side == "L" else -1.0
    c.k("ear_" + side, f, rot=(-back, sg * out, sg * twist), i=i, layer=layer)


EAR_POSES = {
    "up": (0.0, 0.0, 0.0),
    "perk": (-10.0, -8.0, -6.0),       # forward, keen
    "alert": (-6.0, -4.0, 10.0),       # up, openings a little out
    "flat": (38.0, 48.0, 20.0),        # airplane ears: startled, cross, hunting low
    "back": (40.0, 14.0, 6.0),         # pinned back: sheepish, wincing
    "droop": (-6.0, 34.0, 12.0),       # sad, sleepy
    "smug": (8.0, 14.0, 14.0),         # relaxed out a little: pleased with itself
}


def ears(c, f, pose="up", side="both", i="ease", layer="main", k=1.0):
    b, o, t = EAR_POSES[pose] if isinstance(pose, str) else pose
    for s in (("L", "R") if side == "both" else (side,)):
        ear(c, s, f, back=b * k, out=o * k, twist=t * k, i=i, layer=layer)


def ear_flick(c, side, f, amp=22.0, layer="flick"):
    """A quick twitch: the ear flicks back and out in two frames and springs back with a small rebound."""
    ear(c, side, f, 0, 0, 0, layer=layer)
    ear(c, side, f + 2, back=amp * 0.6, out=amp, twist=amp * 0.4, i="out", layer=layer)
    ear(c, side, f + 5, back=-amp * 0.12, out=-amp * 0.2, twist=0.0, layer=layer)
    ear(c, side, f + 9, 0, 0, 0, layer=layer)


def whiskers(c, f, up=0.0, fwd=0.0, i="ease", layer="main"):
    for side, sg in (("L", 1.0), ("R", -1.0)):
        c.k("whisker_" + side, f, rot=(0.0, -sg * up, -sg * fwd), i=i, layer=layer)


# ================================================================ the tail
TAIL_REST = [Vector(p) for p in S.TAIL_PTS]
TAIL_LEN = [(TAIL_REST[k + 1] - TAIL_REST[k]).length for k in range(5)]


def _rest_dir(k):
    return (TAIL_REST[k + 1] - TAIL_REST[k]).normalized()


def _euler_deg(m3):
    e = m3.to_euler("XYZ")
    return (math.degrees(e.x), math.degrees(e.y), math.degrees(e.z))


def tail_to(c, f, pts, i="ease", layer="main"):
    """Lays the tail through `pts` (5 points after its root, in the body's rest frame: where they would be
    with the body at rest): each bone aimed at its point, lengths kept."""
    p = TAIL_REST[0].copy()
    prev = Matrix.Identity(3)
    for k in range(5):
        want = (Vector(pts[k]) - p).normalized()
        q = _rest_dir(k).rotation_difference(want)
        Wk = q.to_matrix()
        Rk = prev.inverted() @ Wk
        c.k(S.TAIL_BONES[k], f, rot=_euler_deg(Rk), i=i, layer=layer)
        prev = Wk
        p = p + want * TAIL_LEN[k]


def tail_shape(up=0.0, swing=0.0, curl=0.0, tip=0.0, out=0.0):
    """Points for tail_to from a few words: the tail leaves its root at `up` degrees over the horizontal, swung
    `swing` degrees from straight back toward its right (screen left; 0 straight back, 90 out to its right
    side, -90 to its left), each joint bending `curl` degrees in the tail's own plane (+ curling up and in),
    the last two bones bending `tip` more; `out` leans the curl plane outward (degrees)."""
    a = math.radians(up)
    s = math.radians(swing)
    d = Vector((-math.sin(s) * math.cos(a), math.cos(s) * math.cos(a), math.sin(a)))
    side = Vector((0.0, 0.0, 1.0)).cross(d)
    if side.length < 1e-6:
        side = Vector((1.0, 0.0, 0.0))
    side.normalize()
    axis = side
    if out:
        axis = Matrix.Rotation(math.radians(out), 3, d) @ side
    pts = []
    p = TAIL_REST[0].copy()
    for k in range(5):
        p = p + d * TAIL_LEN[k]
        pts.append(p.copy())
        bend = curl + (tip if k >= 2 else 0.0)
        d = Matrix.Rotation(math.radians(-bend), 3, axis) @ d
    return pts


def tail(c, f, i="ease", layer="main", **kw):
    tail_to(c, f, tail_shape(**kw), i=i, layer=layer)


# the moods' shapes: five points after the root, in the body's rest frame, laid out so the tail reads from in
# front (out on its right side, screen left facing right), its lengths kept by tail_to. None reaches out past
# x -0.47: the window is 1.2 m wide, and a gait turns the body 25 degrees into its travel (REACH_MAX)
TAIL = {
    "rest": [tuple(p) for p in S.TAIL_PTS[1:]],                                       # a relaxed J up its side
    "proud": [(-0.16, 0.25, 0.20), (-0.28, 0.25, 0.27), (-0.37, 0.22, 0.38), (-0.39, 0.18, 0.50),
              (-0.31, 0.14, 0.58)],                                                    # up high, the tip curled over
    "happy": [(-0.15, 0.26, 0.17), (-0.27, 0.27, 0.21), (-0.37, 0.24, 0.29), (-0.42, 0.19, 0.39),
              (-0.41, 0.13, 0.50)],
    "swish": [(-0.16, 0.25, 0.17), (-0.27, 0.25, 0.22), (-0.36, 0.22, 0.30), (-0.43, 0.17, 0.39),
              (-0.45, 0.11, 0.50)],                                                    # out to its side and up, flicking
    "low": [(-0.14, 0.27, 0.13), (-0.25, 0.32, 0.08), (-0.36, 0.31, 0.06), (-0.43, 0.25, 0.06),
            (-0.45, 0.16, 0.08)],                                                      # dragging: sad, sheepish
    "level": [(-0.14, 0.27, 0.13), (-0.25, 0.31, 0.085), (-0.35, 0.30, 0.075), (-0.43, 0.25, 0.13),
              (-0.45, 0.19, 0.25)],                                                    # low, the tip hooked up: stalking
    "puffed": [(-0.13, 0.23, 0.27), (-0.22, 0.22, 0.37), (-0.28, 0.20, 0.48), (-0.31, 0.18, 0.60),
               (-0.32, 0.16, 0.72)],                                                   # straight up, stiff
    "question": [(-0.16, 0.25, 0.21), (-0.28, 0.24, 0.29), (-0.36, 0.21, 0.40), (-0.37, 0.17, 0.53),
                 (-0.28, 0.13, 0.55)],                                                 # up, the tip hooked
    "nose": [(-0.17, 0.23, 0.22), (-0.29, 0.22, 0.31), (-0.36, 0.13, 0.41), (-0.33, 0.00, 0.50),
             (-0.20, -0.22, 0.50)],                                                    # asleep: its tip over its nose
    "down": [(-0.10, 0.22, 0.08), (-0.14, 0.26, -0.04), (-0.17, 0.28, -0.16), (-0.19, 0.28, -0.28),
             (-0.20, 0.27, -0.40)],                                                    # hanging straight down (held)
    "strut": [(-0.17, 0.25, 0.22), (-0.29, 0.24, 0.31), (-0.38, 0.21, 0.43), (-0.42, 0.17, 0.56),
              (-0.36, 0.13, 0.67)],                                                    # strutting: tall, the tip curled in
    "hang": [(-0.12, 0.25, 0.08), (-0.20, 0.28, 0.00), (-0.29, 0.28, -0.03), (-0.37, 0.24, 0.02),
             (-0.40, 0.19, 0.11)],                                                     # held: hanging, hooked up its side
    "crouch": [(-0.15, 0.22, 0.12), (-0.27, 0.20, 0.07), (-0.37, 0.12, 0.07), (-0.41, 0.02, 0.12),
               (-0.40, -0.06, 0.23)],                                                  # turned to its prey: low round its side, the tip hooked up
    "behind": [(-0.08, 0.29, 0.21), (-0.12, 0.40, 0.24), (-0.14, 0.50, 0.30), (-0.15, 0.56, 0.39),
               (-0.14, 0.59, 0.50)],                                                   # straight out behind it (a turn between moods)
    "stream": [(-0.15, 0.24, 0.18), (-0.26, 0.24, 0.20), (-0.36, 0.18, 0.25), (-0.41, 0.10, 0.33),
               (-0.42, 0.02, 0.43)],                                                   # streaming behind a leap
    "wrap": [(-0.15, 0.22, 0.14), (-0.28, 0.14, 0.11), (-0.33, 0.01, 0.10), (-0.29, -0.12, 0.10),
             (-0.18, -0.21, 0.10)],                                                    # round its feet, sitting
}


def tail_mood(c, f, mood, i="ease", layer="main"):
    tail_to(c, f, TAIL[mood], i=i, layer=layer)


def tail_swish(c, f0, f1, amp=14.0, period=20, layer="swish", loop=False, axis=2):
    """A wave down the tail: each bone swings a little later and wider than the one before (follow-through)."""
    for k, b in enumerate(S.TAIL_BONES):
        a = amp * (0.45 + 0.22 * k)
        ph = -0.9 * k
        if loop:
            osc(c, b, "rot", axis, a, period, f0=0, f1=c.N, phase=ph, layer=layer)
        else:
            c.k(b, f0, rot=(0, 0, 0), layer=layer)
            osc(c, b, "rot", axis, a, period, f0=f0 + 2, f1=f1 - 2, phase=ph, layer=layer)
            if f1 <= c.N:
                c.k(b, f1, rot=(0, 0, 0), layer=layer)


def tail_follow(c, gain=1.0, freq=2.6, zeta=0.32):
    """The tail lags the body and each bone lags the one before: overlap and follow-through. Rises when the
    body drops, whips after a turn, swings after a tilt."""
    up = [("root", "loc", 2, -320.0), ("cog", "loc", 2, -320.0)]
    c.drag("tail_01", "rot", 0, [(b, g, k, -w) for b, g, k, w in up], freq * 1.2, zeta, 0.6 * gain)
    c.drag("tail_01", "rot", 2, [("cog", "rot", 2, 1.0), ("cog", "rot", 1, 0.6)], freq * 1.2, zeta, 0.5 * gain)
    for k in range(1, 5):
        b, parent = S.TAIL_BONES[k], S.TAIL_BONES[k - 1]
        for comp in (0, 2):
            c.drag(b, "rot", comp, [(parent, "rot", comp, 1.0)], freq * (1.0 + 0.12 * k), zeta,
                   (0.30 + 0.06 * k) * gain)


def ear_follow(c, gain=1.0):
    """The ears flop a little after the head: they dip as it rises, lift as it lands, swing after a turn."""
    for side, sg in (("L", 1.0), ("R", -1.0)):
        c.drag("ear_" + side, "rot", 0, [("root", "loc", 2, 260.0), ("cog", "loc", 2, 260.0),
                                         ("crown", "rot", 0, -0.5)], 5.5, 0.30, 0.55 * gain, clamp=(-30, 40))
        c.drag("ear_" + side, "rot", 1, [("crown", "rot", 1, 1.0), ("cog", "rot", 1, 0.8)], 5.0, 0.32,
               0.6 * gain)


def puff(c, f, amount, i="ease"):
    """Startled: the tail bristles (a uniform swell of tail_01 the clip bakes, ctrl_tail.y for the shader)."""
    s = 1.0 + 0.22 * amount
    c.k("tail_01", f, scale=(s, s, s), i=i, layer="puff")
    c.ctrl("ctrl_tail", f, (None, amount, None), i)


# ================================================================ face
def gaze(c, f, x=None, y=None, pupil=None, wet=None, i="ease"):
    if x is not None or y is not None or wet is not None:
        c.ctrl("ctrl_gaze", f, (x, y, wet), i)
    if pupil is not None:
        c.k("ctrl_gaze", f, lscale=(pupil, None, None), i=i)


def lids(c, f, up=None, low=None, shape=None, brow=None, side="both", i="ease"):
    """brow + = worried (inner corners up), brow - = cocky or fierce."""
    for s in (("L", "R") if side == "both" else (side,)):
        if up is not None or low is not None or shape is not None:
            c.ctrl("ctrl_lid_" + s, f, (up, low, shape), i)
        if brow is not None:
            c.k("ctrl_lid_" + s, f, lrot=(0.0, 0.0, -brow if s == "L" else brow), i=i)


def blink(c, f, base=0.0, dur=5, side="both"):
    lids(c, f, up=base, side=side, i="in")
    lids(c, f + 2, up=1.0, side=side, i="out")
    lids(c, f + dur, up=base, side=side)


def mouth(c, f, shape=None, open_=None, width=None, i="ease"):
    c.ctrl("ctrl_mouth", f, (shape, open_, width), i)


def fx(c, f, blush=None, glint=None, shine=None, i="ease"):
    """blush (cheeks), glint (a sheen on the fur; >= 1 a sweep), shine (the eyes catch the light)."""
    c.ctrl("ctrl_fx", f, (blush, glint, shine), i)


RELAXED, PROUD, SWISH, PUFFED, WRAPPED, LOW, LASH = range(7)
OPEN, HAPPY, CLOSED, DIZZY, WIDE, SPARKLE = range(6)
SMILE, O, WOBBLY, OPEN_SMILE, YAWN, CHEW, FLAT, POUT, ROAR = range(9)


def mood(c, f, mode=None, swish=None, puff_=None, i="ease"):
    """ctrl_tail: the tail's mood for the runtime (and the puff for the shader)."""
    c.ctrl("ctrl_tail", f, (swish, puff_, mode), i)


def smug(c, f, side_glance=0.35, i="ease"):
    """Pleased with itself: lids half down, brows cocky, a sly smile, a glance to the side."""
    lids(c, f, up=0.42, low=0.12, shape=OPEN, brow=-7.0, i=i)
    gaze(c, f, side_glance, 0.05, pupil=0.8, i=i)
    mouth(c, f, shape=SMILE, open_=0.0, width=0.55, i=i)


def keen(c, f, x=0.0, y=0.0, i="ease"):
    """Eyes locked on something: wide pupils, lids up, the brows down."""
    lids(c, f, up=0.0, low=0.15, shape=OPEN, brow=-5.0, i=i)
    gaze(c, f, x, y, pupil=1.45, i=i)
    mouth(c, f, shape=FLAT, open_=0.0, width=-0.3, i=i)


def rest_pose(c, f=0):
    """Every bone at rest on the main layer (a one-shot starts from rest; later keys at f win)."""
    for name, parent, head_, tail_, deform in S.BONES:
        if name == "root":
            c.k("root", f, loc=(0, 0, 0))
        elif not name.startswith("ctrl_"):
            c.k(name, f, loc=(0, 0, 0), rot=(0, 0, 0), scale=(1, 1, 1), lscale=(1, 1, 1))


def rest_face(c, f=0, i="ease", blush=0.2):
    if f == 0 and not c.loop:
        rest_pose(c, 0)
        # the side layers start at rest too (look, squash, puff, sway)
        c.k("crown", 0, rot=(0, 0, 0), layer="look")
        c.k("cog", 0, scale=(1, 1, 1), loc=(0, 0, 0), layer="sq")
        c.k("tail_01", 0, scale=(1, 1, 1), layer="puff")
    lids(c, f, up=0.0, low=0.0, shape=OPEN, brow=0.0, i=i)
    mouth(c, f, shape=SMILE, open_=0.0, width=0.0, i=i)
    gaze(c, f, 0.0, 0.0, pupil=1.0, wet=0.0, i=i)
    fx(c, f, blush=blush, glint=0.0, shine=0.0, i=i)
    mood(c, f, mode=RELAXED, swish=0.3, puff_=0.0, i=i)


# ================================================================ shared motion helpers
def osc(c, bone, group, comp, amp, period, f0=0, f1=None, phase=0.0, layer="osc", env=None, base=None):
    """Sine keyed at quarter periods, Catmull-Rom between."""
    f1 = c.N if f1 is None else f1
    q = period / 4.0
    n = int(round((f1 - f0) / q))
    for k in range(n + 1):
        f = f0 + k * q
        if f > f1 + 1e-6:
            break
        a = amp * (env(f) if env else 1.0)
        val = a * math.sin(2 * math.pi * k / 4.0 + phase)
        if base is not None:
            val += base
        if group in ("scale", "lscale"):
            val += 1.0
        vec = [None, None, None]
        vec[comp] = val
        c.k(bone, f, **{group: tuple(vec), "i": "smooth", "layer": layer})


def decay(f0, length):
    return lambda f: max(0.0, 1.0 - (f - f0) / float(length))


def look(c, f, x, y, turn=None, tilt=None, i="ease", lag=2):
    """The eyes lead, the head follows a couple of frames later (a cat's head is quick)."""
    gaze(c, f, x, y, i="snap" if i == "ease" else i)
    if turn is not None or tilt is not None:
        head(c, f + lag, turn=turn, tilt=tilt, i=i, layer="look")


def limb_follow(c, gain=1.0):
    """The little arms lag the body: they droop as it rises, fling up as it lands, swing after a tilt."""
    up_l = [("root", "loc", 2, -420.0), ("cog", "loc", 2, -420.0)]
    up_r = [("root", "loc", 2, 420.0), ("cog", "loc", 2, 420.0)]
    c.drag("arm_L_01", "rot", 1, up_l, 5.5, 0.38, gain)
    c.drag("arm_R_01", "rot", 1, up_r, 5.5, 0.38, gain)
    c.drag("arm_L_01", "rot", 1, [("cog", "rot", 1, 1.0)], 5.0, 0.38, 0.7 * gain)
    c.drag("arm_R_01", "rot", 1, [("cog", "rot", 1, 1.0)], 5.0, 0.38, 0.7 * gain)
    c.drag("hand_L", "rot", 1, [("arm_L_01", "rot", 1, 1.0)], 7.0, 0.4, 0.4 * gain)
    c.drag("hand_R", "rot", 1, [("arm_R_01", "rot", 1, 1.0)], 7.0, 0.4, 0.4 * gain)


def cheek_follow(c, gain=1.0):
    """The cheek ruffs jiggle after a landing or a shake."""
    for side, sg in (("L", 1.0), ("R", -1.0)):
        c.drag("cheek_" + side, "rot", 1, [("crown", "rot", 1, 1.0), ("root", "loc", 2, 200.0 * sg)], 7.0, 0.3,
               0.4 * gain, clamp=(-12, 12))


def follow(c, tail_gain=1.0, ear_gain=1.0, limb_gain=0.8):
    tail_follow(c, tail_gain)
    ear_follow(c, ear_gain)
    if limb_gain:
        limb_follow(c, limb_gain)
    cheek_follow(c)


# ================================================================ registry
# the jelly's 45 clips (src/motion/meta.rs DEFAULTS): Tiggy keeps their names, frames, loops and layers so the
# behaviour's timings (antics, the ta-da, the swap) and the motion engine's table hold for it too
SHARED_FRAMES = {
    "idle_breathe": 90, "idle_lookaround": 72, "walk_waddle": 24, "roll_loop": 16, "dizzy": 45, "sleep_enter": 60,
    "sleep_loop": 120, "sleepy_yawn": 60, "pet_loop": 40, "grabbed_kick": 30, "grabbed_dangle": 60,
    "fall_tumble": 20, "land_bounce": 24, "cling_wall_loop": 60, "wall_hop_down": 24, "hang_top_loop": 60,
    "hang_snap_drop": 30, "chase_hoop_jump": 36, "eat_berry": 84, "play_marble": 120, "suds_hiccup": 48,
    "think_loop": 90, "proud_bubble": 54, "sad_droop": 45, "nudge_knock": 30, "surprised_pop": 24,
    "dance_loop": 240, "quiet_call_loop": 120, "focus_loop": 180, "recolor_wash": 48, "idle_stretch": 75,
    "idle_wave": 60, "idle_sneeze": 66, "idle_peek": 84, "idle_hop": 36, "idle_hum": 120, "idle_trip": 78,
    "idle_balance": 90, "idle_slow_blink": 54, "idle_check_time": 72, "come_back_tada": 40, "hide_burrow": 30,
    "hide_dive": 24, "peek_loop": 120, "peek_side_loop": 90,
}
# the slots the engine already fills with a kind's own clip where it has one (src/motion/director.rs): Tiggy's
# clips under those names play there with no engine change
SLOT_FRAMES = {"fall_brace": 8, "watch_glance": 45}
# off the floor for part of the clip: feet may leave it, the body may go under it (the runtime places it)
AIRBORNE = {"roll_loop", "grabbed_kick", "grabbed_dangle", "fall_tumble", "cling_wall_loop", "wall_hop_down",
            "hang_top_loop", "hang_snap_drop", "hide_burrow", "hide_dive", "peek_side_loop", "peek_loop",
            "fall_brace", "grabbed_cool", "grabbed_flail"}
NO_SKATE = AIRBORNE | {"idle_sneeze", "play_marble", "land_bounce", "walk_waddle", "strut", "prowl", "gallop", "gallop_drop", "gallop_rise", "gallop_skid", "pounce", "pounce_catch", "stalk_crouch", "tail_chase",
                       "land_overdo", "idle_trip", "chase_hoop_jump", "dance_loop", "come_back_tada",
                       "stretch_cat", "surprised_pop", "idle_hop", "land_cat", "butt_wiggle", "sleep_curl",
                       "wake_up", "sleep_enter", "sleep_loop", "idle_balance", "idle_peek", "strut_lap", "swat",
                       # its play with its toys (tiggy_clips_toys.py): pounces, hops, on its back
                       "yarn_notice", "yarn_pounce", "yarn_bat", "yarn_kick", "feather_notice", "feather_leap",
                       "feather_swats", "feather_sneeze", "feather_trophy"}

# the events the jelly's engine knows keep their names; these are new (the runtime ignores what it does not know)
EVENTS = {
    "known": ["impact", "push_off", "land", "snap", "launch", "through_hoop", "film_formed", "branch",
              "berry_grab", "berry_toss", "berry_in_mouth", "swallow", "film_flash", "burp_bubble", "hiccup",
              "foam_drop", "bubble_grow", "proud_bubble_spawn", "drip", "knock", "film_pop", "jump", "beat",
              "wipe_start", "shake", "bat", "through_hole", "on_loop", "drop", "chase", "sneeze", "tada"],
    "new": {
        "dust_puff": "a small puff of dust at its feet (a pounce's landing, a superhero landing): at the ground "
                     "under the cog",
        "squeak": "the tiny roar comes out as a squeak (a sound; none yet): socket_mouth",
        "roar": "the fierce pose after the squeak, all show (a sound; none yet)",
        "pounce": "it leaves the floor at the pointer (pounce): the runtime may carry its root toward the "
                  "pointer while its feet are off the floor",
        "tap": "a paw taps something (the pebble in knock_off, the pointer): socket_hand_L",
        "pebble_drop": "the pebble goes over the edge (knock_off): the runtime may let it fall on",
        "lick": "a lick of its paw (groom_paw)",
        "snore": "a tiny snore in its sleep: a small z over its head (socket_bubble)",
        "sparkle": "a few sparkles over its head (socket_bubble): a flex, a ta-da",
        "chomp": "it catches its own tail (tail_chase)",
    },
    "film_events": "the jelly's film_* events keep their frames so the engine's timing holds; Tiggy has no film: "
                   "film_flash is a glint of its fur, film_pop a pop, film_formed nothing",
}

ROLES = {}
import os as _os
PARTIAL = bool(_os.environ.get("TIGGY_PARTIAL"))


def build_all():
    import tiggy_clips_antics as AT
    import tiggy_clips_core as CO
    import tiggy_clips_gallop as GA
    import tiggy_clips_idle as ID
    import tiggy_clips_own as OW
    import tiggy_clips_play as PL
    import tiggy_clips_toys as TY
    fns = CO.CORE + AT.ANTICS + OW.OWN + PL.PLAY + ID.IDLE
    GAITS.update(GA.GAITS)
    clips = [fn() for fn in fns]
    shared = [c for c in clips if not c.own]
    if not PARTIAL:
        missing = set(SHARED_FRAMES) - {c.name for c in shared}
        assert not missing, "the jelly's clips Tiggy lacks: %s" % sorted(missing)
    for c in clips:
        if c.name not in AIRBORNE:
            keep_on_floor(c)
    # its gallop and its ways in and out of it: built after too (a paw aimed at the ground with the body where
    # the floor keeper lifts it)
    clips += GA.build(keep_on_floor, RIG_INFO)
    # its play with its toys: built after (a paw aimed at the toy aimed with the body where the floor keeper
    # lifts it), then the toy's path through each, from where the body has its paws once the body is final
    clips += TY.build(keep_on_floor)
    names = [c.name for c in clips]
    assert len(set(names)) == len(names), "a clip name twice"
    print("\n".join(ARM_WARN))
    assert not ARM_WARN, "arms that cannot reach:\n  " + "\n  ".join(ARM_WARN)
    off = TY.bake_all(clips, RIG_INFO)
    print("\n".join(off))
    assert not off, "a toy not where it is touched:\n  " + "\n  ".join(off)
    lint = [m for c in clips for m in lint_first_keys(c)]
    assert not lint, "channels first keyed off rest:\n  " + "\n  ".join(lint)
    for c in clips:
        if not c.own:
            for ev, f in SHARED_EVENTS.get(c.name, {}).items():
                assert c.events.setdefault(ev, f) == f, "%s: event %s moved from frame %d" % (c.name, ev, f)
            assert c.name in SHARED_FRAMES, "%s is not one of the jelly's clips: mark it own" % c.name
            assert c.N == SHARED_FRAMES[c.name], (c.name, c.N)
        else:
            assert c.name not in SHARED_FRAMES, c.name
            if c.name in SLOT_FRAMES:
                assert c.N == SLOT_FRAMES[c.name], (c.name, c.N)
        if c.hold_last:
            last = max(k[0] for lst in c.tracks.values() for k in lst)
            assert last <= c.N - 1, "%s: hold clip keys must stop at N-1" % c.name
        ROLES[c.name] = "tiggy" if c.own else "shared"
    return [c for c in clips if c.priority == 1] + [c for c in clips if c.priority == 2]


def lint_first_keys(c):
    """One-shots: a channel first keyed after frame 0 must start from rest (returns what does not)."""
    out = []
    if c.loop:
        return out
    for (bone, layer, group), keys in c.tracks.items():
        for comp in range(3):
            kk = sorted((f, v[comp]) for f, v, _ in keys if v[comp] is not None)
            if kk and kk[0][0] > 0 and abs(kk[0][1] - CA.GROUP_DEFAULT[group]) >= 1e-6:
                out.append("%s: %s %s %s[%d] first keyed at frame %g with %.3f; key frame 0 explicitly" % (
                    c.name, bone, layer, group, comp, kk[0][0], kk[0][1]))
    return out


# ================================================================ sitting and lying
def sit(c, f, lean=0.0, tilt=0.0, turn=0.0, i="ease", feet=(0.02, -0.075), toes=-35.0, layer="main"):
    """Sitting on its bottom: the body down on the floor, the feet stuck out in front, soles up."""
    body(c, f, tilt=tilt, lean=lean, turn=turn, x=0.004 * tilt, y=0.0, z=floor_z(lean, tilt, turn), i=i, layer=layer)
    plant_both(c, f, w=1.0, off=(feet[0], feet[1], 0.004), i=i)
    for side in ("L", "R"):
        c.k("foot_" + side, f, rot=(toes, 0.0, 0.0), i=i, layer=layer)


# the gaits (meta "gaits"): stride, frames a loop, speed at 1x
GAITS = {
    "walk_waddle": {"frames": 24, "stride_m": 0.10, "steps_per_loop": 2, "speed_m_s": 0.25,
                    "note": "its everyday walk: a confident bouncy trot, the tail up"},
    "strut": {"frames": 32, "stride_m": 0.10, "steps_per_loop": 2, "speed_m_s": 0.1875,
              "note": "showing off: chest out, chin up, eyes half shut, a swagger, the tail high and curled"},
    "prowl": {"frames": 40, "stride_m": 0.07, "steps_per_loop": 2, "speed_m_s": 0.105,
              "note": "sneaking: low, on tiptoe, each paw set down slowly, the tail level, eyes on its prey"},
    "stalk_crouch": {"frames": 40, "stride_m": 0.05, "steps_per_loop": 2, "speed_m_s": 0.075,
                     "note": "creeping at the pointer, belly low (the pounce game)"},
}   # and its gallop's (tiggy_clips_gallop.GAITS), added by build_all

# where the engine could play Tiggy's own clips (a proposal for the motion engine: src/motion/director.rs)
DIRECTOR_SLOTS = {
    "fall_brace": "Brace: falling, the last 0.2 s before the floor (already played where the asset has it)",
    "land_cat": "LandHeavy: a landing at 6 m/s or more, on its feet in a superhero pose",
    "land_overdo": "after land_cat now and then (1 in 3), and always at 10 m/s or more (DustOff's place)",
    "grabbed_cool": "GrabbedDangle's place: held, carried slowly (it plays it cool)",
    "grabbed_flail": "Panic (GrabbedPanicLoop's place): carried fast or shaken, until carried slowly for 0.8 s",
    "sleep_curl": "SleepTurn: asleep 40 s, then every 35 to 80 s (starts and ends in sleep_loop's pose)",
    "wake_up": "WakeUp (WakeShy's place): waking, from sleep_loop's pose",
    "stalk_crouch": "the pounce game (docs/creature.md, Chase the pointer): creeping at the jiggling pointer",
    "butt_wiggle": "the pounce game: the wiggle before the leap, 0.4 to 1.2 s",
    "pounce": "the pounce game: the leap, its launch on the event `pounce`, the root carried toward the pointer",
    "pounce_catch": "the pounce game in Catch mode: from the pounce's landing, when it landed holding the pointer "
                    "(starts in the pounce's landing pose, its frame 16)",
    "strut": "a walk now and then when it is pleased (Done, petted): gaits.strut",
    "prowl": "a walk toward the pointer before the stalk, or at night: gaits.prowl",
    "gallop": "in a hurry, on all fours, in place of the roll: gaits.gallop",
    "gallop_drop": "onto all fours from its walk or its rest, into the gallop (ends in its frame 4): gaits.gallop_drop",
    "gallop_rise": "back up onto its hind legs as the gallop slows to a walk (ends in the walk's first frame): "
                   "gaits.gallop_rise",
    "gallop_skid": "stopped dead in a gallop: a skid on four paws, then up, turned back to you",
    "tiny_roar": "an antic: Sneeze's other act (66 frames)",
    "ear_twitch": "an overlay fidget, idle or asleep (ears only)",
    "tail_chase": "an antic: Trip's other act (78 frames)",
    "groom_paw": "an idle fidget (IdlePolish's place)",
    "knock_off": "an antic: Balance's other act (90 frames), staring at you as it pushes the pebble off",
    "flex": "an antic: Wave's other act (60 frames), at the pointer",
    "stretch_cat": "an antic: Stretch's other act (75 frames)",
    "strut_lap": "an antic: PeekAround's other act (84 frames)",
    "swat": "the pounce game: the pointer in reach of its paw while it waits coiled",
    "watch_glance": "the MeetingSoon reaction, on the overlay (already played where the asset has it)",
    "yawn_big": "SleepyYawn's partner, and the Sleepy reaction",
    # its idle scenes (tiggy_clips_idle.py): a fidget at rest now and then, each once from its rest back to it
    "snub_turn": "an idle scene among the fidgets: the snub, its head turned away from you, an eye peeking back",
    "sniff_stink": "an idle scene among the fidgets: its own paw sniffed, the stink face, a suspicious look at you",
    "crab_hop": "an idle scene among the fidgets: spooked by nothing, two sideways bounces and a stamp (dust_puff)",
    "knead_biscuits": "an idle scene among the fidgets: kneading in bliss, caught, turned into a boxer's one-two",
    "fly_snap": "an idle scene among the fidgets: a fly only it sees, a clap (pat) that misses, a snap that does not",
    "loaf_doze": "an idle scene among the fidgets: settled into a loaf, nodding off, jerked awake twice; not under a "
                 "focus or a call (it shuts its eyes)",
    "tail_scold": "an idle scene among the fidgets: its tail acting up, a glare, a tickle, grabbed and told off",
}

# the jelly's events on the shared clips, at the same frames (src/motion/meta.rs DEFAULTS)
SHARED_EVENTS = {
    "land_bounce": {"impact": 0}, "wall_hop_down": {"push_off": 5, "land": 15}, "hang_snap_drop": {"snap": 1},
    "chase_hoop_jump": {"launch": 7, "through_hoop": 14, "land": 21, "film_formed": 30, "branch": 36},
    "eat_berry": {"berry_grab": 16, "berry_toss": 23, "berry_in_mouth": 27, "swallow": 56, "film_flash": 62,
                  "burp_bubble": 73},
    "play_marble": {"bat": 13, "through_hole": 24, "on_loop": 50, "drop": 76, "chase": 106},
    "suds_hiccup": {"hiccup_1": 7, "hiccup_2": 18, "foam_drop": 33},
    "proud_bubble": {"bubble_grow": 19, "proud_bubble_spawn": 31}, "sad_droop": {"drip": 40},
    "nudge_knock": {"knock_1": 15, "knock_2": 19}, "surprised_pop": {"film_pop": 2, "jump": 3, "land": 12},
    "dance_loop": {"beat": 0}, "recolor_wash": {"film_pop": 14, "wipe_start": 15, "shake": 22},
    "idle_stretch": {"shake": 52}, "idle_sneeze": {"sneeze": 26}, "idle_hop": {"jump": 8, "land": 19},
    "come_back_tada": {"tada": 9},
}


# ================================================================ key poses (shared by several clips)
CURL = dict(tilt=80.0, lean=4.0)
CURL_X = -0.07   # rolled onto its side the ball is wider than tall: drawn back to the middle of its window


def curl_pose(c, f, i="ease", breath=0.0):
    """Asleep curled up on its side, the head to screen right on its paws, legs tucked, the tail's tip over
    its nose."""
    body(c, f, z=floor_z(CURL["lean"], CURL["tilt"]) + breath, x=CURL_X, i=i, **CURL)
    head(c, f, down=6.0, tilt=-14.0, turn=-6.0, i=i)
    tuck(c, f, 1.0, i=i)
    for side in ("L", "R"):
        arm_to(c, side, f, (0.05, -0.30, 0.40), root=shoulder(0.08, 0.04, 0.04), bend=-30.0, curl=50.0, i=i)
    tail_mood(c, f, "nose", i=i)
    ears(c, f, "droop", k=0.6, i=i)
    plant_both(c, f, w=0.0, off=(0, 0, 0), i=i)
    for side in ("L", "R"):
        c.k("foot_" + side, f, rot=(-30.0, 0.0, 0.0), i=i)


def crouch_pose(c, f, depth=1.0, lean=24.0, i="ease", head_down=-26.0, paws=True, tail_="level"):
    """Low and coiled, the front paws on the floor, the head up and the eyes on its prey; returns the body's
    pose words."""
    B = dict(lean=lean * depth, z=-0.10 * depth, y=-0.03 * depth)
    body(c, f, i=i, **B)
    head(c, f, down=head_down * depth, i=i)
    if paws:
        paws_down(c, f, B, spread=0.15, y=-0.31, z=0.05, i=i)
    if tail_:
        tail_mood(c, f, tail_, i=i)
    return B


def arms_up(c, f, i="ease", curl=-20.0, bend=10.0, side="both", z=0.50, x=0.42):
    """Arms flung up and out in a V beside the big head (they cannot reach over it)."""
    for s_ in (("L", "R") if side == "both" else (side,)):
        arm_to(c, s_, f, (x, -0.12, z), root=shoulder(0.0, 0.07, 0.0), curl=curl, bend=bend, i=i, clamp=True)


def flex_pose(c, f, i="ease", k=1.0):
    """Showing off its muscles: both arms out and up, the paws curled in, chest out."""
    for side in ("L", "R"):
        arm_to(c, side, f, (0.42, -0.12, 0.50), root=shoulder(0.0, 0.07, -0.01), bend=30.0 + 40.0 * k, curl=50.0 * k,
               i=i, clamp=True)
    body(c, f, lean=-6.0, i=i)


def hero_pose(c, f, i="ease", lean=24.0, turn=32.0, depth=1.0):
    """The superhero landing, turned three quarters toward screen right so it reads from the desktop: low,
    its far paw (left) planted on the floor ahead of it, its near arm (right) flung back and up behind it in
    the screen's plane, the far foot forward and the near one back up on its toes (a knee down), the head
    turned back to the viewer, chin up. Returns the body's pose words."""
    B = dict(lean=lean, tilt=-5.0, turn=turn, z=-0.085 * depth)
    body(c, f, i=i, **B)
    head(c, f, down=-20.0, tilt=8.0, turn=-0.8 * turn, i=i)
    arm_to(c, "L", f, (0.30, -0.16, 0.04), root=shoulder(0.07, -0.02, 0.0), bend=-20.0, curl=-45.0, i=i, body=B,
           clamp=True)
    # authored for the left side: the world point (-0.38, -0.10, 0.48), flung up and out behind it
    arm_to(c, "R", f, (0.38, -0.10, 0.48), root=shoulder(-0.02, 0.06, -0.02), bend=30.0, curl=-10.0, i=i, body=B,
           clamp=True)
    c.plant("L", f, w=1.0, off=(0.07, -0.02, 0.0), i=i)
    c.plant("R", f, w=1.0, off=(-0.03, 0.03, 0.035), i=i)
    c.k("foot_L", f, rot=(0.0, 0.0, 0.0), i=i)
    c.k("foot_R", f, rot=(32.0, 0.0, 0.0), i=i)
    return B


HANG_Z = 0.27


def hang_pose(c, f, i="ease", lift=0.0):
    """Hanging from the top edge by both paws (socket_cling_top), the body below them."""
    body(c, f, z=HANG_Z - lift, i=i)
    for side in ("L", "R"):
        arm_to(c, side, f, (0.06, -0.04, S.CLING_TOP[2] - 0.02), root=shoulder(0.0, 0.07, 0.04), curl=40.0, i=i,
               body=dict(z=HANG_Z - lift))


def pounce_air(c, f, i="ease", h=0.22, turn=14.0):
    """Mid-pounce toward +X: the body pitched far over toward it and stretched long, both paws reaching out
    ahead of the head, the legs trailing straight out behind, the tail streaming."""
    hop(c, f, h, i=i)
    body(c, f, lean=-4.0, tilt=48.0, turn=turn, x=0.0, i=i)
    head(c, f, tilt=-30.0, down=-8.0, turn=-6.0, i=i)
    # ahead of it is up the body's own axis: both paws high in its frame, the far one a little ahead
    arm_to(c, "L", f, (0.26, -0.21, 0.63), root=shoulder(0.03, 0.08, -0.02), bend=-10.0, curl=-40.0, i=i,
           clamp=True)
    # the near paw reaches ahead across its chest, under its face (the head pitched over it would hide it)
    arm_to(c, "R", f, (-0.04, -0.33, 0.36), root=shoulder(0.06, 0.02, 0.0), bend=-10.0, curl=-40.0, i=i,
           clamp=True)
    legs(c, f, out=-12.0, kick=-34.0, foot_up=-50.0, i=i)
    tail_mood(c, f, "stream", i=i)


# ================================================================ retiming and turning on the spot
def retime(c, frames, marks):
    """Moves every key and event of a built clip along a piecewise-linear map of its frames, `marks` the
    [(old, new), ...] pairs from (0, 0) to (c.N, frames): a clip re-timed to a slot's length, a hold made
    longer or a passage tightened."""
    assert marks[0] == (0, 0) and marks[-1] == (c.N, frames), marks

    def m(f):
        for (a0, b0), (a1, b1) in zip(marks, marks[1:]):
            if a0 <= f <= a1:
                return b0 + (f - a0) * (b1 - b0) / float(a1 - a0)
        raise ValueError("%s: frame %s outside the map" % (c.name, f))

    for key, lst in c.tracks.items():
        c.tracks[key] = [(round(m(f), 3), v, i) for f, v, i in lst]
    c.events = {name: int(round(m(f))) for name, f in c.events.items()}
    c.N = frames
    return c


def foot_at_turn(side, deg):
    """The plant offset that puts a foot where it stands with the body turned `deg` degrees on the spot
    (turn + toward screen right): its rest point turned about the vertical through its feet."""
    sx = 1.0 if side == "L" else -1.0
    x, y = sx * S.FOOT_C[0], S.FOOT_C[1]
    a = math.radians(deg)
    return (x * math.cos(a) - y * math.sin(a) - x, x * math.sin(a) + y * math.cos(a) - y, 0.0)
