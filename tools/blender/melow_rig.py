"""Melow's armature, sockets and computed weights.

The melon is soft: its lower half rides the cog, its upper half the crown, blended through its middle so a lean
or a tilt of the crown bends the one round mass (smoothly, a melon, not a neck). The eyes, brows and glasses
ride the crown; the stem's three bones share its curl smoothly, the leaf rides its own bone off the stem's
first; the arms bend at a soft elbow; each finger is its own bone.
"""

import numpy as np

import creature_rig as CR
import melow_geo as G
import melow_spec as S
from jelly_masks import smoothstep

DEFORM = [b[0] for b in S.BONES if b[4]]


def build_armature(col):
    return CR.build_armature(col, S, "melow_rig")


def build_sockets(col, rig):
    return CR.build_sockets(col, rig, S)


def _co(ob):
    return np.array([tuple(v.co) for v in ob.data.vertices])


def body_weights(ob):
    co = _co(ob)
    z = co[:, 2]
    head = smoothstep(0.330, 0.530, z)
    return {"cog": 1.0 - head, "crown": head}


def _polyline_weights(co, pts, bones, root_bone=None, root_len=0.0):
    """Each vertex's place along a chain (arc length) shared between the two nearest bones."""
    pts = [np.array(p) for p in pts]
    seg = np.array([np.linalg.norm(pts[i + 1] - pts[i]) for i in range(len(pts) - 1)])
    acc = np.concatenate([[0.0], np.cumsum(seg)])
    best = np.full(len(co), 1e9)
    s = np.zeros(len(co))
    for i in range(len(seg)):
        a, b = pts[i], pts[i + 1]
        ab = b - a
        t = np.clip(((co - a) @ ab) / (ab @ ab), 0.0, 1.0)
        q = a + t[:, None] * ab
        d = np.linalg.norm(co - q, axis=1)
        better = d < best
        best = np.where(better, d, best)
        s = np.where(better, acc[i] + t * seg[i], s)
    mids = 0.5 * (acc[:-1] + acc[1:])
    W = np.zeros((len(co), len(bones)))
    for k in range(len(bones)):
        width = seg[k] * 0.85
        W[:, k] = np.clip(1.0 - np.abs(s - mids[k]) / width, 0.0, None)
    W[s <= mids[0], 0] = 1.0
    W[s >= mids[-1], -1] = 1.0
    out = {b: W[:, k] for k, b in enumerate(bones)}
    if root_bone:
        # the root sunk in the melon follows it so it never pulls out
        out[root_bone] = (1.0 - smoothstep(0.0, root_len, s)) * 1.5 + (s < 0.0) * 1.0
    return out, s


def stem_weights(ob):
    co = _co(ob)
    pts = [S.STEM_PTS[k] for k in S.STEM_JOINTS]
    base = (pts[0][0], pts[0][1], pts[0][2] - 0.03)
    w, s = _polyline_weights(co, [base] + pts[1:], S.STEM_BONES, root_bone="crown", root_len=0.035)
    return w


def leaf_weights(ob):
    s = G.ANALYTIC["melow_leaf"]["info"][:, 0]
    petiole = 1.0 - smoothstep(0.0, 0.10, s)
    return {"leaf": 1.0 - 0.6 * petiole, "stem_01": 0.6 * petiole}


def arm_weights(ob):
    co = _co(ob)
    out = {}
    for side, sx in (("L", 1.0), ("R", -1.0)):
        root = np.array((sx * S.ARM_ROOT[0], S.ARM_ROOT[1], S.ARM_ROOT[2]))
        t = (co - root) @ np.array(S.arm_dir(sx))
        m = (co[:, 0] * sx > 0).astype(float)
        fore = smoothstep(S.UPPER - 0.022, S.UPPER + 0.022, t)
        out["arm_%s_01" % side] = (1 - fore) * m
        out["arm_%s_02" % side] = fore * m
    return out


def hand_weights(ob):
    info = G.ANALYTIC["melow_hands"]["info"]
    out = {}
    for side, sx in (("L", 1.0), ("R", -1.0)):
        m = info[:, 0] == sx
        out["hand_" + side] = (m & (info[:, 1] == 0)).astype(float)
        for k, name in enumerate(S.FINGER_NAMES):
            out["%s_%s" % (name, side)] = (m & (info[:, 1] == k + 1)).astype(float)
    return out


def leg_weights(ob):
    co = _co(ob)
    x, z = co[:, 0], co[:, 2]
    up = smoothstep(S.ANKLE[2] - 0.004, S.ANKLE[2] + 0.030, z)
    L = (x > 0).astype(float)
    return {"leg_L": up * L, "foot_L": (1 - up) * L, "leg_R": up * (1 - L), "foot_R": (1 - up) * (1 - L)}


def skin(parts, rig):
    report = {}
    n = {k: len(v.data.vertices) for k, v in parts.items()}
    brows = _co(parts["melow_brows"])
    plan = {
        "melow_body": body_weights(parts["melow_body"]),
        "melow_eye_L": {"eye_L": np.ones(n["melow_eye_L"])},
        "melow_eye_R": {"eye_R": np.ones(n["melow_eye_R"])},
        "melow_brows": {"brow_L": (brows[:, 0] > 0).astype(float), "brow_R": (brows[:, 0] < 0).astype(float)},
        "melow_stem": stem_weights(parts["melow_stem"]),
        "melow_leaf": leaf_weights(parts["melow_leaf"]),
        "melow_glasses_frame": {"glasses": np.ones(n["melow_glasses_frame"])},
        "melow_glasses_lens": {"glasses": np.ones(n["melow_glasses_lens"])},
        "melow_arms": arm_weights(parts["melow_arms"]),
        "melow_hands": hand_weights(parts["melow_hands"]),
        "melow_legs": leg_weights(parts["melow_legs"]),
        "melow_juice": {"juice": np.ones(n["melow_juice"])},
    }
    for name, weights in plan.items():
        ob = parts[name]
        CR.assign(ob, weights, DEFORM)
        CR.attach(ob, rig)
        report[name] = CR.verify_weights(ob)
    return report


def set_ctrl(rig, bone, gx, gy, gz, frame=None):
    return CR.set_ctrl(rig, S, bone, gx, gy, gz, frame)
