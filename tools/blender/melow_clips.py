"""Melow's clips, authored as sparse key poses (creature_anim conventions).

Melow is a cool melon: super chill, unbothered, smooth. Its timing is slow and laid back, long eases in and
out, a body that drifts rather than moves, with crisp little accents on the beat (a snap, a nod, a finger gun)
so it never looks sluggish; the stem and the leaf, and the arms, follow through after everything. It strolls,
nonchalant (melow_clips_walk.py): laid back, chin up, the feet planted heel to toe. The glasses stay on: it lowers them
to look over them and pushes them back up with one finger.
Clips are authored for the screen-right side (creature left, +X); every channel of a one-shot clip is keyed at
frame 0 from rest.
"""

import math

import numpy as np
from mathutils import Euler, Matrix, Quaternion, Vector

import os as _os

import creature_anim as CA
import melow_spec as S


class Clip(CA.Clip):
    spec = S
    own = False   # True for the clips only Melow has
    toy = None    # a clip of its own play with a toy: the toy's track and cues (melow_clips_toys.py)

    def __init__(self, *a, **kw):
        super().__init__(*a, **kw)
        self.eul = {}          # the last euler keyed per (bone, layer): keeps the next one on its branch
        self.attach = []       # (bone, side, a, b, rel, blend_out): props held in a hand (attach_pass)


    def _add(self, bone, layer, group, f, val, i):
        if not 0 <= f <= self.N:
            KEY_ERRORS.append("%s: key %s %s at frame %s outside 0..%d" % (self.name, bone, layer, f, self.N))
            return
        super()._add(bone, layer, group, f, val, i)


KEY_ERRORS = []


def own_clip(*a, **kw):
    c = Clip(*a, **kw)
    c.own = True
    return c


COG_Z = 0.300


def _euler(c, key, m3):
    prev = c.eul.get(key)
    e = m3.to_euler("XYZ", prev) if prev is not None else m3.to_euler("XYZ")
    c.eul[key] = e
    return (math.degrees(e.x), math.degrees(e.y), math.degrees(e.z))


# ================================================================ body
def body(c, f, tilt=None, lean=None, turn=None, x=None, y=None, z=None, i="ease", layer="main"):
    """The melon about its middle. tilt + rolls the top toward screen right, lean + toward the viewer, turn +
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
    """The melon's upper half over its middle (its 'head'): down + nods the face down, tilt + cocks the top
    toward screen right, turn + turns the face toward screen right (degrees)."""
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


RIG_INFO = None   # creature_anim.RigInfo of the built rig, set by build_melow before the clips are built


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
                    pts.append(c + S.LEG_R[1] * Vector((math.cos(rb) * math.cos(ra), math.cos(rb) * math.sin(ra),
                                                        math.sin(rb))))
    return pts


_LEG_PTS = _leg_samples()


def keep_on_floor(c, clearance=0.003, rounds=3):
    """Lifts the body wherever its pose would put it, or a foot that is not planted, under the floor: a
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


# what keep_arms_out lets sink under the rind (the build's check, melow_preview.LIMB_DEPTH_MAX, allows a little
# more: the posed mesh is faceted and ribbed where the field is smooth): a palm or a finger pressing on it, no arm
ARM_OUT_DEPTH = {"palm": 0.005, "finger": 0.004, "forearm": -0.002, "upper arm": -0.003}
ARM_OUT_UPPER = (0.75, 0.875, 1.0)   # the upper arm's samples (of its length out from the shoulder): its root is
                                     # under the rind on purpose, a shoulder rounding out of it
HAND_HIDDEN = 0.10         # a part deeper than this is near the melon's middle: no way out to swing it (none is)
HAND_OUT_FREE = set()      # clips whose hands go into the rind on purpose (none)
ARM_OUT_STEP = 0.35        # the most the keeper turns an arm in one round (radians): it looks again after each


def _rest_pts(sx):
    """The arm's rest sample points on side sx: (bone, part, point, radius)."""
    sd = "L" if sx > 0 else "R"
    sh, wr = S.arm_point(sx, 0.0), S.arm_point(sx, S.UPPER + S.FORE)
    el = S.arm_point(sx, S.UPPER)
    out = []
    for t in ARM_OUT_UPPER:
        out.append(("arm_%s_01" % sd, "upper arm", Vector(sh).lerp(Vector(el), t),
                    S.ARM_R[0] + (S.ARM_R[1] - S.ARM_R[0]) * t))
    for k in range(5):
        t = k / 4.0
        out.append(("arm_%s_02" % sd, "forearm", Vector(el).lerp(Vector(wr), t),
                    S.ARM_R[1] + (S.ARM_R[2] - S.ARM_R[1]) * t))
    pc = Vector(S.palm_centre(sx))
    along = Vector(S.arm_dir(sx))
    for d in (-0.012, 0.0, 0.014):
        out.append(("hand_" + sd, "palm", pc + along * d, S.PALM_R[0]))
    for n in S.FINGER_NAMES:
        b, t = (Vector(q) for q in S.finger_base_tip(sx, n))
        for u in (0.5, 1.0):
            out.append(("%s_%s" % (n, sd), "finger", b.lerp(t, u), S.FINGERS[n][3] * (1.0 - 0.12 * u)))
    return out


_ARM_PTS = None


def arm_points(info, out, f, sd, cache=None):
    """The arm's samples on side sd at frame f of an evaluated clip, in the cog's rest frame (the melon's, unsquashed),
    and the crown's move relative to the cog there: ([(part, point, radius)], shoulder, crown)."""
    global _ARM_PTS
    if _ARM_PTS is None:
        _ARM_PTS = {"L": _rest_pts(1.0), "R": _rest_pts(-1.0)}
    cache = {} if cache is None else cache
    D = {}

    def deform(b):
        if b not in D:
            D[b] = CA._pose_mats(info, out, b, f, cache) @ info.rest[b].inverted()
        return D[b]

    Ci = deform("cog").inverted()
    pts = [(part, Ci @ (deform(b) @ p), r) for b, part, p, r in _ARM_PTS[sd]]
    sh = Ci @ CA._pose_mats(info, out, "arm_%s_01" % sd, f, cache).translation
    return pts, sh, Ci @ deform("crown"), Ci @ deform("glasses"), deform("cog")


REACH_KEEP = 0.52          # keep_hands_out never swings a hand or an elbow farther sideways than this (its window,
                           # melow_preview.REACH_MAX, with the look's turn, less the fingers' ends), nor farther than
                           # it already was


def _reach(pts, sh, v, Dc):
    """How far sideways the arm's samples reach in the world (the look's 10 degrees either way) turned by v."""
    R = Matrix.Rotation(v.length, 3, v.normalized()) if v.length > 1e-9 else Matrix.Identity(3)
    a = math.radians(10.0)
    out = 0.0
    for _, p, r in pts:
        w = Dc @ (sh + R @ (p - sh))
        out = max(out, abs(w.x * math.cos(a)) + abs(w.y * math.sin(a)) + r)
    return out


LENS_OUT = -0.003          # keep_hands_out lets a palm or a finger touch a lens no deeper than this (not the hand
                           # holding them; and only where the arm is clear of the rind: the rind comes first)


def lens_depths(pts, glasses):
    """How far each sphere (point, radius) in the cog's rest frame goes into a lens of the glasses (posed by
    `glasses`, a deformation in that frame), and the way out (the nearer face's normal): (depth, normal)."""
    G = glasses.inverted()
    R = glasses.to_3x3().normalized()
    out = []
    for p, r in pts:
        q = G @ p
        x, z = abs(q.x), q.z
        u = (x - S.LENS_X) / (0.5 * S.LENS_W + r)
        w = (z - S.GL_Z) / (0.5 * S.LENS_H + r)
        if u ** 4 + w ** 4 > 1.0:
            out.append((-1.0, None))
            continue
        yb = S.glasses_back_y(q.x, z)
        yf = yb - S.LENS_T
        if q.y < 0.5 * (yb + yf):
            out.append((r - (yf - q.y), (R @ Vector((0.0, -1.0, 0.0))).normalized()))
        else:
            out.append((r - (q.y - yb), (R @ Vector((0.0, 1.0, 0.0))).normalized()))
    return out


def _holding_glasses(c, sd, f):
    return any(b == "glasses" and s_ == sd and a - 1 <= f <= e + 1 for b, s_, a, e, _, _ in c.attach)


def body_depths(pts, crown):
    """How far each point (the cog's rest frame) is under the melon's rind, its upper half moved by `crown` (as
    the body's weights blend the cog and the crown), and the rind's outward normal there."""
    P = np.array([tuple(p) for p in pts], dtype=float)
    M = np.array(crown)
    r = P.copy()
    for _ in range(3):
        w = np.clip((r[:, 2] - 0.330) / 0.200, 0.0, 1.0)
        w = w * w * (3.0 - 2.0 * w)
        moved = r @ M[:3, :3].T + M[:3, 3]
        r = P - w[:, None] * (moved - r)
    d = -S.body_sdf(r)
    n = S.body_normal(r)
    w = np.clip((r[:, 2] - 0.330) / 0.200, 0.0, 1.0)
    w = (w * w * (3.0 - 2.0 * w))[:, None]
    n = (1.0 - w) * n + w * (n @ M[:3, :3].T)
    return d, n


