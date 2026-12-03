"""Sprig's clips, authored as sparse key poses (creature_anim conventions).

Sprig is a little potted plant, earnest, curious and sunny. Its pot is clay: it rocks and tips as one stiff
round mass (a soft squash only), quick little accents (a hop, a bob, a pop of petals), the eyes always leading.
Its leaves and its bud are its hair and its mood: they lag and bounce after everything (springs baked down the
stem, on the bud and on each leaf), lean toward the light, spread to bask, fold in when it is worried, held or
asleep, droop when it is sad. Clips are authored for the screen-right side (creature left, +X); every channel of
a one-shot clip is keyed at frame 0 from rest.
"""

import math

import numpy as np
from mathutils import Euler, Matrix, Vector

import creature_anim as CA
import sprig_spec as S


class Clip(CA.Clip):
    spec = S
    own = False   # True for the clips only Sprig has
    toy = None    # a clip of its own play with a toy: the toy's track and cues (sprig_clips_toys.py)

    def __init__(self, *a, **kw):
        super().__init__(*a, **kw)
        self.eul = {}
        self.attach = []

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


COG_Z = 0.200


def _euler(c, key, m3):
    prev = c.eul.get(key)
    e = m3.to_euler("XYZ", prev) if prev is not None else m3.to_euler("XYZ")
    c.eul[key] = e
    return (math.degrees(e.x), math.degrees(e.y), math.degrees(e.z))


# ================================================================ body
def body(c, f, tilt=None, lean=None, turn=None, x=None, y=None, z=None, i="ease", layer="main"):
    """The pot about its middle. tilt + rocks its top toward screen right, lean + toward the viewer, turn +
    turns its face toward screen right; x y z move it (meters)."""
    rot = None if tilt is None and lean is None and turn is None else (lean, tilt, turn)
    loc = None if x is None and y is None and z is None else (x, y, z)
    c.k("cog", f, rot=rot, loc=loc, i=i, layer=layer)


def squash(c, f, s, i="ease", layer="sq", wide=None):
    """Squash (s < 1) or stretch (s > 1) on Z, the volume kept across, the feet kept on the floor: clay, so a
    little only (SQUASH_LIMITS)."""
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
    """The pot's upper half (its rim, its soil and all that grows out of it, the face's top): down + nods the face
    down, tilt + cocks its top toward screen right, turn + turns the face toward screen right (degrees)."""
    c.k("crown", f, rot=(down, tilt, turn), i=i, layer=layer)


# ---------------------------------------------------------------- the body on the floor in any pose
_SAMPLES = None


def _body_samples():
    """Points of the pot's outside (its profile up to the rim, round it), relative to the cog's height."""
    global _SAMPLES
    if _SAMPLES is None:
        pts = []
        prof = S.PROFILE[::3]
        for r, z in prof:
            if z > S.RIM_Z[1] + 1e-3:
                continue
            n = max(1, int(r / 0.012))
            for k in range(0, 48):
                a = 2 * math.pi * k / 48
                if r < 1e-4 and k:
                    break
                pts.append(Vector((r * math.cos(a), r * math.sin(a), z - COG_Z)))
        _SAMPLES = pts
    return _SAMPLES


RIG_INFO = None   # creature_anim.RigInfo of the built rig, set by build_sprig before the clips are built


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


def _leaf_samples():
    """Each leaf's tip and the edges of its blade at rest, by leaf bone."""
    out = {}
    for nm in S.LEAF_NAMES:
        pts = []
        W = S.LEAVES[nm][4]
        for s in (0.35, 0.6, 0.85, 1.0):
            p = Vector(S.leaf_point(nm, s))
            if s >= 1.0:
                pts.append(p)
                continue
            tang = (Vector(S.leaf_point(nm, s + 0.01)) - Vector(S.leaf_point(nm, s - 0.01))).normalized()
            n = Vector(S._norm(S.LEAVES[nm][3]))
            across = n.cross(tang).normalized()
            for w in (-1.0, 1.0):
                pts.append(p + across * (w * 0.45 * W))
        out["leaf_%s_02" % nm] = pts
    return out


_LEG_PTS = _leg_samples()
_LEAF_PTS = _leaf_samples()
FLOOR_LEAVES = set()     # clips where a leaf may brush the floor (lying down, a hard fall): not lifted for it


