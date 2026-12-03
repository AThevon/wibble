"""Sprig's armature, sockets and computed weights.

The pot is clay: its lower half rides the cog, its upper half (the rim, the soil and all that grows out of it)
the crown, blended through its belly so a lean or a tilt of the crown bends the pot a little, as a soft clay pot
(never a neck). The eyes and the soil ride the crown; the stem's three bones share its length smoothly and the bud
rides the last; each leaf rides its petiole's bone and its blade's; each petal its own bone off the bud; the arms
bend at a soft elbow; each nub of a mitten is its own bone.
"""

import math

import numpy as np

import creature_rig as CR
import sprig_geo as G
import sprig_spec as S
from jelly_masks import smoothstep

DEFORM = [b[0] for b in S.BONES if b[4]]


def build_armature(col):
    """The shared armature, then each petal's roll turned so its local Z points out from the bud's axis: its
    local X is then its hinge, and opening it is a turn about its local X (bloom in sprig_clips, the meta's
    bloom)."""
    import bpy
    from mathutils import Vector
    rig = CR.build_armature(col, S, "sprig_rig")
    with CR._ctx(rig):
        bpy.ops.object.mode_set(mode="EDIT")
        for k in range(S.PETALS):
            a = S.petal_azimuth(k)
            rig.data.edit_bones["petal_%d" % (k + 1)].align_roll(Vector((math.cos(a), math.sin(a), 0.0)))
        bpy.ops.object.mode_set(mode="OBJECT")
    for k in range(S.PETALS):
        b = rig.data.bones["petal_%d" % (k + 1)]
        x = b.matrix_local.to_3x3().col[0]
        assert x.dot(Vector(S.petal_axis(k))) > 0.95, "petal_%d's hinge" % (k + 1)
    return rig


def build_sockets(col, rig):
    return CR.build_sockets(col, rig, S)


def _co(ob):
    return np.array([tuple(v.co) for v in ob.data.vertices])


def body_weights(ob):
    co = _co(ob)
    z = co[:, 2]
    head = smoothstep(0.215, 0.395, z)
    return {"cog": 1.0 - head, "crown": head}


def _polyline_weights(co, pts, bones):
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
    return {b: W[:, k] for k, b in enumerate(bones)}, s


def stem_weights(ob):
    co = _co(ob)
    info = G.ANALYTIC["sprig_stem"]["info"]
    part = info[:, 0]
    pts = [S.STEM_PTS[k] for k in S.STEM_JOINTS]
    base = (pts[0][0], pts[0][1], pts[0][2] - 0.03)
    chain = [base] + pts[1:] + [S.bud_point(0.012)]
    w, s = _polyline_weights(co, chain, S.STEM_BONES + ["bud"])
    out = {b: np.where(part == 0, w[b], 0.0) for b in S.STEM_BONES + ["bud"]}
    # the root sunk in the soil rides the crown, so it never pulls out
    root = (1.0 - smoothstep(0.0, 0.03, s)) * 1.5
    out["crown"] = np.where(part == 0, root, 0.0)
    for k, nm in enumerate(S.LEAF_NAMES):
        m = part == k + 1
        along = info[:, 1]
        out["leaf_%s_01" % nm] = np.where(m, 1.0 - 0.5 * smoothstep(0.7, 1.0, along), 0.0)
        out["leaf_%s_02" % nm] = np.where(m, 0.5 * smoothstep(0.7, 1.0, along), 0.0)
        out["crown"] = out["crown"] + np.where(m, 1.0 - smoothstep(0.0, 0.25, along), 0.0)
    return out


def leaf_weights(ob):
    info = G.ANALYTIC["sprig_leaves"]["info"]
    li, s = info[:, 0], info[:, 1]
    out = {}
    for k, nm in enumerate(S.LEAF_NAMES):
        m = (li == k).astype(float)
        stalk = 1.0 - smoothstep(0.0, 0.12, s)
        out["leaf_%s_01" % nm] = m * 0.7 * stalk
        out["leaf_%s_02" % nm] = m * (1.0 - 0.7 * stalk)
    return out


def petal_weights(ob):
    info = G.ANALYTIC["sprig_petals"]["info"]
    return {"petal_%d" % (k + 1): (info[:, 0] == k).astype(float) for k in range(S.PETALS)}


def arm_weights(ob):
    co = _co(ob)
    out = {}
    for side, sx in (("L", 1.0), ("R", -1.0)):
        root = np.array((sx * S.ARM_ROOT[0], S.ARM_ROOT[1], S.ARM_ROOT[2]))
        t = (co - root) @ np.array(S.arm_dir(sx))
        m = (co[:, 0] * sx > 0).astype(float)
        fore = smoothstep(S.UPPER - 0.020, S.UPPER + 0.020, t)
        out["arm_%s_01" % side] = (1 - fore) * m
        out["arm_%s_02" % side] = fore * m
    return out


def hand_weights(ob):
    info = G.ANALYTIC["sprig_hands"]["info"]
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
    up = smoothstep(S.ANKLE[2] - 0.004, S.ANKLE[2] + 0.028, z)
    L = (x > 0).astype(float)
    return {"leg_L": up * L, "foot_L": (1 - up) * L, "leg_R": up * (1 - L), "foot_R": (1 - up) * (1 - L)}


def skin(parts, rig):
    report = {}
    n = {k: len(v.data.vertices) for k, v in parts.items()}
    plan = {
        "sprig_body": body_weights(parts["sprig_body"]),
        "sprig_soil": {"crown": np.ones(n["sprig_soil"])},
        "sprig_eye_L": {"eye_L": np.ones(n["sprig_eye_L"])},
        "sprig_eye_R": {"eye_R": np.ones(n["sprig_eye_R"])},
        "sprig_stem": stem_weights(parts["sprig_stem"]),
        "sprig_leaves": leaf_weights(parts["sprig_leaves"]),
        "sprig_bud": {"bud": np.ones(n["sprig_bud"])},
        "sprig_petals": petal_weights(parts["sprig_petals"]),
        "sprig_arms": arm_weights(parts["sprig_arms"]),
        "sprig_hands": hand_weights(parts["sprig_hands"]),
        "sprig_legs": leg_weights(parts["sprig_legs"]),
    }
    for name, weights in plan.items():
        ob = parts[name]
        CR.assign(ob, weights, DEFORM)
        CR.attach(ob, rig)
        report[name] = CR.verify_weights(ob)
    return report


def set_ctrl(rig, bone, gx, gy, gz, frame=None):
    return CR.set_ctrl(rig, S, bone, gx, gy, gz, frame)