def keep_hands_out(c, rounds=12):
    """Swings an arm out wherever it would go into the rind (a hand on its way to the glasses, back down from them,
    round behind its back; a forearm across its cheek, an elbow tucked into its side), or a palm or a finger into a
    lens where the arm is clear of the rind: a smooth per-frame turn of the upper arm about the shoulder, composed
    into arm_bake's keys, a round at a time (looking again after each). An elbow or an upper arm in the rind swings
    round the line from the shoulder to the wrist (the hand stays where it is), anything else out along the rind's
    (the lens's) normal; nothing where the arms are clear."""
    if c.name in HAND_OUT_FREE:
        return
    info = RIG_INFO
    N = c.N
    sm_all = {}
    reach0 = {}         # how far each arm reached before the keeper turned it (it never takes one farther)
    worst = 0.0
    for _ in range(rounds):
        out = CA.evaluate(c, info)
        worst, worst_at = 0.0, None
        for sd in ("L", "R"):
            need, here = [], {}
            for f in range(N + 1):
                pts, sh, crown, gl, Dc = arm_points(info, out, f, sd)
                here[f] = (pts, sh, Dc)
                if (sd, f) not in reach0:
                    reach0[(sd, f)] = _reach(pts, sh, Vector((0.0, 0.0, 0.0)), Dc)
                d, nrm = body_depths([p for _, p, _ in pts], crown)
                v = Vector((0.0, 0.0, 0.0))
                best, bi, n = 0.0, None, None
                for k, (part, p, r) in enumerate(pts):
                    over = d[k] + r - ARM_OUT_DEPTH[part]
                    if d[k] < HAND_HIDDEN and over > best:
                        best, bi, n = over, k, Vector(tuple(nrm[k]))
                if bi is None and not _holding_glasses(c, sd, f):
                    hand = [(k, p, r) for k, (part, p, r) in enumerate(pts) if part in ("palm", "finger")]
                    for (k, p, r), (dl, nl) in zip(hand, lens_depths([(p, r) for _, p, r in hand], gl)):
                        if nl is not None and dl + LENS_OUT > best:
                            best, bi, n = dl + LENS_OUT, k, nl
                if bi is not None:
                    part, q, _ = pts[bi]
                    wr = pts[[k for k, x in enumerate(pts) if x[0] == "forearm"][-1]][1]
                    arm_v = q - sh
                    axis = (wr - sh).normalized() if (wr - sh).length > 1e-6 else Vector((0.0, 0.0, 0.0))
                    rate = axis.cross(arm_v).dot(n)
                    if part in ("upper arm", "forearm") and abs(rate) > 0.35 * arm_v.length:
                        # swing the elbow out round the shoulder-wrist line
                        v = axis * math.copysign((best + 0.004) / abs(rate), rate)
                    else:
                        ax = arm_v.cross(n)
                        if ax.length > 1e-6 and arm_v.length > 1e-6:
                            v = ax.normalized() * math.atan2(best + 0.004, arm_v.length)
                    if best > worst:
                        worst, worst_at = best, (f, sd, part, tuple(round(x, 3) for x in q))
                    if v.length > 1e-9:
                        lim = max(REACH_KEEP, min(reach0[(sd, f)] + 0.015, REACH_KEEP + 0.025))
                        k = 1.0
                        while k > 0.05 and _reach(pts, sh, v * k, Dc) > lim:
                            k *= 0.7
                        v = v * k if k > 0.05 else Vector((0.0, 0.0, 0.0))
                need.append(v)
            # dilate and smooth the corrections so the arm eases out and back in
            sm = []
            for f in range(N + 1):
                acc, wsum = Vector((0.0, 0.0, 0.0)), 0.0
                for g in range(max(0, f - 5), min(N, f + 5) + 1):
                    w = 1.0 - abs(g - f) / 6.0
                    acc += need[g] * w
                    wsum += w
                peak = max((need[g] for g in range(max(0, f - 3), min(N, f + 3) + 1)), key=lambda q: q.length)
                v = acc / wsum
                if peak.length > v.length:
                    v = v.lerp(peak, 0.6)
                sm.append(v)
            sm = [v if v.length <= ARM_OUT_STEP else v * (ARM_OUT_STEP / v.length) for v in sm]
            for f, v in enumerate(sm):
                # (the smoothing spreads a turn to frames where it was not asked: never past the reach there either)
                if v.length > 1e-9:
                    pts, sh, Dc = here[f]
                    lim = max(REACH_KEEP, min(reach0[(sd, f)] + 0.015, REACH_KEEP + 0.025))
                    k = 1.0
                    while k > 0.05 and _reach(pts, sh, v * k, Dc) > lim:
                        k *= 0.7
                    sm[f] = v * k if k > 0.05 else Vector((0.0, 0.0, 0.0))
            sm_all[sd] = sm
        if _os.environ.get("MELOW_KEEPER_LOG"):
            print("[keeper] %s round worst %.4f %s" % (c.name, worst, worst_at if worst else ""), flush=True)
        if worst <= 1e-3:
            break
        last = N - 1 if (c.loop or c.hold_last) else N
        for sd in ("L", "R"):
            if max(v.length for v in sm_all[sd]) < 1e-5:
                continue
            key = ("arm_%s_01" % sd, "main", "rot")
            old = {f: (v, i) for f, v, i in c.tracks.get(key, [])}
            keys, prev = [], None
            for f in range(last + 1):
                e0 = old[f][0] if f in old and None not in old[f][0] else _main_euler(c, "arm_%s_01" % sd, "rot", f)
                v = sm_all[sd][f]
                R = CA.world_rot_matrix(e0)
                if v.length > 1e-9:
                    R = Matrix.Rotation(v.length, 3, v.normalized()) @ R
                e = R.to_euler("XYZ", prev) if prev is not None else R.to_euler("XYZ")
                prev = e
                keys.append((f, (math.degrees(e.x), math.degrees(e.y), math.degrees(e.z)), "linear"))
            c.tracks[key] = keys
            if ("arm_%s_01" % sd, "main", "loc") not in c.tracks:
                c.k("arm_%s_01" % sd, 0, loc=(0.0, 0.0, 0.0), i="linear")


def floor_z(lean=0.0, tilt=0.0, turn=0.0, clearance=0.003):
    """cog z offset that puts the body's lowest point `clearance` over the floor for a lean, tilt and turn."""
    R = CA.world_rot_matrix((lean, tilt, turn))
    low = min((R @ p).z for p in _body_samples())
    return (clearance - low) - COG_Z


# ================================================================ arms: two bones and an elbow, aimed by IK
ARM_WARN = []
_A0 = Vector(S.arm_dir(1.0))
_F0 = S.hand_frame(1.0)                  # columns: back of the hand, thumb side, along the fingers
_V0 = Vector(_F0.col[0])                 # the rest arm's bend reference: the back of the hand, out
_N0 = _A0.cross(_V0).normalized()
_REST_FRAME = Matrix((_A0, _V0, _N0)).transposed()


def to_body(p, lean=0.0, tilt=0.0, turn=0.0, x=0.0, y=0.0, z=0.0, hop=0.0, sq=1.0, side=1.0):
    """A world point (authored for the left side) where the body has this pose, back in the body's rest frame
    (where arm_to aims). `side` mirrors the pose's sideways parts for the right side."""
    H = Vector((0.0, 0.0, COG_Z))
    R = CA.world_rot_matrix((lean, side * tilt, side * turn))
    w = Vector(p) - H - Vector((side * x, y, z + hop))
    q = R.inverted() @ w
    sx = 1.0 / math.sqrt(sq)
    return tuple(H + Vector((q.x / sx, q.y / sx, q.z / sq)))


def shoulder(fwd=0.0, up=0.0, inward=0.0):
    """A shoulder slid round the melon (authored for the left side): fwd toward the viewer, up, inward."""
    r = S.ARM_ROOT
    return (r[0] - inward, r[1] - fwd, r[2] + up)


def shoulder_at(front_deg=0.0, z=None, inset=0.028):
    """A shoulder slid round the melon (left side): `front_deg` degrees from its side toward the front (90 the
    middle of the face), at height z (the rest shoulder's by default), `inset` under the rind."""
    z = S.ARM_ROOT[2] if z is None else z
    th = math.radians(-front_deg)
    d = (math.cos(th), math.sin(th), 0.0)
    p = S.surface_along((0.0, 0.0, z), d)
    n = S.body_normal(np.array(p))
    return (p[0] - n[0] * inset, p[1] - n[1] * inset, p[2] - n[2] * inset)


def _frame(z, y):
    """A right-handed hand frame (back, thumb, along) from the along and thumb directions (left side)."""
    z = Vector(z).normalized()
    y = Vector(y)
    y = (y - z * y.dot(z)).normalized()
    x = y.cross(z)
    return Matrix((x, y, z)).transposed()


def _solve(root, wrist, pole):
    r, w = Vector(root), Vector(wrist)
    d = w - r
    L = d.length
    lo, hi = abs(S.UPPER - S.FORE) + 0.01, (S.UPPER + S.FORE) * 0.9995
    short = L - hi
    L = min(max(L, lo), hi)
    u = d.normalized()
    p = Vector(pole)
    v = p - u * p.dot(u)
    if v.length < 1e-6:
        v = Vector((0.0, 1.0, 0.0)) - u * u.y
    v.normalize()
    ca = (S.UPPER ** 2 + L * L - S.FORE ** 2) / (2.0 * S.UPPER * L)
    a = math.acos(max(-1.0, min(1.0, ca)))
    e = r + S.UPPER * (math.cos(a) * u + math.sin(a) * v)
    wq = r + u * L
    upper = (e - r).normalized()
    fore = (wq - e).normalized()
    n1 = u.cross(v).normalized()
    return upper, fore, n1, short


def arm_to(c, side, f, target, root=None, pole=(0.75, 0.25, -0.6), hand=None, thumb=None, wrist=0.0, twist=0.0,
           i="ease", layer="main", body=None, clamp=False, fingers_=None):
    """The palm's centre to `target` (authored for the left side, in the body's rest frame; with `body`, a dict of
    to_body's pose words, a world point): the shoulder slides to `root`, the elbow bends toward `pole`; the hand
    points along `hand` with its thumb toward `thumb` (else it carries on from the forearm, bent `wrist` degrees
    toward its palm); `twist` turns the forearm and hand about the forearm. `fingers_` a pose name. The default
    pole has the elbow out to its side and down, a little back: never behind the melon, where it would vanish."""
    sg = 1.0 if side == "L" else -1.0
    rest_root = Vector(S.ARM_ROOT)
    root = rest_root if root is None else Vector(root)
    slide = root - rest_root
    if slide.length > 0.30 + 1e-9:
        ARM_WARN.append("%s f%d %s: shoulder slides %.3f m" % (c.name, f, side, slide.length))
    if body is not None:
        target = to_body(tuple(target), side=sg, **body)
    t = Vector(target)
    if t.y > 0.08:
        meant_behind(c, side, f)      # a hand put behind it (its head, its back) is meant there
    hd = Vector(hand).normalized() if hand is not None else (t - root).normalized()
    for _ in range(3 if hand is None else 1):
        wq = t - hd * S.HAND_C
        upper, fore, n1, short = _solve(root, wq, pole)
        if hand is None:
            hd = fore
    if short > 0.006 and not clamp:
        ARM_WARN.append("%s f%d %s: the hand falls %.3f m short of %s from %s" % (
            c.name, f, side, short, tuple(round(v, 3) for v in target), tuple(round(v, 3) for v in root)))
    R1 = Matrix((upper, n1.cross(upper), n1)).transposed() @ _REST_FRAME.transposed()
    R2 = Matrix((fore, n1.cross(fore), n1)).transposed() @ _REST_FRAME.transposed()
    if twist:
        R2 = Matrix.Rotation(math.radians(twist), 3, fore) @ R2
    if hand is not None or thumb is not None:
        zh = Vector(hand).normalized() if hand is not None else fore
        yh = Vector(thumb) if thumb is not None else (R2 @ Vector(_F0.col[1]))
        Rh = _frame(zh, yh) @ _F0.transposed()
    else:
        Rh = R2
        if wrist:
            xh = R2 @ Vector(_F0.col[0])
            zh = R2 @ Vector(_F0.col[2])
            Rh = Matrix.Rotation(math.radians(wrist), 3, zh.cross(-xh).normalized()) @ R2
    for bone, m, k in (("arm_%s_01", R1, "a1"), ("arm_%s_02", R1.transposed() @ R2, "a2"),
                       ("hand_%s", R2.transposed() @ Rh, "h")):
        e = _euler(c, (k, side, layer), m)
        rot = (e[0], sg * e[1], sg * e[2])
        b = bone % side
        if bone == "arm_%s_01":
            c.k(b, f, rot=rot, loc=(sg * slide.x, slide.y, slide.z), i=i, layer=layer)
        else:
            c.k(b, f, rot=rot, i=i, layer=layer)
    if fingers_ is not None:
        fingers(c, side, f, fingers_, i=i, layer=layer)