def keep_on_floor(c, clearance=0.003, rounds=3):
    """Lifts the body wherever its pose would put it, a foot that is not planted or a leaf under the floor: a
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
            if c.name not in FLOOR_LEAVES:
                for bone, pts in _LEAF_PTS.items():
                    Mb = CA._pose_mats(info, out, bone, f, cache) @ info.rest[bone].inverted()
                    low = min(low, min((Mb @ p).z for p in pts) - 0.004)
            lifts.append(max(0.0, clearance - low))
        if max(lifts) <= 1e-4:
            break
        total = [t + l for t, l in zip(total, lifts)]
        c.tracks.pop(("cog", "floor", "loc"), None)
        for f, lift in enumerate(total):
            if c.hold_last and f == N:
                break
            c.k("cog", f, loc=(0.0, 0.0, lift), i="linear", layer="floor")


HAND_OUT_DEPTH = 0.022     # the palm's centre may sit this far under the pot's surface (a hand on it), no farther
HAND_HIDDEN = 0.075
HAND_OUT_FREE = set()


def keep_hands_out(c, rounds=4):
    """Swings an arm out wherever an in-between would carry its hand into the pot: a smooth per-frame turn of the
    upper arm about the shoulder on the `clear` layer, nothing where the hands are clear."""
    if c.name in HAND_OUT_FREE:
        return
    info = RIG_INFO
    N = c.N
    pc = Vector(S.palm_centre(1.0))
    hand_rest = {sd: info.rest["hand_" + sd] for sd in ("L", "R")}
    total = {sd: [Vector((0.0, 0.0, 0.0)) for _ in range(N + 1)] for sd in ("L", "R")}
    for _ in range(rounds):
        out = CA.evaluate(c, info)
        worst = 0.0
        for sd, sx in (("L", 1.0), ("R", -1.0)):
            local = hand_rest[sd].inverted() @ Vector((sx * pc.x, pc.y, pc.z))
            hs, shs = [], []
            for f in range(N + 1):
                cache = {}
                Mc = CA._pose_mats(info, out, "cog", f, cache) @ info.rest["cog"].inverted()
                hs.append(Mc.inverted() @ (CA._pose_mats(info, out, "hand_" + sd, f, cache) @ local))
                shs.append(Mc.inverted() @ CA._pose_mats(info, out, "arm_%s_01" % sd, f, cache).translation)
            H = np.array([tuple(h) for h in hs])
            dd = S.body_sdf(H) - S.PALM_R[0]
            nn = S.body_normal(H)
            need = []
            for f in range(N + 1):
                depth = -float(dd[f])
                v = Vector((0.0, 0.0, 0.0))
                if HAND_OUT_DEPTH - 0.004 < depth < HAND_HIDDEN:
                    n = Vector(tuple(nn[f]))
                    arm_v = hs[f] - shs[f]
                    axis = arm_v.cross(n)
                    if axis.length > 1e-6 and arm_v.length > 1e-6:
                        ang = math.atan2(depth - HAND_OUT_DEPTH + 0.006, arm_v.length)
                        v = axis.normalized() * ang
                        worst = max(worst, depth - HAND_OUT_DEPTH)
                need.append(v)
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
            for f in range(N + 1):
                total[sd][f] = total[sd][f] + sm[f]
        if worst <= 1e-3:
            break
        for sd in ("L", "R"):
            c.tracks.pop(("arm_%s_01" % sd, "clear", "rot"), None)
            if max(v.length for v in total[sd]) < 1e-5:
                continue
            for f in range(N + 1):
                if c.hold_last and f == N:
                    break
                v = total[sd][f]
                m = Matrix.Rotation(v.length, 3, v.normalized()) if v.length > 1e-9 else Matrix.Identity(3)
                e = m.to_euler("XYZ")
                c.k("arm_%s_01" % sd, f, rot=(math.degrees(e.x), math.degrees(e.y), math.degrees(e.z)), i="linear",
                    layer="clear")
        if c.loop:
            for sd in ("L", "R"):
                key = ("arm_%s_01" % sd, "clear", "rot")
                if key in c.tracks:
                    c.tracks[key] = [k for k in c.tracks[key] if k[0] < N]


LEAF_OUT_MARGIN = 0.003    # a leaf lifted out of the pot is lifted this far clear of it
LEAF_OUT_FREE = set()      # clips whose leaves are left as authored (none)
_LEAF_VERTS = None


def _leaf_verts():
    """Each leaf's blade at rest (the built sprig_leaves' vertices) with its weights on its petiole and blade."""
    global _LEAF_VERTS
    if _LEAF_VERTS is None:
        import bpy
        import sprig_geo as G
        import sprig_rig as RG
        ob = bpy.data.objects["sprig_leaves"]
        co = np.array([tuple(v.co) for v in ob.data.vertices])
        co = np.concatenate([co, np.ones((len(co), 1))], axis=1)
        W = RG.leaf_weights(ob)
        li = G.ANALYTIC["sprig_leaves"]["info"][:, 0]
        _LEAF_VERTS = {}
        for k, nm in enumerate(S.LEAF_NAMES):
            m = li == k
            _LEAF_VERTS[nm] = (co[m], W["leaf_%s_01" % nm][m], W["leaf_%s_02" % nm][m])
    return _LEAF_VERTS


def _deform(info, out, bone, f, cache):
    return np.array(CA._pose_mats(info, out, bone, f, cache) @ info.rest[bone].inverted())


def leaf_depths(c, out=None):
    """Per leaf and frame of an evaluated clip: how deep its blade goes into the pot (S.pot_depth), and how far its
    deepest point is from the petiole's root."""
    info = RIG_INFO
    out = CA.evaluate(c, info) if out is None else out
    verts = _leaf_verts()
    res = {nm: [] for nm in S.LEAF_NAMES}
    for f in range(c.N + 1):
        cache = {}
        Dc, Dk = _deform(info, out, "cog", f, cache), _deform(info, out, "crown", f, cache)
        for nm in S.LEAF_NAMES:
            co, w1, w2 = verts[nm]
            M1 = _deform(info, out, "leaf_%s_01" % nm, f, cache)
            M2 = _deform(info, out, "leaf_%s_02" % nm, f, cache)
            p = (co @ M1.T) * w1[:, None] + (co @ M2.T) * w2[:, None]
            d, _ = S.pot_depth(p[:, :3], Dc, Dk)
            k = int(np.argmax(d))
            root = M1 @ np.array(tuple(S.LEAVES[nm][0]) + (1.0,))
            res[nm].append((float(d[k]), float(np.linalg.norm(p[k, :3] - root[:3]))))
    return res


def keep_leaves_out(c, rounds=5):
    """Lifts a leaf wherever an in-between (a spring's swing, a blend between two poses) would carry its blade into
    the pot (its rim, its wall, its soil): a smooth per-frame lift of its petiole about its root on the `clear`
    layer, in the crown's frame as the leaves are keyed, nothing where the leaves are clear. The scenes are
    authored with their leaves over the rim; this only catches what the springs add."""
    if c.name in LEAF_OUT_FREE:
        return
    N = c.N
    total = {nm: [0.0] * (N + 1) for nm in S.LEAF_NAMES}
    for _ in range(rounds):
        res = leaf_depths(c)
        worst = max(d for nm in S.LEAF_NAMES for d, _ in res[nm])
        if worst <= 5e-4:
            break
        for nm in S.LEAF_NAMES:
            need = [math.degrees(math.atan2(d + LEAF_OUT_MARGIN, max(r, 0.05))) if d > 0.0 else 0.0
                    for d, r in res[nm]]
            if c.loop:
                need[0] = need[N] = max(need[0], need[N])
            sm = []
            for f in range(N + 1):
                acc, wsum = 0.0, 0.0
                for g in range(f - 6, f + 7):
                    gg = g % N if c.loop else min(max(g, 0), N)
                    w = 1.0 - abs(g - f) / 7.0
                    acc += need[gg] * w
                    wsum += w
                peak = max(need[(g % N) if c.loop else g] for g in range(f - 3, f + 4) if c.loop or 0 <= g <= N)
                sm.append(max(acc / wsum, 0.75 * peak))
            total[nm] = [t + s for t, s in zip(total[nm], sm)]
        for nm in S.LEAF_NAMES:
            b = "leaf_%s_01" % nm
            c.tracks.pop((b, "clear", "rot"), None)
            if max(total[nm]) < 1e-4:
                continue
            la = LEAF_AXES[nm][1]
            for f in range(N + 1):
                if (c.hold_last or c.loop) and f == N:
                    break
                e = Matrix.Rotation(math.radians(total[nm][f]), 3, la).to_euler("XYZ")
                c.k(b, f, rot=(math.degrees(e.x), math.degrees(e.y), math.degrees(e.z)), i="linear", layer="clear")


def floor_z(lean=0.0, tilt=0.0, turn=0.0, clearance=0.003):
    """cog z offset that puts the pot's lowest point `clearance` over the floor for a lean, tilt and turn."""
    R = CA.world_rot_matrix((lean, tilt, turn))
    low = min((R @ p).z for p in _body_samples())
    return (clearance - low) - COG_Z


# ================================================================ arms: two bones and an elbow, aimed by IK
ARM_WARN = []
_A0 = Vector(S.arm_dir(1.0))
_F0 = S.hand_frame(1.0)
_V0 = Vector(_F0.col[0])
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
    """A shoulder slid round the pot (authored for the left side): fwd toward the viewer, up, inward."""
    r = S.ARM_ROOT
    return (r[0] - inward, r[1] - fwd, r[2] + up)


def shoulder_at(front_deg=0.0, z=None, inset=0.026):
    """A shoulder slid round the pot (left side): `front_deg` degrees from its side toward the front, at height z,
    `inset` under the clay."""
    z = S.ARM_ROOT[2] if z is None else z
    th = math.radians(-front_deg)
    d = (math.cos(th), math.sin(th), 0.0)
    p = S.surface_along((0.0, 0.0, z), d)
    n = S.body_normal(np.array(p))
    return (p[0] - n[0] * inset, p[1] - n[1] * inset, p[2] - n[2] * inset)


