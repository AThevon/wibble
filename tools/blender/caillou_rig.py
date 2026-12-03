"""Caillou's armature, sockets and computed weights. The shell is one rigid piece on the cog."""

import numpy as np

import caillou_spec as S
import creature_rig as CR
from jelly_masks import smoothstep

DEFORM = [b[0] for b in S.BONES if b[4]]


def build_armature(col):
    return CR.build_armature(col, S, "caillou_rig")


def build_sockets(col, rig):
    return CR.build_sockets(col, rig, S)


def _co(ob):
    return np.array([tuple(v.co) for v in ob.data.vertices])


def arm_weights(ob):
    co = _co(ob)
    out = {}
    for side, sx in (("L", 1.0), ("R", -1.0)):
        root = np.array((sx * S.ARM_ROOT[0], S.ARM_ROOT[1], S.ARM_ROOT[2]))
        t = (co - root) @ np.array(S.arm_dir(sx))
        m = (co[:, 0] * sx > 0).astype(float)
        hand = smoothstep(S.ARM_LEN - 0.010, S.ARM_LEN + 0.012, t)
        out["arm_%s_01" % side] = (1 - hand) * m
        out["hand_" + side] = hand * m
    return out


def leg_weights(ob):
    co = _co(ob)
    x, z = co[:, 0], co[:, 2]
    up = smoothstep(0.052, 0.085, z)
    L = (x > 0).astype(float)
    return {"leg_L": up * L, "foot_L": (1 - up) * L, "leg_R": up * (1 - L), "foot_R": (1 - up) * (1 - L)}


def crystal_weights(ob):
    import caillou_geo as G
    ids = G.ANALYTIC["caillou_crystals"]["info"][:, 0].astype(int)
    bones = np.array([S.CRYSTAL_GEOM[i][0] for i in ids])
    return {b: (bones == b).astype(float) for b in S.CRYSTAL_BONES}


def skin(parts, rig):
    report = {}
    n = {k: len(v.data.vertices) for k, v in parts.items()}
    plan = {
        "caillou_body": {"cog": np.ones(n["caillou_body"])},
        "caillou_crystals": crystal_weights(parts["caillou_crystals"]),
        "caillou_eye_L": {"eye_L": np.ones(n["caillou_eye_L"])},
        "caillou_eye_R": {"eye_R": np.ones(n["caillou_eye_R"])},
        "caillou_arms": arm_weights(parts["caillou_arms"]),
        "caillou_legs": leg_weights(parts["caillou_legs"]),
        "caillou_pebble": {"pebble": np.ones(n["caillou_pebble"])},
    }
    for name, weights in plan.items():
        ob = parts[name]
        CR.assign(ob, weights, DEFORM)
        CR.attach(ob, rig)
        report[name] = CR.verify_weights(ob)
    return report


def set_ctrl(rig, bone, gx, gy, gz, frame=None):
    return CR.set_ctrl(rig, S, bone, gx, gy, gz, frame)