# ---------------------------------------------------------------- the arms' in-betweens, as arms
# Keys are poses (arm_to's IK, arm's FK): between two of them the eulers would be eased component by component,
# a path no arm takes (the upper arm rolling about itself, the elbow swinging round through the melon, the
# forearm whirling: a flip between two keys). arm_bake reads each key pose of the main layer as an arm (the
# shoulder, the wrist round it, the elbow's pole, each bone's roll off the bend, the hand's turn), eases those
# between the keys as the keys say, and solves the arm again every frame: the elbow keeps bending toward its
# pole, the wrist swings round the shoulder, the hand turns the short way. The motion engine blends two clips'
# arms the same way (src/motion/arms.rs).
ARM_BONES = ("arm_%s_01", "arm_%s_02", "hand_%s")
ARM_FAST = []     # arm keys far apart for the frames between them (a snap across: a pop); MELOW_ARM_FAST=1 lists them


def _value_at(keys, t, N, loop, default):
    """eval_component's value of one scalar channel at a time t (keys (frame, value, interp))."""
    if not keys:
        return default
    lst = {}
    for f, v, i in sorted(keys, key=lambda k: k[0]):
        lst[f] = (f, v, i)
    keys = [lst[f] for f in sorted(lst)]
    if loop:
        if keys[-1][0] == N:
            if keys[0][0] != 0:
                keys = [(0.0, keys[-1][1], keys[-1][2])] + keys
            keys = keys[:-1]
        base = list(keys)
        keys = [(f - N, v, i) for f, v, i in base] + base + [(f + N, v, i) for f, v, i in base]
    fs = [k[0] for k in keys]
    if t <= fs[0]:
        return keys[0][1]
    if t >= fs[-1]:
        return keys[-1][1]
    j = int(np.searchsorted(np.array(fs), t, side="right")) - 1
    fa, fb = fs[j], fs[j + 1]
    va, vb = keys[j][1], keys[j + 1][1]
    kind = keys[j][2]
    u = (t - fa) / (fb - fa)
    if kind == "smooth":
        def tang(idx):
            if idx <= 0 or idx >= len(fs) - 1:
                return 0.0
            return (keys[idx + 1][1] - keys[idx - 1][1]) / (fs[idx + 1] - fs[idx - 1])
        ma, mb = tang(j) * (fb - fa), tang(j + 1) * (fb - fa)
        u2, u3 = u * u, u * u * u
        return (2 * u3 - 3 * u2 + 1) * va + (u3 - 2 * u2 + u) * ma + (-2 * u3 + 3 * u2) * vb + (u3 - u2) * mb
    return va + (vb - va) * CA._w(u, kind)


def _main_euler(c, bone, group, t):
    keys = c.tracks.get((bone, "main", group), [])
    d = CA.GROUP_DEFAULT[group]
    return tuple(_value_at([(f, v[k], i) for f, v, i in keys if v[k] is not None], t, c.N, c.loop, d)
                 for k in range(3))


def _rot(e):
    return CA.world_rot_matrix(e)


def _roll(R, along, n):
    """The roll about `along` of the rest bend normal carried by R, off the bend normal n."""
    k = R @ _N0
    ref = (n - along * n.dot(along))
    if ref.length < 1e-6:
        return 0.0
    ref.normalize()
    side = along.cross(ref)
    return math.atan2(k.dot(side), k.dot(ref))


def _arm_goal(c, sd, t):
    """The main layer's arm on side sd at time t as an arm, in the left side's frame: (shoulder, reach, pole,
    rolls, hand quaternion), or None for an arm too straight to tell its bend."""
    sg = 1.0 if sd == "L" else -1.0
    e = [_main_euler(c, b % sd, "rot", t) for b in ARM_BONES]
    e = [(x[0], sg * x[1], sg * x[2]) for x in e]
    loc = _main_euler(c, "arm_%s_01" % sd, "loc", t)
    S0 = Vector(S.ARM_ROOT) + Vector((sg * loc[0], loc[1], loc[2]))
    R1 = _rot(e[0])
    R2 = R1 @ _rot(e[1])
    Rh = R2 @ _rot(e[2])
    u, fo = R1 @ _A0, R2 @ _A0
    E = S0 + u * S.UPPER
    W = E + fo * S.FORE
    reach = W - S0
    d = reach.normalized()
    off = (E - S0) - d * (E - S0).dot(d)
    return S0, reach, off, (R1, R2), Rh


def _segment(ts, kinds, f, N, loop):
    """The keys frame f lies between (indices into ts), how far (eased as the first key says), its kind and its
    length in frames."""
    if loop:
        base = [t for t in ts if t < N] or ts[:1]
        if f < base[0]:
            ia, ib, fa, fb = len(base) - 1, 0, base[-1] - N, base[0]
        elif f >= base[-1]:
            ia, ib, fa, fb = len(base) - 1, 0, base[-1], base[0] + N
        else:
            j = max(k for k, t in enumerate(base) if t <= f)
            ia, ib, fa, fb = j, j + 1, base[j], base[j + 1]
    else:
        if f <= ts[0]:
            return 0, 0, 0.0, "linear", 0.0
        if f >= ts[-1]:
            return len(ts) - 1, len(ts) - 1, 0.0, "linear", 0.0
        j = max(k for k, t in enumerate(ts) if t <= f)
        ia, ib, fa, fb = j, j + 1, ts[j], ts[j + 1]
    kind = kinds[ts[ia]]
    u = (f - fa) / (fb - fa) if fb > fa else 0.0
    return ia, ib, (0.0 if kind == "smooth" else CA._w(u, kind)), kind, fb - fa


_OUT = Vector((1.0, -0.3, 0.0)).normalized()     # out to its side, a little forward (left side)
FOLD = 0.35         # how much a quick half turn of the arm folds it half way (none under 50 degrees, nor slowly)


def _dir_slerp(a, b, w):
    """a to b round the shoulder: along the great circle, by way of out to its side when they are far apart (an arm
    swung up from hanging goes out and up, never round through the melon)."""
    a, b = a.normalized(), b.normalized()
    if a.angle(b, 0.0) > math.radians(120.0):
        mid = (a + b + _OUT * 0.4).normalized()
        return a.slerp(mid, 2 * w) if w < 0.5 else mid.slerp(b, 2 * w - 1)
    if a.angle(b, 0.0) < 1e-4:
        return a
    return a.slerp(b, w)


def _pole_turn(da, pa, db, pb, d, w):
    """The elbow's pole at the wrist's way d: each key's pole carried round with its wrist's way onto d (the least
    turn), then turned about d from the one to the other the short way."""
    def turn(d):
        a = da.rotation_difference(d) @ pa
        b = db.rotation_difference(d) @ pb
        a = (a - d * a.dot(d)).normalized()
        b = (b - d * b.dot(d)).normalized()
        return a, math.atan2(a.cross(b).dot(d), a.dot(b))

    # the turn is told once, at the start of the way, and kept the same way round all along it (told afresh at
    # each frame, a half turn would flip from one side to the other half way)
    _, ref = turn(da)
    a, phi = turn(d)
    phi += 2 * math.pi * round((ref - phi) / (2 * math.pi))
    return Quaternion(d, w * phi) @ a