def _frame(z, y):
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


def arm_to(c, side, f, target, root=None, pole=(0.55, 0.65, -0.25), hand=None, thumb=None, wrist=0.0, twist=0.0,
           i="ease", layer="main", body=None, clamp=False, fingers_=None):
    """The palm's centre to `target` (authored for the left side, in the body's rest frame; with `body`, a dict of
    to_body's pose words, a world point): the shoulder slides to `root`, the elbow bends toward `pole`; the hand
    points along `hand` with its thumb toward `thumb` (else it carries on from the forearm, bent `wrist` degrees
    toward its palm); `twist` turns the forearm and hand about the forearm. `fingers_` a pose name."""
    sg = 1.0 if side == "L" else -1.0
    rest_root = Vector(S.ARM_ROOT)
    root = rest_root if root is None else Vector(root)
    slide = root - rest_root
    if slide.length > 0.27 + 1e-9:
        ARM_WARN.append("%s f%d %s: shoulder slides %.3f m" % (c.name, f, side, slide.length))
    if body is not None:
        target = to_body(tuple(target), side=sg, **body)
    t = Vector(target)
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


def arm(c, side, f, raise_=0.0, fwd=0.0, elbow=0.0, wrist=0.0, i="ease", layer="main"):
    """Forward kinematics: raise_ + lifts the arm out and up in the screen plane, fwd + swings it toward the
    viewer, elbow + bends the forearm forward, wrist + bends the hand toward its palm (degrees)."""
    sg = 1.0 if side == "L" else -1.0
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


def front(x, z, out=0.05):
    """A point `out` meters in front of the pot's front surface at (x, z)."""
    p = S.front_point(x, z)
    return (p[0], p[1] - out, p[2])


