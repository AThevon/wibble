"""Tiggy's armature, sockets and computed weights.

The head-body mass is soft: its lower half rides the cog, its upper half the crown (the head over the neck),
blended through the neck so a head tilt bends the one rounded mass; the cheek ruffs ride their own bones a
little; the ears, eyes, nose and whiskers ride the head; the tail's five bones share its tube smoothly.
"""

import numpy as np

import creature_rig as CR
import tiggy_geo as G
import tiggy_spec as S
from jelly_masks import smoothstep

DEFORM = [b[0] for b in S.BONES if b[4]]


def build_armature(col):
    return CR.build_armature(col, S, "tiggy_rig")


def build_sockets(col, rig):
    return CR.build_sockets(col, rig, S)


def _co(ob):
    return np.array([tuple(v.co) for v in ob.data.vertices])


def body_weights(ob):
    co = _co(ob)
    x, y, z = co[:, 0], co[:, 1], co[:, 2]
    # the face and muzzle ride the head a little lower down than the back of the neck
    zz = z + 0.45 * np.clip(-(y + 0.14), 0.0, 0.14)
    head = smoothstep(0.375, 0.495, zz)
    out = {"cog": 1.0 - head, "crown": head.copy()}
    for side, sx in (("L", 1.0), ("R", -1.0)):
        c = np.array((sx * S.RUFF[0][0], S.RUFF[0][1], S.RUFF[0][2]))
        dist = np.linalg.norm(co - c, axis=1)
        k = 0.55 * (1.0 - smoothstep(0.04, 0.12, dist)) * (sx * x > 0.16)
        out["cheek_" + side] = head * k
        out["crown"] = out["crown"] - head * k
    return out


def arm_weights(ob):
    co = _co(ob)
    out = {}
    for side, sx in (("L", 1.0), ("R", -1.0)):
        root = np.array((sx * S.ARM_ROOT[0], S.ARM_ROOT[1], S.ARM_ROOT[2]))
        t = (co - root) @ np.array(S.arm_dir(sx))
        m = (co[:, 0] * sx > 0).astype(float)
        hand = smoothstep(S.ARM_LEN - 0.012, S.ARM_LEN + 0.014, t)
        out["arm_%s_01" % side] = (1 - hand) * m
        out["hand_" + side] = hand * m
    return out


def leg_weights(ob):
    co = _co(ob)
    x, z = co[:, 0], co[:, 2]
    up = smoothstep(S.ANKLE[2] - 0.004, S.ANKLE[2] + 0.030, z)
    L = (x > 0).astype(float)
    return {"leg_L": up * L, "foot_L": (1 - up) * L, "leg_R": up * (1 - L), "foot_R": (1 - up) * (1 - L)}


def tail_weights(ob):
    """Each vertex's place along the tail (arc length) shared between the two nearest bones."""
    pts = [np.array(p) for p in S.TAIL_PTS]
    seg = np.array([np.linalg.norm(pts[i + 1] - pts[i]) for i in range(len(pts) - 1)])
    acc = np.concatenate([[0.0], np.cumsum(seg)])
    co = _co(ob)
    # the nearest point on the bone polyline, as arc length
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
    out = {}
    W = np.zeros((len(co), len(S.TAIL_BONES)))
    for k in range(len(S.TAIL_BONES)):
        width = seg[k] * 0.85
        W[:, k] = np.clip(1.0 - np.abs(s - mids[k]) / width, 0.0, None)
    W[s <= mids[0], 0] = 1.0
    W[s >= mids[-1], -1] = 1.0
    for k, b in enumerate(S.TAIL_BONES):
        out[b] = W[:, k]
    # the root sunk in the body follows the cog a little so it never pulls out
    root = 1.0 - smoothstep(0.0, 0.07, s)
    out["cog"] = root * 1.5
    return out


def skin(parts, rig):
    report = {}
    n = {k: len(v.data.vertices) for k, v in parts.items()}
    whisk = _co(parts["tiggy_whiskers"])
    ears = G.ANALYTIC["tiggy_ears"]["info"][:, 0]
    plan = {
        "tiggy_body": body_weights(parts["tiggy_body"]),
        "tiggy_eye_L": {"eye_L": np.ones(n["tiggy_eye_L"])},
        "tiggy_eye_R": {"eye_R": np.ones(n["tiggy_eye_R"])},
        "tiggy_nose": {"crown": np.ones(n["tiggy_nose"])},
        "tiggy_whiskers": {"whisker_L": (whisk[:, 0] > 0).astype(float), "whisker_R": (whisk[:, 0] < 0).astype(float)},
        "tiggy_ears": {"ear_L": (ears > 0).astype(float), "ear_R": (ears < 0).astype(float)},
        "tiggy_arms": arm_weights(parts["tiggy_arms"]),
        "tiggy_legs": leg_weights(parts["tiggy_legs"]),
        "tiggy_tail": tail_weights(parts["tiggy_tail"]),
        "tiggy_pebble": {"pebble": np.ones(n["tiggy_pebble"])},
    }
    for name, weights in plan.items():
        ob = parts[name]
        CR.assign(ob, weights, DEFORM)
        CR.attach(ob, rig)
        report[name] = CR.verify_weights(ob)
    return report


def set_ctrl(rig, bone, gx, gy, gz, frame=None):
    return CR.set_ctrl(rig, S, bone, gx, gy, gz, frame)