def arm_bake(c):
    """The main layer's arm keys of clip c, eased between as arms and solved every frame (see above)."""
    N = c.N
    last = N - 1 if (c.loop or c.hold_last) else N
    for sd, sg in (("L", 1.0), ("R", -1.0)):
        names = [b % sd for b in ARM_BONES]
        tracks = [(b, g) for b in names for g in ("rot", "loc") if (b, "main", g) in c.tracks]
        if not tracks:
            continue
        times = {}
        for b, g in tracks:
            for f, _, i in c.tracks[(b, "main", g)]:
                if b == names[0] and g == "rot" or f not in times:
                    times[f] = i
        ts = sorted(times)
        ARM_KEYS[(c.name, sd)] = ts
        if len(ts) < 2:
            continue
        # a hand meant behind it is meant there on its way from the key before and to the key after too
        meant = BEHIND.get(c.name, {}).get(sd, [])
        for m in list(meant):
            before = [t for t in ts if t < m]
            after = [t for t in ts if t > m]
            meant.extend(([before[-1]] if before else []) + ([after[0]] if after else []))
        goals = [_arm_goal(c, sd, t) for t in ts]
        # a pole for every key: a straight arm's from its neighbours, else straight out and down
        poles = [g[2].normalized() if g[2].length > 0.08 * S.UPPER else None for g in goals]
        for k in range(len(poles)):
            if poles[k] is None:
                near = [p for p in poles[k + 1:] + poles[:k][::-1] if p is not None]
                ref = near[0] if near else Vector((0.8, 0.2, -0.55))
                dk = goals[k][1].normalized()
                p = ref - dk * ref.dot(dk)
                poles[k] = p.normalized() if p.length > 1e-4 else Vector((1.0, 0.0, 0.0))
        comps = []
        prev_q, rolls_prev = None, None
        for (S0, reach, off, (R1, R2), Rh), p in zip(goals, poles):
            d = reach.normalized()
            n = p.cross(d).normalized()
            rolls = [_roll(R1, R1 @ _A0, n), _roll(R2, R2 @ _A0, n)]
            if rolls_prev is not None:
                rolls = [r + 2 * math.pi * round((rp - r) / (2 * math.pi)) for r, rp in zip(rolls, rolls_prev)]
            rolls_prev = rolls
            # the hand's turn off the forearm: its twist about the forearm (eased as an angle, the short way from
            # the key before) and the bend of the wrist left over (small: slerped)
            hq = (R2.transposed() @ Rh).to_quaternion()
            v = Vector((hq.x, hq.y, hq.z))
            tw = 2.0 * math.atan2(v.dot(_A0), hq.w)
            if prev_q is not None:
                tw += 2 * math.pi * round((prev_q - tw) / (2 * math.pi))
            prev_q = tw
            sw = hq @ Quaternion(_A0, tw).inverted()
            u = (R1 @ _A0).normalized()
            comps.append(dict(S=S0, d=d, L=reach.length, u=u, p=p, rolls=rolls, tw=tw, sw=sw))
        for k in range(len(ts) - 1):
            A, B = comps[k], comps[k + 1]
            gap = ts[k + 1] - ts[k]
            move = ((A["S"] + A["d"] * A["L"]) - (B["S"] + B["d"] * B["L"])).length
            turn = abs(math.degrees(B["tw"] - A["tw"])) + math.degrees(2 * math.acos(min(1.0, abs(A["sw"].dot(B["sw"])))))
            if move / gap > 0.035 or turn / gap > 40.0:
                ARM_FAST.append("%s %s f%g-%g: the wrist %.0f mm, the hand %.0f deg in %g frames" % (
                    c.name, sd, ts[k], ts[k + 1], 1000 * move, turn, gap))
        series = []
        for f in range(last + 1):
            ia, ib, w, kind, gap = _segment(ts, times, f, N, c.loop)
            A, B = comps[ia], comps[ib]
            if kind == "smooth":
                # the stroll's swings, eased through their keys (small turns: componentwise is round enough)
                def cub(get):
                    return _value_at([(t, get(comps[k]), times[t]) for k, t in enumerate(ts)], f, N, c.loop, 0.0)
                vec = lambda name: Vector([cub(lambda g, j=j: g[name][j]) for j in range(3)])  # noqa: E731
                S0, d, u, p = vec("S"), vec("d").normalized(), vec("u").normalized(), vec("p")
                L = cub(lambda g: g["L"])
                rolls = [cub(lambda g: g["rolls"][0]), cub(lambda g: g["rolls"][1])]
                tw = cub(lambda g: g["tw"])
                sw = Quaternion([cub(lambda g, j=j: g["sw"][j]) for j in range(4)]).normalized()
            else:
                S0 = A["S"].lerp(B["S"], w)
                d = _dir_slerp(A["d"], B["d"], w)
                u = _dir_slerp(A["u"], B["u"], w)
                p = _pole_turn(A["d"], A["p"], B["d"], B["p"], d, w)
                # an arm swung quickly a long way round folds at the elbow on the way (never swept round at full
                # stretch); a slow drift between two poses does not
                swing = (A["d"].angle(B["d"], 0.0) - math.radians(50.0)) / math.radians(90.0)
                quick = (24.0 - gap) / 12.0
                L = (A["L"] + (B["L"] - A["L"]) * w) * (1.0 - FOLD * math.sin(math.pi * w)
                                                        * min(1.0, max(0.0, swing)) * min(1.0, max(0.0, quick)))
                rolls = [A["rolls"][j] + (B["rolls"][j] - A["rolls"][j]) * w for j in range(2)]
                tw = A["tw"] + (B["tw"] - A["tw"]) * w
                swb = B["sw"] if A["sw"].dot(B["sw"]) >= 0 else -B["sw"]
                sw = A["sw"].slerp(swb, w)
            # the elbow toward its pole turned round the shoulder from one key's to the next (an arm passing
            # straight would have the pole by its elbow's own path)
            pole = p - d * p.dot(d)
            if pole.length < 0.15:
                pole = u - d * u.dot(d)
            series.append((S0, d, L, pole, rolls, sw @ Quaternion(_A0, tw)))
        for b, g in tracks:
            c.tracks.pop((b, "main", g), None)
        keys_e = {}
        for f, (S0, d, L, p, rolls, q) in enumerate(series):
            L = min(max(L, abs(S.UPPER - S.FORE) + 0.01), (S.UPPER + S.FORE) * 0.9995)
            p = p.normalized() if p.length > 1e-6 else Vector((1.0, 0.0, 0.0))
            n = p.cross(d).normalized()
            ca = (S.UPPER ** 2 + L * L - S.FORE ** 2) / (2.0 * S.UPPER * L)
            a = math.acos(max(-1.0, min(1.0, ca)))
            E = S0 + (d * math.cos(a) + p * math.sin(a)) * S.UPPER
            W = S0 + d * L

            def frame(along, roll):
                ref = (n - along * n.dot(along)).normalized()
                side = along.cross(ref)
                k = ref * math.cos(roll) + side * math.sin(roll)
                to = Matrix((along, k, along.cross(k))).transposed()
                frm = Matrix((_A0, _N0, _A0.cross(_N0))).transposed()
                return to @ frm.transposed()

            R1 = frame((E - S0).normalized(), rolls[0])
            R2 = frame((W - E).normalized(), rolls[1])
            Rh = R2 @ q.to_matrix()
            slide = S0 - Vector(S.ARM_ROOT)
            for key, bone, m in (("a1", names[0], R1), ("a2", names[1], R1.transposed() @ R2),
                                 ("h", names[2], R2.transposed() @ Rh)):
                prev = keys_e.get(key)
                e = m.to_euler("XYZ", prev) if prev is not None else m.to_euler("XYZ")
                keys_e[key] = e
                rot = (math.degrees(e.x), sg * math.degrees(e.y), sg * math.degrees(e.z))
                if bone == names[0]:
                    c.k(bone, f, rot=rot, loc=(sg * slide.x, slide.y, slide.z), i="linear")
                else:
                    c.k(bone, f, rot=rot, i="linear")


def arm(c, side, f, raise_=0.0, fwd=0.0, elbow=0.0, wrist=0.0, i="ease", layer="main"):
    """Forward kinematics: raise_ + lifts the arm out and up in the screen plane, fwd + swings it toward the
    viewer, elbow + bends the forearm forward, wrist + bends the hand toward its palm (degrees)."""
    sg = 1.0 if side == "L" else -1.0
    # on the same euler branch as the last key of these bones, IK or not, so an IK pose to an FK one takes the
    # short way round (no whirl of the arm about itself)
    m1 = Euler((0.0, math.radians(-raise_), math.radians(-fwd)), "XYZ").to_matrix()
    e = _euler(c, ("a1", side, layer), m1)
    c.k("arm_%s_01" % side, f, rot=(e[0], sg * e[1], sg * e[2]), loc=(0, 0, 0) if layer == "main" else None, i=i,
        layer=layer)
    fw = Vector((0.0, -1.0, 0.0))
    fw = (fw - _A0 * fw.dot(_A0)).normalized()
    e = _euler(c, ("a2", side, layer), Matrix.Rotation(math.radians(elbow), 3, _A0.cross(fw).normalized()))
    c.k("arm_%s_02" % side, f, rot=(e[0], sg * e[1], sg * e[2]), i=i, layer=layer)
    ax = Vector(_F0.col[2]).cross(-Vector(_F0.col[0])).normalized()
    e = _euler(c, ("h", side, layer), Matrix.Rotation(math.radians(wrist), 3, ax))
    c.k("hand_%s" % side, f, rot=(e[0], sg * e[1], sg * e[2]), i=i, layer=layer)


def arms(c, f, **kw):
    arm(c, "L", f, **kw)
    arm(c, "R", f, **kw)


def arm_rest(c, side, f, i="ease", layer="main"):
    c.k("arm_%s_01" % side, f, rot=(0, 0, 0), loc=(0, 0, 0), i=i, layer=layer)
    c.k("arm_%s_02" % side, f, rot=(0, 0, 0), i=i, layer=layer)
    c.k("hand_" + side, f, rot=(0, 0, 0), i=i, layer=layer)


def arms_rest(c, f, i="ease", layer="main"):
    arm_rest(c, "L", f, i=i, layer=layer)
    arm_rest(c, "R", f, i=i, layer=layer)


def front(x, z, out=0.05):
    """A point `out` meters in front of the melon's front surface at (x, z)."""
    p = S.front_point(x, z)
    return (p[0], p[1] - out, p[2])


# ---------------------------------------------------------------- fingers
# per finger (curl into the palm, spread toward the thumb), degrees; the thumb curls across the palm
FINGER_POSES = {
    "open": {"thumb": (0.0, 6.0), "index": (0.0, 6.0), "middle": (0.0, 0.0), "pinky": (0.0, -8.0)},
    "spread": {"thumb": (-10.0, 16.0), "index": (-4.0, 14.0), "middle": (-4.0, 0.0), "pinky": (-4.0, -18.0)},
    "relaxed": {"thumb": (18.0, 0.0), "index": (24.0, 2.0), "middle": (32.0, 0.0), "pinky": (40.0, -2.0)},
    "rest": {"thumb": (8.0, 2.0), "index": (12.0, 4.0), "middle": (14.0, 0.0), "pinky": (16.0, -6.0)},
    "fist": {"thumb": (62.0, 0.0), "index": (108.0, 0.0), "middle": (110.0, 0.0), "pinky": (108.0, 0.0)},
    "gun": {"thumb": (-14.0, 10.0), "index": (0.0, 0.0), "middle": (108.0, 0.0), "pinky": (108.0, 0.0)},
    "shaka": {"thumb": (-18.0, 24.0), "index": (108.0, 0.0), "middle": (110.0, 0.0), "pinky": (-6.0, -34.0)},
    "point": {"thumb": (55.0, 0.0), "index": (0.0, 0.0), "middle": (108.0, 0.0), "pinky": (108.0, 0.0)},
    "snap_ready": {"thumb": (38.0, -6.0), "index": (62.0, 0.0), "middle": (44.0, 0.0), "pinky": (92.0, 0.0)},
    "snap": {"thumb": (-6.0, 4.0), "index": (66.0, 0.0), "middle": (104.0, 0.0), "pinky": (96.0, 0.0)},
    "peace": {"thumb": (60.0, 0.0), "index": (0.0, 14.0), "middle": (0.0, -14.0), "pinky": (108.0, 0.0)},
    "hold": {"thumb": (40.0, 0.0), "index": (58.0, 0.0), "middle": (64.0, 0.0), "pinky": (68.0, 0.0)},
    "pinch": {"thumb": (34.0, -4.0), "index": (48.0, -2.0), "middle": (84.0, 0.0), "pinky": (96.0, 0.0)},
    "rock": {"thumb": (55.0, 0.0), "index": (0.0, 10.0), "middle": (108.0, 0.0), "pinky": (0.0, -14.0)},
}