# ---------------------------------------------------------------- the mittens' nubs
# per nub (curl into the palm, spread toward the thumb), degrees; stubby nubs, so the curls are soft
FINGER_POSES = {
    "open": {"thumb": (0.0, 8.0), "index": (0.0, 6.0), "middle": (0.0, 0.0), "pinky": (0.0, -8.0)},
    "spread": {"thumb": (-10.0, 20.0), "index": (-6.0, 16.0), "middle": (-6.0, 0.0), "pinky": (-6.0, -20.0)},
    "relaxed": {"thumb": (16.0, 0.0), "index": (22.0, 2.0), "middle": (28.0, 0.0), "pinky": (34.0, -2.0)},
    "fist": {"thumb": (55.0, 0.0), "index": (85.0, 0.0), "middle": (88.0, 0.0), "pinky": (85.0, 0.0)},
    "point": {"thumb": (50.0, 0.0), "index": (0.0, 0.0), "middle": (85.0, 0.0), "pinky": (85.0, 0.0)},
    "hold": {"thumb": (40.0, 0.0), "index": (55.0, 0.0), "middle": (60.0, 0.0), "pinky": (62.0, 0.0)},
    "grip": {"thumb": (48.0, -4.0), "index": (70.0, 0.0), "middle": (74.0, 0.0), "pinky": (76.0, 0.0)},
    "cup": {"thumb": (20.0, 10.0), "index": (28.0, 4.0), "middle": (30.0, 0.0), "pinky": (32.0, -4.0)},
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


def fingertip(name="index"):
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
    lift = 0.06 * math.sin(math.radians(deg))
    for side in ("L", "R"):
        c.k("foot_" + side, f, rot=(deg, 0.0, 0.0), i=i)
    plant_both(c, f, off=(0.0, 0.0, lift), i=i)


def toe_tap(c, side, f, deg=14.0, dur=10, layer="tap"):
    """A toe tap: the toe lifts (the foot turned about its heel) and comes down, still planted."""
    lift = 0.034 * math.sin(math.radians(deg))
    c.k("foot_" + side, f, rot=(0, 0, 0), i="smooth", layer=layer)
    c.k("foot_" + side, f + dur // 2, rot=(-deg, 0, 0), i="smooth", layer=layer)
    c.k("foot_" + side, f + dur, rot=(0, 0, 0), i="smooth", layer=layer)
    c.plant(side, f, off=(0.0, 0.0, 0.0), i="smooth")
    c.plant(side, f + dur // 2, off=(0.0, -0.005, lift), i="smooth")
    c.plant(side, f + dur, off=(0.0, 0.0, 0.0), i="smooth")


def foot_at_turn(side, deg):
    sx = 1.0 if side == "L" else -1.0
    x, y = sx * S.FOOT_C[0], S.FOOT_C[1]
    a = math.radians(deg)
    return (x * math.cos(a) - y * math.sin(a) - x, x * math.sin(a) + y * math.cos(a) - y, 0.0)


def step_up(c, side, f0, f1, h=0.025, i="smooth"):
    """A little step in place on `side`: the foot lifted h and set back down where it was."""
    c.plant(side, f0, w=1.0, off=(0, 0, 0), i=i)
    c.plant(side, (f0 + f1) // 2, w=1.0, off=(0, -0.006, h), i=i)
    c.plant(side, f1, w=1.0, off=(0, 0, 0), i=i)


# ================================================================ the plant: stem, bud, leaves, petals
def stem(c, f, lean=0.0, tilt=0.0, i="ease", layer="main"):
    """The stem: lean + bows it toward the viewer, tilt + toward screen right (shared down its three bones)."""
    c.k("stem_01", f, rot=(lean * 0.40, tilt * 0.40, 0.0), i=i, layer=layer)
    c.k("stem_02", f, rot=(lean * 0.32, tilt * 0.32, 0.0), i=i, layer=layer)
    c.k("stem_03", f, rot=(lean * 0.28, tilt * 0.28, 0.0), i=i, layer=layer)


def bud(c, f, nod=0.0, tilt=0.0, turn=0.0, i="ease", layer="main"):
    """The bud on its stem: nod + tips it toward the viewer, tilt + toward screen right, turn + turns it."""
    c.k("bud", f, rot=(nod, tilt, turn), i=i, layer=layer)


def _leaf_axes(nm):
    """The leaf's own axes at rest: out (its direction, flat), lift (+ raises its tip), swing (+ toward the viewer;
    the back leaf's toward screen right), roll (+ turns its face toward the viewer; the back leaf's toward screen
    right)."""
    base, _, tip, _, _ = S.LEAVES[nm]
    d = Vector((tip[0] - base[0], tip[1] - base[1], 0.0)).normalized()
    Z = Vector((0.0, 0.0, 1.0))
    lift = d.cross(Z).normalized()
    if nm == "B":
        swing = Vector((0.0, 0.0, -1.0))      # about -Z: +Y toward +X
        roll = d
    else:
        swing = Z if (Z.cross(d)).y < 0 else -Z
        roll = d if d.cross(Vector(S._norm(S.LEAVES[nm][3]))).y < 0 else -d
    return d, lift, swing, roll


LEAF_AXES = {nm: _leaf_axes(nm) for nm in S.LEAF_NAMES}
LEAF_SHARE = ((0.62, 0.7, 0.25), (0.38, 0.3, 0.75))      # (lift, swing, roll) on the petiole, then the blade


def leaf_matrix(nm, lift=0.0, swing=0.0, roll=0.0):
    _, la, sa, ra = LEAF_AXES[nm]
    return (Matrix.Rotation(math.radians(lift), 3, la) @ Matrix.Rotation(math.radians(swing), 3, sa)
            @ Matrix.Rotation(math.radians(roll), 3, ra))


def leaf(c, nm, f, lift=0.0, swing=0.0, roll=0.0, i="ease", layer="main"):
    """One leaf (L, R or B) about its petiole's root and its blade's base: lift + raises its tip, swing + toward
    the viewer (B: toward screen right), roll + turns its face toward the viewer (degrees)."""
    for k, b in enumerate(("leaf_%s_01" % nm, "leaf_%s_02" % nm)):
        sl, ss, sr = LEAF_SHARE[k]
        m = leaf_matrix(nm, lift * sl, swing * ss, roll * sr)
        e = _euler(c, (b, layer), m)
        c.k(b, f, rot=e, i=i, layer=layer)


def leaves(c, f, lift=0.0, swing=0.0, roll=0.0, i="ease", layer="main", back=None, spread=0.0):
    """All three leaves the same way (the back one `back` times as much, else as much); spread + opens the two
    side leaves out and down (flattens them), - closes them up."""
    for nm in S.LEAF_NAMES:
        k = 1.0 if (nm != "B" or back is None) else back
        sw = swing * k if nm != "B" else 0.0
        leaf(c, nm, f, lift=(lift - spread * (0.6 if nm != "B" else 0.3)) * k, swing=sw, roll=roll * k, i=i,
             layer=layer)


# the leaves' poses, each (lift, swing, roll) per leaf. A side leaf's blade starts inside the rim, so it can only
# droop as far as it lies over the rim: turned face up (roll -) it lies flat over it, its tip just under the rim's
# top; the screen right leaf (L) is the lower one and has less room than R (the build's leaf check measures it)
LEAF_POSES = {
    "rest": {"L": (0, 0, 0), "R": (0, 0, 0), "B": (0, 0, 0)},
    "perky": {"L": (18, 6, 8), "R": (18, 6, 8), "B": (12, 0, 0)},
    "spread": {"L": (-10, 4, -22), "R": (-18, 4, -22), "B": (-14, 0, 6)},       # basking: wide, flat and open
    "fold": {"L": (58, -4, -6), "R": (58, -4, -6), "B": (34, 0, 0)},            # closed like a plant at night
    "hug": {"L": (46, 14, -10), "R": (46, 14, -10), "B": (30, 0, 0)},           # folded in, worried
    "droop": {"L": (-18, 8, -48), "R": (-24, 8, -55), "B": (-26, 0, 0)},        # wilting: limp, flat over the rim
    "parachute": {"L": (-4, -12, -34), "R": (-4, -12, -34), "B": (6, 0, 0)},    # a wide canopy, faces up
    "fan": {"L": (4, -6, 38), "R": (4, -6, 38), "B": (14, 0, 0)},               # fanned out wide, faces to you: ta-da
    "streamed": {"L": (8, -18, 0), "R": (-12, 8, 0), "B": (-6, -14, 0)},        # streaming back in a hurry
}


def leaf_pose(c, f, pose, k=1.0, i="ease", layer="main"):
    P = LEAF_POSES[pose] if isinstance(pose, str) else pose
    for nm in S.LEAF_NAMES:
        l, s, r = P[nm]
        leaf(c, nm, f, lift=l * k, swing=s * k, roll=r * k, i=i, layer=layer)


BLOOM_FACE = 34.0       # the opening flower tips this much toward the viewer, so it shows its heart
BLOOM_GROW = 2.3        # the bud (and so its flower) grows this much as it blooms, so the open flower reads at 64 px
BLOOM_SWELL = 1.3       # and this much as it swells just before it pops


PETAL_SCALE = (1.42, 1.14, 0.36)    # an open petal's local scale: much wider, longer, flattened out of its curl


def petal_rot(k, amount):
    """Petal k open by `amount` (0 the bud, 1 open): its local turn about its hinge (lrot, degrees) and its local
    scale (lscale): a curled petal of the bud opens out and flattens into a broad round one."""
    a = max(0.0, amount)
    w = min(1.0, a)
    sc = tuple(1.0 + (PETAL_SCALE[q] - 1.0) * w for q in range(3))
    return (S.PETAL_OPEN_DEG * amount, 0.0, 0.0), sc


def bloom(c, f, amount, i="ease", face=True, pollen=None):
    """The flower open by `amount` (0 the closed bud, 1 open; a little past 1 is the pop's overshoot): the petals
    turned out about their hinges and flattened, the bud tipped toward the viewer to show its heart,
    ctrl_bloom.x keyed with it."""
    for k in range(S.PETALS):
        lr, ls = petal_rot(k, amount)
        c.k("petal_%d" % (k + 1), f, rot=(0.0, 0.0, 0.0), lrot=lr, lscale=ls, i=i)
    if face:
        c.k("bud", f, rot=(BLOOM_FACE * min(max(amount, 0.0), 1.0), 0.0, 0.0), i=i, layer="bloom")
    c.ctrl("ctrl_bloom", f, (max(0.0, min(1.0, amount)), pollen, None), i)


def bud_closed(c, f, i="ease"):
    bloom(c, f, 0.0, i=i, pollen=0.0)


def bloom_pop(c, f0, hold_to, close_to, i_close="ease", grow=True):
    """The bud swells, opens with a little pop of petals (event bloom_pop) and a puff of pollen, holds open from
    f0 + 8 to `hold_to`, and closes again by `close_to`; with `grow`, the bud swells BLOOM_SWELL times before the
    pop and the flower grows BLOOM_GROW times as it opens (on the bud's grow layer), shrinking back gracefully after
    its petals have closed most of the way."""
    if grow:
        bloom_grow(c, f0, hold_to, close_to)
    bloom(c, f0 - 6, 0.0, pollen=0.0)
    bloom(c, f0 - 2, -0.05, i="in", pollen=0.0)
    bloom(c, f0 + 2, 1.14, i="out", pollen=1.0)
    bloom(c, f0 + 6, 0.94, pollen=0.7)
    bloom(c, f0 + 9, 1.0, pollen=0.55)
    bloom(c, hold_to, 1.0, pollen=0.4)
    bloom(c, close_to, 0.0, i=i_close, pollen=0.0)
    c.event("bloom_pop", f0 + 1)


def bloom_grow(c, f0, hold_to, close_to, swell_from=None):
    """The bud's grow layer for a pop at f0: it swells from `swell_from` (else f0 - 10) to BLOOM_SWELL, a little
    squeeze, then pops out past BLOOM_GROW and settles; held to `hold_to`, it shrinks back to its size by a few
    frames after `close_to`, the petals closing ahead of it."""
    s0 = f0 - 10 if swell_from is None else swell_from
    c.k("bud", s0, lscale=(1.0, 1.0, 1.0), layer="grow")
    c.k("bud", f0 - 3, lscale=(BLOOM_SWELL,) * 3, layer="grow")
    c.k("bud", f0 - 1, lscale=(BLOOM_SWELL - 0.06,) * 3, i="in", layer="grow")
    c.k("bud", f0 + 3, lscale=(BLOOM_GROW + 0.18,) * 3, i="out", layer="grow")
    c.k("bud", f0 + 9, lscale=(BLOOM_GROW,) * 3, layer="grow")
    c.k("bud", hold_to, lscale=(BLOOM_GROW - 0.05,) * 3, layer="grow")
    end = min(close_to + 4, c.N)
    mid = hold_to + (end - hold_to) * 2 // 3
    c.k("bud", mid, lscale=(1.0 + (BLOOM_GROW - 1.0) * 0.45,) * 3, i="smooth", layer="grow")
    c.k("bud", end, lscale=(1.0, 1.0, 1.0), i="smooth", layer="grow")


# the lean toward the light (meta light_lean): per bone, degrees about the view axis (the top toward the light, +X)
# for a light all the way to its side, and the leaves' lift for a light right overhead
# A side leaf turned with the stem dips its tip toward the rim on the light's side, and its blade starts inside the
# rim: the one on screen right (L, the lower) turns less than the others. The build's light check runs the engine's
# layer (light.rs) over the rest pose and idle_breathe at the lights it can reach, its droop included, and fails
# if a leaf or the bud goes into the pot.
LIGHT_ACROSS = {"stem_01": 11.0, "stem_02": 10.0, "stem_03": 9.0, "bud": 18.0, "leaf_L_01": 9.0,
                "leaf_L_02": 5.0, "leaf_R_01": 15.0, "leaf_R_02": 8.0, "leaf_B_01": 16.0, "leaf_B_02": 8.0}
LIGHT_UP = {"leaf_L_01": 14.0, "leaf_R_01": 14.0, "leaf_B_01": 9.0}


def lean_light(c, f, dx=0.0, dy=0.0, k=1.0, held=None, i="ease", layer="light"):
    """Turns its stem, bud and leaves toward a light at (dx across, dy up) as the engine's own lean does (the
    meta's light_lean); keys ctrl_light with it (held: 1 the clip owns them, the engine adds nothing)."""
    for b, a in LIGHT_ACROSS.items():
        rot = (0.0, a * dx * k, 0.0)
        if b in LIGHT_UP:
            nm = b.split("_")[1]
            m = Matrix.Rotation(math.radians(a * dx * k), 3, "Y") @ leaf_matrix(nm, lift=LIGHT_UP[b] * dy * k)
            rot = _euler(c, (b, layer), m)
        c.k(b, f, rot=rot, i=i, layer=layer)
    c.ctrl("ctrl_light", f, (dx * k, dy * k, held), i)


# ================================================================ face
def gaze(c, f, x=None, y=None, pupil=None, wet=None, i="ease"):
    if x is not None or y is not None or wet is not None:
        c.ctrl("ctrl_gaze", f, (x, y, wet), i)
    if pupil is not None:
        c.k("ctrl_gaze", f, lscale=(pupil, None, None), i=i)


def lids(c, f, up=None, low=None, shape=None, tilt=None, side="both", i="ease"):
    """tilt + = worried (inner corners up), tilt - = cross."""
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
    """The mouth's shape, how open, how wide. Its worried mouth is a small round 'o', a little open: the jelly's
    wobbly line draws as a row of dots on a pot at desktop size."""
    if shape == WOBBLY:
        shape = O
        open_ = max(open_ or 0.0, 0.2)
        width = -0.45 if width is None else min(width, -0.35)
    c.ctrl("ctrl_mouth", f, (shape, open_, width), i)


def fx(c, f, blush=None, glow=None, wet=None, i="ease"):
    """blush (cheeks), glow (sunlit, basking), wet (watered)."""
    c.ctrl("ctrl_fx", f, (blush, glow, wet), i)


OPEN, HAPPY, CLOSED, DIZZY, WIDE, SPARKLE = range(6)
SMILE, O, WOBBLY, OPEN_SMILE, YAWN, CHEW, FLAT, POUT = range(8)


def sunny(c, f, i="ease", smile=0.5):
    """Its everyday face: open, curious eyes, a sweet small smile."""
    mouth(c, f, shape=SMILE, open_=0.0, width=smile, i=i)
    lids(c, f, up=0.08, low=0.0, shape=OPEN, tilt=0.0, i=i)


def worried(c, f, i="ease"):
    mouth(c, f, shape=WOBBLY, open_=0.15, width=-0.2, i=i)
    lids(c, f, up=0.15, low=0.1, shape=OPEN, tilt=10.0, i=i)
    gaze(c, f, pupil=0.85, i=i)


def joy(c, f, i="ease", open_=0.45):
    mouth(c, f, shape=OPEN_SMILE, open_=open_, width=0.6, i=i)
    lids(c, f, up=0.9, low=0.0, shape=HAPPY, tilt=0.0, i=i)


def bask_face(c, f, i="ease"):
    mouth(c, f, shape=SMILE, open_=0.0, width=0.75, i=i)
    lids(c, f, up=1.0, low=0.0, shape=CLOSED, tilt=0.0, i=i)


def rest_pose(c, f=0):
    for name, parent, head_, tail_, deform in S.BONES:
        if name == "root":
            c.k("root", f, loc=(0, 0, 0))
        elif not name.startswith("ctrl_"):
            c.k(name, f, loc=(0, 0, 0), rot=(0, 0, 0), scale=(1, 1, 1), lscale=(1, 1, 1))


def rest_face(c, f=0, i="ease", blush=0.12):
    if f == 0 and not c.loop:
        rest_pose(c, 0)
        c.k("crown", 0, rot=(0, 0, 0), layer="look")
        c.k("cog", 0, scale=(1, 1, 1), loc=(0, 0, 0), layer="sq")
        c.k("bud", 0, rot=(0, 0, 0), layer="bloom")
        lean_light(c, 0, 0.0, 0.0, held=0.0)
    sunny(c, f, i=i)
    gaze(c, f, 0.0, 0.0, pupil=1.0, wet=0.0, i=i)
    fx(c, f, blush=blush, glow=0.0, wet=0.0, i=i)
    c.ctrl("ctrl_bloom", f, (0.0, 0.0, 0.0), i)
    if f == 0 and not c.loop:
        hands(c, 0, "relaxed")
        c.ctrl("ctrl_light", 0, (0.0, 0.0, 0.0))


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
    """The eyes lead, the pot follows a little later."""
    gaze(c, f, x, y, i=i)
    if turn is not None or tilt is not None:
        head(c, f + lag, turn=turn, tilt=tilt, i=i, layer="look")


LEAF_LIFT_COMP = {}
for _nm in S.LEAF_NAMES:
    _la = LEAF_AXES[_nm][1]
    _k = max(range(3), key=lambda q: abs(_la[q]))
    LEAF_LIFT_COMP[_nm] = (_k, 1.0 if _la[_k] > 0 else -1.0)


def plant_follow(c, gain=1.0, leaf_gain=1.0):
    """The stem lags the pot: it bows as it rises and falls, swings after a lean or a tilt, each bone after the
    one before, the bud bobbing on its tip; each leaf flops after the pot (it droops as the pot rises, flaps up as
    it lands, sways after a tilt), its blade after its petiole."""
    up = [("root", "loc", 2, 260.0), ("cog", "loc", 2, 260.0)]
    c.drag("stem_01", "rot", 0, up + [("crown", "rot", 0, -0.6), ("cog", "rot", 0, -0.5)], 3.0, 0.30,
           0.5 * gain, clamp=(-30, 30))
    c.drag("stem_01", "rot", 1, [("crown", "rot", 1, 1.0), ("cog", "rot", 1, 0.8), ("cog", "loc", 0, 160.0)],
           3.0, 0.30, 0.5 * gain, clamp=(-30, 30))
    for k, b in enumerate(S.STEM_BONES[1:]):
        parent = S.STEM_BONES[k]
        for comp in (0, 1):
            c.drag(b, "rot", comp, [(parent, "rot", comp, 1.0)], 3.4 + 0.5 * k, 0.30, (0.45 + 0.1 * k) * gain)
    for comp in (0, 1):
        c.drag("bud", "rot", comp, [("stem_03", "rot", comp, 1.0), ("stem_02", "rot", comp, 0.6)], 3.0, 0.24,
               0.8 * gain, clamp=(-40, 40))
    if not leaf_gain:
        return
    for nm in S.LEAF_NAMES:
        comp, sg = LEAF_LIFT_COMP[nm]
        b1, b2 = "leaf_%s_01" % nm, "leaf_%s_02" % nm
        # up and down: a leaf droops as the pot rises and flaps up as it lands
        c.drag(b1, "rot", comp, [("root", "loc", 2, -sg * 420.0), ("cog", "loc", 2, -sg * 420.0)], 2.6, 0.26,
               0.75 * leaf_gain, clamp=(-40, 40))
        # side to side: after a tilt or a lean of the pot
        c.drag(b1, "rot", 1, [("crown", "rot", 1, 1.0), ("cog", "rot", 1, 0.9), ("cog", "loc", 0, 120.0)], 2.4,
               0.28, 0.55 * leaf_gain, clamp=(-30, 30))
        c.drag(b1, "rot", 0, [("crown", "rot", 0, 1.0), ("cog", "rot", 0, 0.8)], 2.4, 0.28, 0.4 * leaf_gain,
               clamp=(-25, 25))
        for q in (0, 1, 2):
            c.drag(b2, "rot", q, [(b1, "rot", q, 1.0)], 3.2, 0.30, 0.45 * leaf_gain, clamp=(-30, 30))


def limb_follow(c, gain=1.0):
    """The stubby arms lag the pot a little: they droop as it rises, lift as it lands, sway after a tilt."""
    up_l = [("root", "loc", 2, -260.0), ("cog", "loc", 2, -260.0)]
    up_r = [("root", "loc", 2, 260.0), ("cog", "loc", 2, 260.0)]
    c.drag("arm_L_01", "rot", 1, up_l, 3.8, 0.38, gain)
    c.drag("arm_R_01", "rot", 1, up_r, 3.8, 0.38, gain)
    c.drag("arm_L_01", "rot", 1, [("cog", "rot", 1, 1.0)], 3.6, 0.38, 0.5 * gain)
    c.drag("arm_R_01", "rot", 1, [("cog", "rot", 1, 1.0)], 3.6, 0.38, 0.5 * gain)
    c.drag("arm_L_02", "rot", 1, [("arm_L_01", "rot", 1, 1.0)], 4.6, 0.40, 0.3 * gain)
    c.drag("arm_R_02", "rot", 1, [("arm_R_01", "rot", 1, 1.0)], 4.6, 0.40, 0.3 * gain)


def follow(c, plant=1.0, leaves_=1.0, limbs=0.5):
    plant_follow(c, plant, leaves_)
    if limbs:
        limb_follow(c, limbs)


# ================================================================ key poses (shared by several clips)
def relaxed_arms(c, f, i="ease", swing=0.0, k=1.0):
    """The stubby arms hanging easy a little out from the pot, elbows soft."""
    for s, sw in (("L", swing), ("R", -swing)):
        arm(c, s, f, raise_=10.0 * k, fwd=2.0 * k + sw, elbow=16.0 * k, wrist=8.0 * k, i=i)
        fingers(c, s, f, "relaxed", i=i)


def tucked_arms(c, f, i="ease", side="both", swing=0.0):
    """The arms tucked in to the pot, elbows bent, the mittens on its belly's sides: hurrying, worried."""
    for s in (("L", "R") if side == "both" else (side,)):
        sg = 1.0 if s == "L" else -1.0
        arm(c, s, f, raise_=-4.0, fwd=10.0 + sg * swing, elbow=58.0, wrist=14.0, i=i)
        fingers(c, s, f, "fist", i=i, k=0.6)


RIM_GRIP = (0.170, -0.192, 0.516)     # the rim's front edge, a little round toward its side (left side)


def hands_on_rim(c, f, i="ease", side="both", grip=RIM_GRIP, lean=0.0):
    """The mittens hooked over the rim's front edge, the elbows out: it hugs its pot's rim."""
    for s in (("L", "R") if side == "both" else (side,)):
        arm_to(c, s, f, grip, root=shoulder_at(30.0, 0.40), pole=(1.0, 0.1, 0.2), hand=(-0.35, -0.25, 1.0),
               thumb=(-0.2, -1.0, -0.2), i=i, clamp=True, fingers_="grip")


def arms_up(c, f, i="ease", side="both", k=1.0, spread=1.0):
    """Both arms up: a cheer, a stretch; the elbows bent, the mittens up over its rim, never held out stiff."""
    for s in (("L", "R") if side == "both" else (side,)):
        arm(c, s, f, raise_=140.0 * k, fwd=16.0 * k, elbow=44.0 * k, wrist=-10.0 * k, i=i)
        fingers(c, s, f, "spread" if spread > 0.5 else "open", i=i)


def hand_to_face(c, side, f, x=0.12, z=0.27, out=0.03, i="ease", fingers_="relaxed", front_deg=50.0):
    """A mitten to its face (authored for the left side: x out from the middle): a cheek at x 0.15, its mouth at
    x 0.02 and z MOUTH_Z; the shoulder slides round the pot toward the front, so a stubby arm reaches."""
    arm_to(c, side, f, front(x, z, out), root=shoulder_at(front_deg, 0.30), pole=(0.9, 0.2, -0.4),
           hand=(-0.55, -0.35, 0.75), thumb=(0.0, -1.0, 0.1), i=i, clamp=True, fingers_=fingers_)


def hand_to_cheek(c, side, f, i="ease"):
    hand_to_face(c, side, f, x=0.15, z=0.28, i=i)


def hand_to_mouth(c, side, f, i="ease"):
    hand_to_face(c, side, f, x=0.03, z=S.MOUTH_Z, out=0.03, i=i, front_deg=62.0)


def clasp(c, f, i="ease", z=0.19, gap=0.0, fingers_="relaxed"):
    """Both mittens together in front of its belly, under its smile (clapping: `gap` apart)."""
    for side in ("L", "R"):
        arm_to(c, side, f, front(0.035 + gap, z, 0.035), root=shoulder_at(48.0, 0.27), pole=(0.9, 0.2, -0.4),
               hand=(-0.75, -0.30, 0.55), thumb=(0.0, -0.5, 1.0), i=i, clamp=True, fingers_=fingers_)


def wave_hand(c, side, f, i="ease", up=1.0):
    """A mitten raised up by its rim, palm out: a wave's pose."""
    arm_to(c, side, f, (0.34, -0.10, 0.47 + 0.03 * up), root=shoulder_at(5.0, 0.38), pole=(0.8, 0.3, -0.5),
           hand=(0.15, -0.25, 1.0), thumb=(-1.0, -0.2, 0.0), i=i, clamp=True, fingers_="spread")


def asleep_face(c, f, i="ease"):
    lids(c, f, up=1.0, low=0.0, shape=CLOSED, tilt=0.0, i=i)
    mouth(c, f, shape=O, open_=0.06, width=-0.3, i=i)
    gaze(c, f, 0.0, -0.2, pupil=1.0, wet=0.0, i=i)
    fx(c, f, blush=0.22, glow=0.0, wet=0.0, i=i)


def nod(c, f, amp=7.0, dur=8, layer="nod"):
    head(c, f, down=0.0, layer=layer)
    head(c, f + 3, down=amp, i="out", layer=layer)
    head(c, f + dur, down=0.0, layer=layer)


def leaf_flap(c, f, amp=1.0, layer="flap", leaves_=("L", "R")):
    """A happy flap of the leaves: up quick, a bounce, a settle."""
    k = min(1.0, (c.N - f) / 17.0)
    for nm in leaves_:
        leaf(c, nm, f, 0, 0, 0, layer=layer)
        leaf(c, nm, f + 3 * k, lift=28.0 * amp, roll=6.0 * amp, i="out", layer=layer)
        leaf(c, nm, f + 7 * k, lift=-8.0 * amp, layer=layer)
        leaf(c, nm, f + 12 * k, lift=4.0 * amp, layer=layer)
        leaf(c, nm, f + 17 * k, lift=0.0, layer=layer)


def leaf_shiver(c, f0, f1, amp=8.0, period=4, layer="shiver"):
    """The leaves shaken fast (a shake-off, a sneeze), fading out by f1."""
    for nm in S.LEAF_NAMES:
        comp, sg = LEAF_LIFT_COMP[nm]
        b = "leaf_%s_02" % nm
        c.k(b, f0, rot=(0, 0, 0), i="smooth", layer=layer)
        n = int((f1 - f0) / (period / 2.0))
        for k in range(1, n + 1):
            f = f0 + k * period / 2.0
            env = 1.0 - (f - f0) / float(f1 - f0)
            v = [0.0, 0.0, 0.0]
            v[comp] = sg * amp * env * (1 if k % 2 else -1)
            v[2] = amp * 0.6 * env * (1 if k % 2 else -1) * (1 if nm != "R" else -1)
            c.k(b, min(f, f1), rot=tuple(v), i="smooth", layer=layer)
        c.k(b, f1, rot=(0, 0, 0), i="smooth", layer=layer)


# ================================================================ registry
# the jelly's 45 clips (src/motion/meta.rs DEFAULTS): Sprig keeps their names, frames, loops and layers so the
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
# the slots the engine already fills with a kind's own clip where it has one (src/motion/director.rs, meta.rs):
# Sprig's clips under those names play there with no engine change, as long as the engine's table says
SLOT_FRAMES = {"fall_brace": 8, "watch_glance": 45, "wake_up": 84, "walk_start": 36, "jog": 20, "walk_stop": 36,
               "walk_turn": 30}
SLOT_LAYERS = {"fall_brace": "S", "watch_glance": "S B", "wake_up": "S B F", "walk_start": "L S F",
               "jog": "L S F B", "walk_stop": "L S F", "walk_turn": "S F"}
SLOT_EVENTS = {"wake_up": {"squeak": 52}}
# off the floor for part of the clip: feet may leave it, the body may go under it (the runtime places it)
AIRBORNE = {"roll_loop", "grabbed_kick", "grabbed_dangle", "fall_tumble", "cling_wall_loop", "wall_hop_down",
            "hang_top_loop", "hang_snap_drop", "hide_burrow", "hide_dive", "peek_side_loop", "peek_loop",
            "fall_brace", "hug_rim", "parachute_fall"}
# the feet glide or leave the floor on purpose
NO_SKATE = AIRBORNE | {"walk_waddle", "walk_start", "jog", "walk_stop", "walk_turn", "idle_hop", "land_bounce",
                       "plop_land", "chase_hoop_jump", "come_back_tada", "surprised_pop", "dance_loop", "idle_trip",
                       "play_marble", "idle_sneeze", "sleep_enter", "sleep_loop", "sleep_fold", "wake_up",
                       "idle_peek", "idle_balance", "idle_stretch", "dizzy", "eat_berry", "recolor_wash",
                       "suds_hiccup", "nudge_knock", "proud_bubble", "pet_loop", "idle_lookaround", "bloom",
                       "perk_up", "morning_stretch", "pollen_sneeze", "leaf_shake", "droop", "idle_hum",
                       "idle_wave", "lean_to_light", "bask_loop", "leaf_wave", "think_loop",
                       # its antics and its play with the pointer: steps, toes, hops
                       "breeze_sway", "sun_soak", "bloom_show", "leaf_high_five", "sun_hop", "watch_glance",
                       # its own play: hops after the puff, a stamp, the can tipped
                       "can_notice", "can_water", "can_drink", "can_shower", "can_done", "puff_notice", "puff_blow",
                       "puff_toss_catch", "puff_sneeze", "puff_done"}

# the events the jelly's engine knows keep their names; these are new (the runtime ignores what it does not know)
EVENTS = {
    "known": ["impact", "push_off", "land", "snap", "launch", "through_hoop", "film_formed", "branch",
              "berry_grab", "berry_toss", "berry_in_mouth", "swallow", "film_flash", "burp_bubble", "hiccup",
              "foam_drop", "bubble_grow", "proud_bubble_spawn", "drip", "knock", "film_pop", "jump", "beat",
              "wipe_start", "shake", "bat", "through_hole", "on_loop", "drop", "chase", "sneeze", "tada",
              "dust_puff", "sparkle", "tap", "snore", "squeak", "pat"],
    "new": {
        "bloom_pop": "the bud pops open (ctrl_bloom.x past 1 a moment): a little burst of petals' sparkle and pollen "
                     "at socket_bud",
        "pollen": "a puff of pollen (a sneeze, a shake of the flower): a little cloud of yellow motes at socket_bud",
        "crumbs": "a few crumbs of soil fly from the pot's top on a hard fall (never on a soft landing): "
                  "socket_soil",
        "drops": "droplets shaken off its leaves (after the watering can): at socket_leaf_L and socket_leaf_R",
        "pour": "water pours from the watering can over its leaves (a sound; the droplets fall onto it): socket_toy",
        "blow": "it blows on the dandelion puff (seeds drift off it): socket_toy",
        "stretch": "a creak of a morning stretch (a sound; none yet)",
    },
    "film_events": "the jelly's film_* events keep their frames so the engine's timing holds; Sprig has no film: "
                   "film_flash is a glint over its leaves, film_pop a pop, film_formed nothing",
}

ROLES = {}
import os as _os
PARTIAL = bool(_os.environ.get("SPRIG_PARTIAL"))


def build_all():
    import sprig_clips_antics as AT
    import sprig_clips_core as CO
    import sprig_clips_idle as ID
    import sprig_clips_own as OW
    import sprig_clips_play as PL
    import sprig_clips_toys as TY
    import sprig_clips_walk as WK
    fns = CO.CORE + AT.ANTICS + WK.WALK + TY.TOYS + OW.OWN + PL.PLAY + ID.IDLE
    only = [n for n in _os.environ.get("SPRIG_ONLY", "").split(",") if n]
    if only:
        fns = [fn for fn in fns if fn.__name__ in only]
    clips = [fn() for fn in fns]
    assert not KEY_ERRORS, "keys outside their clip:\n  " + "\n  ".join(KEY_ERRORS)
    names = [c.name for c in clips]
    assert len(set(names)) == len(names), "a clip name twice"
    shared = [c for c in clips if not c.own]
    if not PARTIAL and not only:
        missing = set(SHARED_FRAMES) - {c.name for c in shared}
        assert not missing, "the jelly's clips Sprig lacks: %s" % sorted(missing)
        missing = set(SLOT_FRAMES) - set(names)
        assert not missing, "the slots Sprig lacks: %s" % sorted(missing)
    print("\n".join(ARM_WARN))
    assert not ARM_WARN, "arms that cannot reach:\n  " + "\n  ".join(ARM_WARN)
    for c in clips:
        keep_hands_out(c)
        if c.name not in AIRBORNE:
            keep_on_floor(c)
        keep_leaves_out(c)      # last: the floor's lift of the cog swings the leaves' springs too
        TY.toy_pass(c)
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
                assert c.layers == SLOT_LAYERS[c.name], (c.name, c.layers)
                for ev, f in SLOT_EVENTS.get(c.name, {}).items():
                    assert c.events.setdefault(ev, f) == f, "%s: event %s moved from frame %d" % (c.name, ev, f)
        if c.hold_last:
            last = max(k[0] for lst in c.tracks.values() for k in lst)
            assert last <= c.N - 1, "%s: hold clip keys must stop at N-1" % c.name
        ROLES[c.name] = "sprig" if c.own else "shared"
    # the meta's order: the jelly's clips, the slots the engine already plays, then its play's clips (the first
    # names the engine does not know, so they take the slots of ClipId::OWN), then its other own clips
    shared = [c for c in clips if not c.own or c.name in SLOT_FRAMES]
    play = [c for c in clips if c.own and c.name not in SLOT_FRAMES and getattr(c, "toy", None) is not None
            or c.name in TOY_BEATS]
    rest = [c for c in clips if c not in shared and c not in play]
    return shared + play + rest


# its play's clips that hold no toy themselves (notices, a finish without one)
TOY_BEATS = {"puff_notice", "can_notice"}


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


# where the engine could play Sprig's own clips (a proposal for the motion engine: src/motion/director.rs)
DIRECTOR_SLOTS = {
    "walk_start": "a walk begun from a standstill (slower than 0.3 m/s): its first steps with a little hop, played "
                  "out; it lands in walk_waddle's frame 0 (already played where the asset has it)",
    "jog": "in a hurry (a chase, a long stroll the jelly would roll, faster than 0.62 m/s until under 0.52): its "
           "hurry waddle, gaits.jog (already played where the asset has it: Sprig never rolls)",
    "walk_stop": "a walk ending: from walk_waddle's frame 0, its feet together with a little hop, square to you "
                 "(already played where the asset has it)",
    "walk_turn": "a walk turning round: a quick shuffle round, square to you at the flip (already played)",
    "fall_brace": "Brace: falling, the last 0.2 s before the floor (already played where the asset has it)",
    "wake_up": "WakeUp: waking, from sleep_loop's pose, as made (already played where the asset has it)",
    "watch_glance": "the MeetingSoon reaction, on the overlay (already played where the asset has it)",
    "bask_loop": "BASK: the pointer resting still within 0.6 m over or beside it (the sun): eyes closed, leaves "
                 "spread toward it, a slow sway; while it lasts, a loop (a rest variant)",
    "lean_to_light": "the pointer coming to rest near it (or a sunny moment): it turns toward it, the leaves and "
                     "the bud leaning over; then bask_loop if it stays (the engine mirrors the facing for a light "
                     "on its other side; light_lean takes over after)",
    "bloom": "the Done reaction (in place of proud_bubble: a timer done, an agent done): the bud opens with a pop "
             "of petals and pollen, held proudly, closed again (150 frames)",
    "droop": "ignored for long, or late at night (the Sleepy reaction's quiet variant): it wilts, the leaves "
             "hanging; holds its last frame until something perks it up",
    "perk_up": "out of droop: the pointer near, a petting, a watering: it springs back up, the leaves bouncing",
    "morning_stretch": "an antic: Stretch's other act (75 frames); and once on waking in the morning",
    "pollen_sneeze": "an antic: Sneeze's other act (66 frames): its bud puffs a cloud of pollen",
    "leaf_shake": "an antic: Hop's other act (36 frames); and once a petting ends",
    "leaf_wave": "an antic: Wave's other act (60 frames), at the pointer: it waves a whole leaf",
    "hug_rim": "held: in place of grabbed_dangle (after the kick), it hugs its pot's rim, leaves folded in, worried",
    "parachute_fall": "falling longer than 0.4 s (a long drop, a throw down from high): its leaves up as a "
                      "parachute, swaying down (a loop, in place of fall_tumble's spin)",
    "plop_land": "a landing at 6 m/s or more: on its feet with a plop, a few crumbs of soil fly (crumbs)",
    "sleep_fold": "SleepTurn: asleep 40 s, then every 35 to 80 s (starts and ends in sleep_loop's pose): the "
                  "leaves fold tighter, a deep slow breath lifts them",
    # its idle scenes (sprig_clips_idle): one of them now and then among its fidgets, resting, every 20 to 60 s,
    # never the same twice in a row, played once from its rest and back to it
    "stem_twirl": "an idle scene among its fidgets (132 frames): a daydream, its stem twirled like a lock of hair, "
                  "caught by you and whistling innocently",
    "leaf_flop": "an idle scene among its fidgets (162 frames): a leaf that keeps flopping down, propped up, a flat "
                 "look at you and a shake that sets it right",
    "soil_check": "an idle scene among its fidgets (138 frames): a nub poked into its soil, dry, a hopeful look up at "
                  "you (water me?), facing you",
    "leaf_fan": "an idle scene among its fidgets (126 frames): warm, it fans its face and then its bud with a leaf",
    "bud_sniff": "an idle scene among its fidgets (126 frames): its bud bowed to its face and sniffed, a crack of "
                 "a bloom (pollen), a swoon and a giggle",
    "root_wiggle": "an idle scene among its fidgets (114 frames): its feet treaded in like roots, then a shiver up "
                   "to its bud (sparkle)",
    "leaf_polish": "an idle scene among its fidgets (120 frames): a leaf breathed on and polished until it gleams "
                   "(tap: a glint off its mitten)",
}