def _finger_rot(name, curl, spread):
    x, y, z = (Vector(_F0.col[k]) for k in range(3))
    if name == "thumb":
        _, d, _, _ = S.FINGERS["thumb"]
        td = (_F0 @ Vector(d)).normalized()
        axis = td.cross(-(0.75 * y + 0.65 * x)).normalized()
        m = Matrix.Rotation(math.radians(curl), 3, axis) @ Matrix.Rotation(math.radians(spread), 3, x)
    else:
        m = Matrix.Rotation(math.radians(curl), 3, -y) @ Matrix.Rotation(math.radians(spread), 3, -x)
    return m


def fingers(c, side, f, pose="relaxed", i="ease", layer="main", k=1.0):
    """A hand's fingers in a named pose (FINGER_POSES), or a dict of the same; k scales the curls."""
    sg = 1.0 if side == "L" else -1.0
    P = FINGER_POSES[pose] if isinstance(pose, str) else pose
    for name in S.FINGER_NAMES:
        curl, spread = P[name]
        m = _finger_rot(name, curl * k, spread * k)
        e = _euler(c, ("f_" + name, side, layer), m)
        c.k("%s_%s" % (name, side), f, rot=(e[0], sg * e[1], sg * e[2]), i=i, layer=layer)


def hands(c, f, pose="relaxed", i="ease", layer="main"):
    fingers(c, "L", f, pose, i=i, layer=layer)
    fingers(c, "R", f, pose, i=i, layer=layer)


def fingertip(side_frame, name="index"):
    """A finger's tip offset from the palm centre in the hand's (back, thumb, along) frame, extended."""
    off, d, length, _ = S.FINGERS[name]
    return Vector(off) + Vector(d).normalized() * length


# ================================================================ legs
def leg(c, side, f, out=0.0, kick=0.0, lift=0.0, foot_up=0.0, foot_roll=0.0, foot_turn=0.0, i="ease",
        layer="main"):
    """Unplanted leg: out + swings the foot outward, kick + toward the viewer, lift raises it; foot_turn + turns
    the toe outward."""
    sg = 1.0 if side == "L" else -1.0
    c.k("leg_" + side, f, rot=(-kick, -sg * out, 0.0), loc=(0, 0, lift), i=i, layer=layer)
    c.k("foot_" + side, f, rot=(-foot_up, -sg * foot_roll, sg * foot_turn), i=i, layer=layer)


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


def toe_tap(c, side, f, deg=16.0, dur=10, layer="tap"):
    """A toe tap on the beat: the toe lifts (the foot turned about its heel) and comes down, still planted."""
    lift = 0.040 * math.sin(math.radians(deg))
    c.k("foot_" + side, f, rot=(0, 0, 0), i="smooth", layer=layer)
    c.k("foot_" + side, f + dur // 2, rot=(-deg, 0, 0), i="smooth", layer=layer)
    c.k("foot_" + side, f + dur, rot=(0, 0, 0), i="smooth", layer=layer)
    c.plant(side, f, off=(0.0, 0.0, 0.0), i="smooth")
    c.plant(side, f + dur // 2, off=(0.0, -0.006, lift), i="smooth")
    c.plant(side, f + dur, off=(0.0, 0.0, 0.0), i="smooth")


def foot_at_turn(side, deg):
    """The plant offset that puts a foot where it stands with the body turned `deg` degrees on the spot."""
    sx = 1.0 if side == "L" else -1.0
    x, y = sx * S.FOOT_C[0], S.FOOT_C[1]
    a = math.radians(deg)
    return (x * math.cos(a) - y * math.sin(a) - x, x * math.sin(a) + y * math.cos(a) - y, 0.0)


# ================================================================ stem, leaf, brows, glasses
def stem(c, f, lean=0.0, tilt=0.0, curl=0.0, i="ease", layer="main"):
    """The stem: lean + bows it toward the viewer, tilt + toward screen right, curl + winds its curl tighter."""
    c.k("stem_01", f, rot=(lean * 0.5, tilt * 0.5, 0.0), i=i, layer=layer)
    c.k("stem_02", f, rot=(lean * 0.3, tilt * 0.3 - curl * 0.5, 0.0), i=i, layer=layer)
    c.k("stem_03", f, rot=(lean * 0.2, tilt * 0.2 - curl, 0.0), i=i, layer=layer)


def leaf(c, f, lift=0.0, swing=0.0, roll=0.0, i="ease", layer="main"):
    """The leaf (its hair): lift + raises its tip off the melon, swing + swings it toward the front, roll +
    turns its face toward the viewer (degrees)."""
    c.k("leaf", f, rot=(swing, lift, roll), i=i, layer=layer)


def leaf_flick(c, f, amp=1.0, layer="flick"):
    """A hair flick: the leaf tossed up and back in three frames, a bounce over, a settle."""
    leaf(c, f, 0, 0, 0, layer=layer)
    leaf(c, f + 3, lift=78.0 * amp, swing=-18.0 * amp, roll=8.0 * amp, i="out", layer=layer)
    leaf(c, f + 7, lift=40.0 * amp, swing=-6.0 * amp, roll=-4.0 * amp, layer=layer)
    leaf(c, f + 11, lift=-12.0 * amp, swing=2.0 * amp, layer=layer)
    leaf(c, f + 16, lift=0.0, layer=layer)
    stem(c, f, layer=layer)
    stem(c, f + 3, lean=-8.0 * amp, tilt=10.0 * amp, i="out", layer=layer)
    stem(c, f + 9, lean=3.0 * amp, tilt=-4.0 * amp, layer=layer)
    stem(c, f + 15, layer=layer)


BROW_UP = 0.012      # a brow raised all the way (meters up the face)


def brows(c, f, up=None, tilt=None, side="both", i="ease", layer="main"):
    """up + raises the brows (1 = BROW_UP), - lowers them; tilt + lifts the inner ends (worried, sad), - drops
    them (cool, a frown) (degrees)."""
    for s in (("L", "R") if side == "both" else (side,)):
        sg = 1.0 if s == "L" else -1.0
        loc = None if up is None else (0.0, 0.85 * BROW_UP * up, BROW_UP * up)
        rot = None if tilt is None else (0.0, sg * tilt, 0.0)
        c.k("brow_" + s, f, loc=loc, rot=rot, i=i, layer=layer)


GLASSES_FWD = 0.012   # set by build_melow from the geometry: how far forward lowered glasses go to clear the rind


def glasses_down(down):
    """How far down the glasses are turned (0..1 of the way) for glasses(down): eased out, so a little lowering
    already shows the tops of the eyes over the big brow bar (half way, 0.5, is 0.67 of the turn); up (down < 0)
    as keyed."""
    return down if down <= 0.0 else 1.0 - (1.0 - min(down, 1.0)) ** 1.6 + max(down - 1.0, 0.0)


def _bridge_drop(deg):
    """How far (m, z) the bridge goes down with the glasses turned `deg` about the slide centre."""
    P, C = Vector(S.BRIDGE), Vector(S.GLASSES_SLIDE)
    return (CA.world_rot_matrix((deg, 0.0, 0.0)) @ (P - C) + C - P).z


def glasses_drop():
    """Lowered all the way, the glasses slide this far straight down (m, negative) on top of their turn: the
    brow bar as low as GLASSES_REF_DEG of turn would take it, the frame staying a rigid piece and not tipping into
    a V (its wrapped ends ride round the melon less than its middle as it turns)."""
    return _bridge_drop(S.GLASSES_REF_DEG) - _bridge_drop(S.GLASSES_DOWN_DEG)


def glasses_offset(down=0.0):
    """The loc glasses(down) keys with its turn about the bone's head (the pivot): together a small turn about
    the slide centre (S.GLASSES_SLIDE, inside the melon, so the frame follows the face as it goes down rather than
    swinging into the rind), a slide straight down (glasses_drop) and GLASSES_FWD toward the viewer, all by
    glasses_down(down); a tilt turns them about their own head."""
    k = glasses_down(down)
    P, C = Vector(S.GLASSES_PIVOT), Vector(S.GLASSES_SLIDE)
    R = CA.world_rot_matrix((S.GLASSES_DOWN_DEG * k, 0.0, 0.0))
    return R @ (P - C) + C - P + Vector((0.0, -GLASSES_FWD * k, glasses_drop() * k))


def glasses(c, f, down=0.0, i="ease", layer="main", tilt=0.0):
    """The sunglasses slid down its face: 0 on, 1 lowered all the way (the eyes look over the frame); tilt +
    cocks them toward screen right (degrees)."""
    a = S.GLASSES_DOWN_DEG * glasses_down(down)
    c.k("glasses", f, rot=(a, tilt, 0.0), loc=tuple(glasses_offset(down)), i=i, layer=layer)


def glasses_at(c, f, to, rot, i="ease"):
    """The glasses off its face: their bridge at `to` (the crown's rest frame), turned `rot` (degrees, as the bone
    keys it: about world X, Y, Z) about it. Turned over (rot x 180) they are upside down, their temples toward you."""
    P, B = Vector(S.GLASSES_PIVOT), Vector(S.BRIDGE)
    R = CA.world_rot_matrix(rot)
    c.k("glasses", f, rot=tuple(rot), loc=tuple(Vector(to) - P - R @ (B - P)), i=i)


def glasses_matrix(down=0.0, tilt=0.0):
    """The glasses' transform in the crown's frame at rest (as glasses() keys it)."""
    P = Vector(S.GLASSES_PIVOT)
    R = CA.world_rot_matrix((S.GLASSES_DOWN_DEG * glasses_down(down), tilt, 0.0)).to_4x4()
    return Matrix.Translation(P + glasses_offset(down)) @ R @ Matrix.Translation(-P)


def crown_matrix(down=0.0, tilt=0.0, turn=0.0):
    N = Vector(S.NECK)
    R = CA.world_rot_matrix((down, tilt, turn)).to_4x4()
    return Matrix.Translation(N) @ R @ Matrix.Translation(-N)


def bridge_point(down=0.0, head_rot=(0.0, 0.0, 0.0), off=(0.0, 0.0, 0.0)):
    """The bridge of the glasses (or a point `off` from it) in the body's rest frame, the glasses `down` and
    the crown turned `head_rot` (down, tilt, turn) as head() keys it."""
    p = Vector(S.BRIDGE) + Vector(off)
    return tuple(crown_matrix(*head_rot) @ glasses_matrix(down) @ p)


def lens(c, f, glint=None, see=None, i="ease"):
    """ctrl_glasses: the lenses' glint (>= 1 a sweep, fract the phase) and how much the eyes show through."""
    c.ctrl("ctrl_glasses", f, (glint, see, None), i)


def ting(c, f0, f1):
    """A 'ting' beat from f0 to f1: the lenses brighten a moment. The sweep of light across them is the
    engine's, played on a clip's `ting` event only (a deliberate beat): a glint past 1 in the clips would show a
    blade frozen half way wherever two clips or two frames blend."""
    lens(c, f0, glint=0.0, i="smooth")
    lens(c, (f0 + f1) // 2, glint=0.45, i="smooth")
    lens(c, min(f1 + 2, c.N), glint=0.0, i="smooth")


# ================================================================ props in a hand
def attach(c, bone, side, a, b, rel=None, blend_out=0, at=None):
    """From frame a to b, `bone` (the glasses, the juice box) rides the hand on `side`: rel its transform in the
    hand bone's frame (None: as its own keys put it, relative to the hand, at frame `at`, a by default); over the
    last `blend_out` frames it eases back to its own keys."""
    c.attach.append((bone, side, a, b, rel if rel is not None else ("at", a if at is None else at), blend_out))


def attach_pass(c):
    if not c.attach:
        return
    info = RIG_INFO
    out = CA.evaluate(c, info)
    for bone, side, a, b, rel, blend_out in c.attach:
        hb = "hand_" + side
        parent = info.parent[bone]
        if isinstance(rel, tuple):
            cache = {}
            fa = rel[1]
            rel = CA._pose_mats(info, out, hb, fa, cache).inverted() @ CA._pose_mats(info, out, bone, fa, cache)
        own = {}
        for f in range(a, b + 1):
            cache = {}
            own[f] = CA._pose_mats(info, out, bone, f, cache)
        B = info.B[bone]

        def own_params(f):
            cache = {}
            Pw = CA._pose_mats(info, out, parent, f, cache) @ info.rest_rel[bone]
            loc, q, _ = (Pw.inverted() @ CA._pose_mats(info, out, bone, f, cache)).decompose()
            e = (B @ q.to_matrix() @ B.transposed()).to_euler("XYZ")
            return tuple(B @ loc), (math.degrees(e.x), math.degrees(e.y), math.degrees(e.z))

        holds = []
        if a > 0:
            holds.append((a - 1, own_params(a - 1)))
        if b < c.N:
            holds.append((b + 1, own_params(b + 1)))
        for key in [k for k in c.tracks if k[0] == bone]:
            c.tracks[key] = [k for k in c.tracks[key] if not (a - 1 <= k[0] <= b + 1)]
        for f, (loc, rot) in holds:
            c.k(bone, f, loc=loc, rot=rot, i="linear")
        prev = None
        for f in range(a, b + 1):
            cache = {}
            W = CA._pose_mats(info, out, hb, f, cache) @ rel
            k = 0.0
            if blend_out and f > b - blend_out:
                k = (f - (b - blend_out)) / float(blend_out)
                k = k * k * (3 - 2 * k)
            if k > 0:
                lw, qw, _ = W.decompose()
                lo, qo, _ = own[f].decompose()
                W = Matrix.LocRotScale(lw.lerp(lo, k), qw.slerp(qo, k), Vector((1, 1, 1)))
            Pw = CA._pose_mats(info, out, parent, f, cache) @ info.rest_rel[bone]
            basis = Pw.inverted() @ W
            loc, q, _ = basis.decompose()
            Rw = B @ q.to_matrix() @ B.transposed()
            e = Rw.to_euler("XYZ", prev) if prev is not None else Rw.to_euler("XYZ")
            prev = e
            c.k(bone, f, loc=tuple(B @ loc), rot=(math.degrees(e.x), math.degrees(e.y), math.degrees(e.z)),
                i="linear")


def juice_at_mouth(head_rot=(6.0, 2.0, 0.0)):
    """The juice box at its mouth, turned half round about Z so its straw bends back into the mouth, the crown
    as head() keys it (down, tilt, turn): the box's centre in the body's rest frame, and the `juice` bone's
    location key that puts it there."""
    st = S.JUICE_STRAW[-1]
    tip = (-st[0], -st[1], S.JUICE_SIZE[2] / 2 + st[2])
    mouth_p = tuple(crown_matrix(*head_rot) @ Vector((0.0, S.front_point(0.0, S.MOUTH_Z)[1] + 0.003,
                                                      S.MOUTH_Z - 0.004)))
    centre = tuple(mouth_p[k] - tip[k] for k in range(3))
    return centre, tuple(centre[k] - S.JUICE_REST[k] for k in range(3))


def juice_grip():
    """The juice box in the left hand's frame: upright in its palm, the straw up."""
    from mathutils import Euler
    pc = Vector(S.palm_centre(1.0))
    hand_rest = RIG_INFO.rest["hand_L"]
    box_rest = RIG_INFO.rest["juice"]
    # in the hand bone's rest frame: the box against the palm side, turned so its straw follows the thumb
    F = _F0
    centre = pc + F @ Vector((-0.032, 0.004, 0.006))
    up = Vector(F.col[1])
    fwd = -Vector(F.col[0])
    zt = up.normalized()
    yt = (fwd - zt * fwd.dot(zt)).normalized()
    xt = yt.cross(zt)
    R = Matrix((xt, yt, zt)).transposed()
    want = Matrix.Translation(centre) @ R.to_4x4() @ Matrix.Translation(-Vector(S.JUICE_REST))
    _ = Euler
    return hand_rest.inverted() @ want @ box_rest


# ================================================================ face
def gaze(c, f, x=None, y=None, pupil=None, wet=None, i="ease"):
    if x is not None or y is not None or wet is not None:
        c.ctrl("ctrl_gaze", f, (x, y, wet), i)
    if pupil is not None:
        c.k("ctrl_gaze", f, lscale=(pupil, None, None), i=i)


def lids(c, f, up=None, low=None, shape=None, tilt=None, side="both", i="ease"):
    """tilt + = worried (inner corners up), tilt - = cool or cross."""
    for s in (("L", "R") if side == "both" else (side,)):
        if up is not None or low is not None or shape is not None:
            c.ctrl("ctrl_lid_" + s, f, (up, low, shape), i)
        if tilt is not None:
            c.k("ctrl_lid_" + s, f, lrot=(0.0, 0.0, -tilt if s == "L" else tilt), i=i)


def blink(c, f, base=0.0, dur=5, side="both"):
    lids(c, f, up=base, side=side, i="in")
    lids(c, f + 2, up=1.0, side=side, i="out")
    lids(c, f + dur, up=base, side=side)


def mouth(c, f, shape=None, open_=None, width=None, i="ease"):
    c.ctrl("ctrl_mouth", f, (shape, open_, width), i)


def fx(c, f, blush=None, sheen=None, i="ease"):
    """blush (cheeks), sheen (a gloss over the rind; >= 1 a sweep)."""
    c.ctrl("ctrl_fx", f, (blush, sheen, None), i)


OPEN, HAPPY, CLOSED, DIZZY, WIDE, SPARKLE = range(6)
SMILE, O, WOBBLY, OPEN_SMILE, YAWN, CHEW, FLAT, POUT = range(8)


def chill(c, f, i="ease", smile=0.35, brow=0.0):
    """Its everyday face: a small relaxed smile, the brows easy and a touch low, cool."""
    mouth(c, f, shape=SMILE, open_=0.0, width=smile, i=i)
    brows(c, f, up=-0.15 + brow, tilt=-4.0, i=i)
    lids(c, f, up=0.35, low=0.08, shape=OPEN, tilt=-3.0, i=i)


def rest_pose(c, f=0):
    """Every bone at rest on the main layer (a one-shot starts from rest; later keys at f win)."""
    for name, parent, head_, tail_, deform in S.BONES:
        if name == "root":
            c.k("root", f, loc=(0, 0, 0))
        elif not name.startswith("ctrl_"):
            c.k(name, f, loc=(0, 0, 0), rot=(0, 0, 0), scale=(1, 1, 1), lscale=(1, 1, 1))


def rest_face(c, f=0, i="ease", blush=0.15):
    if f == 0 and not c.loop:
        rest_pose(c, 0)
        # the side layers start at rest too (look, squash)
        c.k("crown", 0, rot=(0, 0, 0), layer="look")
        c.k("cog", 0, scale=(1, 1, 1), loc=(0, 0, 0), layer="sq")
    lids(c, f, up=0.35, low=0.08, shape=OPEN, tilt=-3.0, i=i)
    mouth(c, f, shape=SMILE, open_=0.0, width=0.35, i=i)
    brows(c, f, up=-0.15, tilt=-4.0, i=i)
    gaze(c, f, 0.0, 0.0, pupil=1.0, wet=0.0, i=i)
    fx(c, f, blush=blush, sheen=0.0, i=i)
    lens(c, f, glint=0.0, see=0.0, i=i)
    if f == 0 and not c.loop:
        hands(c, 0, "relaxed")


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


def look(c, f, x, y, turn=None, tilt=None, i="ease", lag=4):
    """The eyes lead, the melon follows a little later, lazily."""
    gaze(c, f, x, y, i=i)
    if turn is not None or tilt is not None:
        head(c, f + lag, turn=turn, tilt=tilt, i=i, layer="look")


def stem_follow(c, gain=1.0):
    """The stem lags the melon: it bows as it rises and falls, swings after a lean or a tilt, each bone after
    the one before; the leaf flops after it, more."""
    up = [("root", "loc", 2, 200.0), ("cog", "loc", 2, 200.0)]
    c.drag("stem_01", "rot", 0, up + [("crown", "rot", 0, -0.6), ("cog", "rot", 0, -0.5)], 3.4, 0.30,
           0.55 * gain, clamp=(-35, 35))
    c.drag("stem_01", "rot", 1, [("crown", "rot", 1, 1.0), ("cog", "rot", 1, 0.8), ("cog", "loc", 0, 160.0)],
           3.2, 0.30, 0.55 * gain, clamp=(-35, 35))
    for k, b in enumerate(S.STEM_BONES[1:]):
        parent = S.STEM_BONES[k]
        for comp in (0, 1):
            c.drag(b, "rot", comp, [(parent, "rot", comp, 1.0)], 3.8 + 0.6 * k, 0.32, (0.45 + 0.1 * k) * gain)
    c.drag("leaf", "rot", 1, up + [("crown", "rot", 1, -1.0), ("cog", "rot", 1, -0.8), ("stem_01", "rot", 1, -0.6)],
           2.8, 0.28, 0.7 * gain, clamp=(-45, 45))
    c.drag("leaf", "rot", 0, [("crown", "rot", 0, 1.0), ("cog", "rot", 0, 0.8), ("cog", "rot", 2, 0.4)], 2.6,
           0.28, 0.6 * gain, clamp=(-30, 30))


def limb_follow(c, gain=1.0):
    """The noodle arms lag the body: they droop as it rises, swing up as it lands, sway after a tilt; the
    forearms after the arms."""
    up_l = [("root", "loc", 2, -320.0), ("cog", "loc", 2, -320.0)]
    up_r = [("root", "loc", 2, 320.0), ("cog", "loc", 2, 320.0)]
    c.drag("arm_L_01", "rot", 1, up_l, 3.6, 0.36, gain)
    c.drag("arm_R_01", "rot", 1, up_r, 3.6, 0.36, gain)
    c.drag("arm_L_01", "rot", 1, [("cog", "rot", 1, 1.0)], 3.4, 0.36, 0.6 * gain)
    c.drag("arm_R_01", "rot", 1, [("cog", "rot", 1, 1.0)], 3.4, 0.36, 0.6 * gain)
    c.drag("arm_L_02", "rot", 1, [("arm_L_01", "rot", 1, 1.0)], 4.5, 0.38, 0.35 * gain)
    c.drag("arm_R_02", "rot", 1, [("arm_R_01", "rot", 1, 1.0)], 4.5, 0.38, 0.35 * gain)


def follow(c, stem_gain=1.0, limb_gain=0.6):
    stem_follow(c, stem_gain)
    if limb_gain:
        limb_follow(c, limb_gain)


# ================================================================ key poses (shared by several clips)
# the frames each clip keys a hand behind it on purpose (behind its head, behind its back), per side: the motion
# check lets a hand be behind the melon only round these (melow_preview.BEHIND_SLACK)
BEHIND = {}
# each clip's arm keys, per side, as arm_bake found them (clip name, side): the motion check reads them
ARM_KEYS = {}


def meant_behind(c, side, f):
    BEHIND.setdefault(c.name, {}).setdefault(side, []).append(f)


def hands_behind_head(c, f, i="ease", side="both", tilt=0.0):
    """Both hands laced behind its head, the elbows out and up over the shoulders: the laid-back pose."""
    for s in (("L", "R") if side == "both" else (side,)):
        meant_behind(c, s, f)
        sg = 1.0 if s == "L" else -1.0
        t = (0.215, 0.135, 0.630 + 0.02 * sg * tilt)
        arm_to(c, s, f, t, root=shoulder_at(-5.0, 0.50), pole=(1.0, 0.2, 0.6), hand=(-0.6, 0.5, 0.2),
               thumb=(0.0, -0.3, 1.0), i=i, clamp=True, fingers_="hold")


def hand_by_head(c, side, f, i="ease", fingers_="relaxed"):
    """A hand up by the side of its head, in front of its widest line, the elbow bent and dropped: on the way
    between behind its head and down by its side (over the shoulder, never round behind the melon nor flung out
    at full stretch)."""
    arm_to(c, side, f, (0.33, -0.10, 0.58), root=shoulder_at(5.0, 0.47), pole=(0.6, 0.0, -0.8), clamp=True,
           i=i, fingers_=fingers_)


def hands_behind_back(c, f, i="ease", side="both"):
    """Both hands clasped behind its back, the elbows out: a cool stroll."""
    for s in (("L", "R") if side == "both" else (side,)):
        meant_behind(c, s, f)
        arm_to(c, s, f, (0.17, 0.22, 0.27), root=shoulder_at(-15.0, 0.43), pole=(1.0, 0.3, -0.2),
               hand=(-0.8, 0.35, -0.25), thumb=(0.0, 0.0, 1.0), i=i, clamp=True, fingers_="hold")


HIP = (20.0, 0.300)       # where a hand rests on its hip: degrees from its side toward the front, height
HIP_POLE = (0.75, 0.55, 0.25)


def hip_hand():
    """Its left hand resting on its hip (authored for the left side, the body's rest frame): the palm flat on the
    rind low on its side a little to the front, the back of the hand out, the fingers on along the forearm's way
    (no bend at the wrist), down and forward round the melon, the elbow out and back. (palm, hand, thumb)."""
    th = math.radians(-HIP[0])
    q = Vector(S.surface_along((0.0, 0.0, HIP[1]), (math.cos(th), math.sin(th), 0.0)))
    n = Vector(tuple(S.body_normal(np.array(tuple(q)))))
    palm = q + n * (S.PALM_R[0] * 0.8 + 0.003)
    root = Vector(S.ARM_ROOT)
    hd = Vector((0.0, -0.5, -0.85))
    for _ in range(6):
        _, fore, _, _ = _solve(root, palm - hd * S.HAND_C, HIP_POLE)
        hd = (fore - n * fore.dot(n)).normalized()
    return tuple(palm), tuple(hd), tuple(hd.cross(n).normalized())


def hand_on_hip(c, side, f, i="ease"):
    """Its hand resting on its hip, the elbow out (its rest pose's right hand)."""
    palm, hd, thumb = hip_hand()
    arm_to(c, side, f, palm, root=shoulder(0.0, 0.0, 0.0), pole=HIP_POLE, hand=hd, thumb=thumb, i=i,
           fingers_="rest")


def relaxed_arms(c, f, i="ease", swing=0.0):
    """The arms hanging easy, elbows soft, a little back."""
    for s, sw in (("L", swing), ("R", -swing)):
        arm(c, s, f, raise_=6.0, fwd=-4.0 + sw, elbow=14.0, wrist=8.0, i=i)
        fingers(c, s, f, "relaxed", i=i)


def finger_gun(c, side, f, aim=(0.75, -0.62, 0.25), i="ease", reach=1.0, cock=0.0):
    """A finger gun pointed out at the viewer's side: the arm out, the index along `aim`, the thumb up; cock +
    tips the hand up (the recoil)."""
    a = Vector(aim).normalized()
    up = Vector((0.0, 0.0, 1.0))
    up = (up - a * up.dot(a)).normalized()
    hd = (a + up * math.tan(math.radians(cock))).normalized()
    root = Vector(shoulder(0.05, 0.05, 0.0))
    target = root + a * (0.13 + 0.07 * reach) + Vector((0.0, 0.0, 0.02))
    arm_to(c, side, f, tuple(target), root=tuple(root), pole=(0.35, 0.2, -0.9), hand=tuple(hd), thumb=tuple(up),
           i=i, clamp=True, fingers_="gun")


# the arm that pushes its glasses up: the shoulder slid round onto its cheek, the elbow down in front of it (not out
# to its side: the arm would lie along its face, the forearm sunk in its cheek), the forearm up to the bridge
# to the bridge; the hand comes up from in front, its fingers turned back to it, the palm well off the lenses
PUSH_ROOT = shoulder_at(60.0, 0.44, 0.016)
PUSH_POLE = (0.3, -0.85, -0.45)
PUSH_HAND = (-0.5, 0.6, 0.8)
PUSH_THUMB = (-1.0, 0.3, -0.3)


def push_glasses(c, side, f, down, head_rot=(0.0, 0.0, 0.0), i="ease", press=0.0, approach=None, root=None):
    """The hand's index fingertip on the bridge of the glasses (down as glasses() keys it at that frame, the
    crown as head() keys it); press + pushes the fingertip that much into the bridge (meters); `approach`
    (x out, y toward the viewer, z down, meters) holds the fingertip that far off the bridge in the same hand
    pose, on its way in (so the arm never rolls between the two)."""
    d, t, tu = head_rot
    if side == "R":
        t, tu = -t, -tu          # authored for the left side: the right side's world mirrored
    tip = Vector(bridge_point(down, (d, t, tu), off=(0.0, -0.006 + press, -0.006)))
    if approach is not None:
        tip += Vector((approach[0], -approach[1], -approach[2]))
    hd = Vector(PUSH_HAND).normalized()
    thumb = Vector(PUSH_THUMB).normalized()
    F = _frame(hd, thumb)
    palm = tip - F @ fingertip(None, "index")
    arm_to(c, side, f, tuple(palm), root=PUSH_ROOT if root is None else root, pole=PUSH_POLE, hand=tuple(hd),
           thumb=tuple(thumb), i=i, clamp=True, fingers_="point")


def stance(c, f, i="ease", k=1.0):
    """Its cool stance: the weight on its right foot, leaning back a touch, the top cocked."""
    body(c, f, tilt=-3.0 * k, lean=-3.0 * k, x=0.006 * k, i=i)
    head(c, f, tilt=4.0 * k, down=-2.0 * k, i=i)


LOUNGE = dict(lean=-10.0, tilt=-30.0, turn=24.0)
# the legs out to screen right of the reclined melon, the right shin crossed over the left at the ankles
LOUNGE_LEGS = (dict(kick=10.0, out=44.0, foot_up=-8.0, foot_turn=10.0),
               dict(kick=30.0, out=-54.0, lift=0.02, foot_up=-14.0, foot_turn=-6.0))


def lounge_legs(c, f, legs_=LOUNGE_LEGS, i="ease", k=1.0):
    for side, kw in zip(("L", "R"), legs_):
        leg(c, side, f, i=i, **{n: v * k for n, v in kw.items()})


def lounge_pose(c, f, i="ease", breath=0.0, k=1.0, arms=True):
    """Lying back as on a deck chair: the melon reclined in the screen plane toward screen left on its bottom,
    turned a little toward screen right so the face stays to you (the head held up out of the recline), hands
    behind its head with the elbows out, the legs stretched out to screen right, crossed at the ankles: a
    silhouette that reads as lounging at any size."""
    lean, tilt, turn = (LOUNGE[n] * k for n in ("lean", "tilt", "turn"))
    body(c, f, lean=lean, turn=turn, tilt=tilt, z=floor_z(lean, tilt, turn) + breath, y=0.02 * k, x=-0.05 * k,
         i=i)
    head(c, f, down=4.0 * k, tilt=10.0 * k, i=i)
    if arms:
        hands_behind_head(c, f, i=i)
    plant_both(c, f, w=0.0, off=(0, 0, 0), i=i)
    lounge_legs(c, f, i=i, k=k)


def asleep_face(c, f, i="ease"):
    """Asleep behind its glasses: the glasses slid a little down so its shut eyes show over the frame, the
    brows easy, the mouth a little open."""
    glasses(c, f, 0.55, i=i)
    lids(c, f, up=1.0, low=0.0, shape=CLOSED, tilt=0.0, i=i)
    brows(c, f, up=-0.25, tilt=2.0, i=i)
    mouth(c, f, shape=O, open_=0.08, width=-0.3, i=i)
    gaze(c, f, 0.0, -0.2, pupil=1.0, wet=0.0, i=i)
    fx(c, f, blush=0.25, sheen=0.0, i=i)
    lens(c, f, glint=0.0, see=0.0, i=i)


def brow_raise(c, f, side="L", up=1.0, dur=14, i="ease"):
    """One brow up and down again: a cool 'oh?'."""
    brows(c, f, up=0.0, tilt=0.0, side=side, layer="raise")
    brows(c, f + 4, up=up, tilt=-6.0 * up, side=side, i="out", layer="raise")
    brows(c, f + dur, up=0.0, tilt=0.0, side=side, layer="raise")


def nod(c, f, amp=7.0, dur=8, layer="nod"):
    """A crisp little nod (the crown down and back)."""
    head(c, f, down=0.0, layer=layer)
    head(c, f + 3, down=amp, i="out", layer=layer)
    head(c, f + dur, down=0.0, layer=layer)


def snap_fingers(c, side, f, at=None, i="ease"):
    """A snap with the hand up by the shoulder: ready, then the snap two frames later (event finger_snap)."""
    t = at or (0.36, -0.14, 0.50)
    arm_to(c, side, f, t, root=shoulder(0.03, 0.04, 0.0), pole=(0.6, 0.4, -0.7), hand=(0.15, -0.35, 1.0),
           thumb=(-1.0, -0.5, 0.0), i=i, clamp=True, fingers_="snap_ready")
    arm_to(c, side, f + 2, (t[0], t[1], t[2] - 0.012), root=shoulder(0.03, 0.04, 0.0), pole=(0.6, 0.4, -0.7),
           hand=(0.15, -0.30, 1.0), thumb=(-1.0, -0.5, 0.0), i="snap", clamp=True, fingers_="snap")


# ================================================================ registry
# the jelly's 45 clips (src/motion/meta.rs DEFAULTS): Melow keeps their names, frames, loops and layers so the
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
# the slots the engine already fills with a kind's own clip where it has one (src/motion/director.rs): Melow's
# clips under those names play there with no engine change, as long as the engine's table says
SLOT_FRAMES = {"fall_brace": 8, "watch_glance": 45, "wake_up": 84}
# off the floor for part of the clip: feet may leave it, the body may go under it (the runtime places it)
AIRBORNE = {"roll_loop", "grabbed_kick", "grabbed_dangle", "fall_tumble", "cling_wall_loop", "wall_hop_down",
            "hang_top_loop", "hang_snap_drop", "hide_burrow", "hide_dive", "peek_side_loop", "peek_loop",
            "fall_brace", "grabbed_chill", "grabbed_spin_grab_glasses"}
# the feet glide or leave the floor on purpose
NO_SKATE = AIRBORNE | {"walk_waddle", "walk_start", "jog", "walk_stop", "walk_stop_right", "walk_turn",
                       "idle_hop", "land_bounce", "land_cool", "chase_hoop_jump", "come_back_tada", "surprised_pop",
                       "slow_dance", "dance_loop", "idle_trip", "play_marble", "idle_sneeze", "sleep_enter",
                       "sleep_loop", "sleep_lounge", "wake_up", "sunbathe", "idle_peek", "idle_balance",
                       "yawn_stretch_cool", "air_guitar", "idle_stretch", "dizzy", "eat_berry", "recolor_wash",
                       "suds_hiccup", "nudge_knock", "lazy_high_five", "proud_bubble", "pet_loop", "idle_lookaround",
                       "moonwalk_lap",
                       # its own play: a foot lifted to flick or balance the ball, sitting down by its juice
                       "ball_flick_up", "ball_foot_lounge", "juice_settle", "juice_sip", "juice_toast", "juice_done"}

# the events the jelly's engine knows keep their names; these are new (the runtime ignores what it does not know)
EVENTS = {
    "known": ["impact", "push_off", "land", "snap", "launch", "through_hoop", "film_formed", "branch",
              "berry_grab", "berry_toss", "berry_in_mouth", "swallow", "film_flash", "burp_bubble", "hiccup",
              "foam_drop", "bubble_grow", "proud_bubble_spawn", "drip", "knock", "film_pop", "jump", "beat",
              "wipe_start", "shake", "bat", "through_hole", "on_loop", "drop", "chase", "sneeze", "tada",
              "dust_puff", "sparkle", "tap", "snore"],
    "new": {
        "finger_snap": "a snap of its fingers (a sound; none yet): socket_hand_L or socket_hand_R, whichever is up",
        "ting": "the light sweeps across its lenses (ctrl_glasses.x over 1): a little star at socket_glasses",
        "glasses_push": "its finger pushes the glasses back up (a tiny click; none yet): socket_glasses",
        "sip": "a sip from the juice box's straw (a sound; none yet): socket_mouth",
        "strum": "an air guitar strum (a sound; none yet)",
        "pew": "a finger gun fires (a tiny 'pew' puff at the index tip; none yet): socket_hand_L",
        "high_five": "its hand meets the pointer (a little clap): socket_hand_L",
    },
    "film_events": "the jelly's film_* events keep their frames so the engine's timing holds; Melow has no film: "
                   "film_flash is a ting of its lenses, film_pop a pop, film_formed nothing",
}

ROLES = {}
PARTIAL = bool(_os.environ.get("MELOW_PARTIAL"))


def build_all():
    import melow_clips_antics as AT
    import melow_clips_core as CO
    import melow_clips_idle as ID
    import melow_clips_own as OW
    import melow_clips_play as PL
    import melow_clips_toys as TY
    import melow_clips_walk as WK
    fns = CO.CORE + AT.ANTICS + WK.WALK + OW.OWN + PL.PLAY + TY.TOYS + ID.IDLE
    only = [n for n in _os.environ.get("MELOW_ONLY", "").split(",") if n]
    if only:
        fns = [fn for fn in fns if fn.__name__ in only]
    clips = [fn() for fn in fns]
    assert not KEY_ERRORS, "keys outside their clip:\n  " + "\n  ".join(KEY_ERRORS)
    names = [c.name for c in clips]
    assert len(set(names)) == len(names), "a clip name twice"
    shared = [c for c in clips if not c.own]
    if not PARTIAL and not only:
        missing = set(SHARED_FRAMES) - {c.name for c in shared}
        assert not missing, "the jelly's clips Melow lacks: %s" % sorted(missing)
    print("\n".join(ARM_WARN))
    assert not ARM_WARN, "arms that cannot reach:\n  " + "\n  ".join(ARM_WARN)
    for c in clips:
        arm_bake(c)
        keep_hands_out(c)
        attach_pass(c)
        if c.name not in AIRBORNE:
            keep_on_floor(c)
        TY.toy_pass(c)
    if _os.environ.get("MELOW_ARM_FAST"):
        print("arm keys far apart for their frames:\n  " + "\n  ".join(ARM_FAST))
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
        ROLES[c.name] = "melow" if c.own else "shared"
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


# the gaits (meta "gaits") are melow_clips_walk.GAITS, from the numbers its clips are planned with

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


# ================================================================ retiming
def retime(c, frames, marks):
    """Moves every key and event of a built clip along a piecewise-linear map of its frames."""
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


# where the engine could play Melow's own clips (a proposal for the motion engine: src/motion/director.rs)
DIRECTOR_SLOTS = {
    "walk_start": "a walk begun from a standstill (slower than 0.3 m/s): its first steps, played out; it lands in "
                  "walk_waddle's frame 0",
    "jog": "in a hurry, in place of the roll (the behaviour's roll, a chase, faster than 0.62 m/s until under "
           "0.52): gaits.jog",
    "walk_stop": "a walk ending (it stops at its spot): from walk_waddle's frame 0, its feet together and the "
                 "melon square to you, into the idle's stance",
    "walk_stop_right": "as walk_stop, from walk_waddle's frame 12 (its right foot down): the engine stops from the "
                       "foot last down, as far into the stop as the walk is past it",
    "walk_turn": "a walk turning round (the facing flips): the pivot, square to you at the flip, into the walk",
    "hands_behind_head": "an idle scene, among the fidgets",
    "grabbed_chill": "GrabbedDangle's place: held, carried slowly (after the kick)",
    "grabbed_spin_grab_glasses": "Panic (GrabbedPanicLoop's place): carried faster than 1.3 m/s or spun, until "
                                 "carried slowly for 0.8 s",
    "land_cool": "LandHeavy: a landing at 6 m/s or more, the glasses slipping and pushed back up",
    "fall_brace": "Brace: falling, the last 0.2 s before the floor (already played where the asset has it)",
    "sleep_lounge": "SleepTurn: asleep 40 s, then every 35 to 80 s (starts and ends in sleep_loop's pose)",
    "wake_up": "WakeUp: waking, from sleep_loop's pose, as made (already played where the asset has it)",
    "watch_glance": "the MeetingSoon reaction, on the overlay (already played where the asset has it)",
    "glasses_peek": "an antic: SlowBlink's other act (54 frames), at the pointer",
    "finger_guns": "the pointer near and still while it rests: the play, in turn with the shaka",
    "shaka": "an antic: Wave's other act (60 frames), at the pointer; and the play in turn with finger_guns",
    "lazy_high_five": "the pointer resting over its hand within reach (0.3 to 0.7 m up, 0.2 to 0.6 m ahead): "
                      "once, then 6 s before the next",
    "snap_nod": "an antic: Sneeze's other act (66 frames)",
    "slow_dance": "an antic: Hum's other act (120 frames); and once as music starts, before dance_loop",
    "air_guitar": "an antic: Trip's other act (78 frames)",
    "sip_juice": "an antic: Balance's other act (90 frames)",
    "sunbathe": "an idle scene, among the fidgets (120 frames)",
    "leaf_flick": "an antic: Hop's other act (36 frames); and after a petting",
    "yawn_stretch_cool": "the Sleepy reaction, on the overlay (in place of sleepy_yawn), and Stretch's other act",
    "moonwalk_lap": "an antic: PeekAround's other act (84 frames): a moonwalk back and a glide home",
    "remark_cool": "the Remark reaction, on the overlay (in place of the procedural glance and nods)",
    "shades_polish": "an idle scene, among the fidgets (152 frames): from its rest pose and back, the glasses off "
                     "in its hand from frame 14 to 125",
    "belly_bongos": "an idle scene, among the fidgets (120 frames): from its rest pose and back",
    "doze_catch": "an idle scene, among the fidgets (150 frames): from its rest pose and back",
    "air_coin_flip": "an idle scene, among the fidgets (126 frames): from its rest pose and back",
    "nail_buff": "an idle scene, among the fidgets (114 frames): from its rest pose and back",
    "cloud_gaze": "an idle scene, among the fidgets (165 frames): from its rest pose and back",
}
