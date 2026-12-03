"""Jelly armature, sockets, computed skin weights and the data-bone helper (docs/creature.md)."""

import math

import bpy
import numpy as np
from mathutils import Matrix, Vector

import jelly_masks as MK
import jelly_spec as S
from creature_anim import ctrl_delta_to_loc

smoothstep = MK.smoothstep


def _ctx(ob):
    return bpy.context.temp_override(active_object=ob, object=ob, selected_objects=[ob],
                                     selected_editable_objects=[ob])


def build_armature(col):
    arm = bpy.data.armatures.new("jelly_rig")
    rig = bpy.data.objects.new("jelly_rig", arm)
    col.objects.link(rig)
    vl = bpy.context.view_layer
    vl.objects.active = rig
    rig.select_set(True)
    with _ctx(rig):
        bpy.ops.object.mode_set(mode="EDIT")
        ebs = {}
        for name, parent, head, tail, deform in S.BONES:
            eb = arm.edit_bones.new(name)
            eb.head = head
            eb.tail = tail
            eb.roll = 0.0
            eb.use_deform = deform
            ebs[name] = eb
        for name, parent, head, tail, deform in S.BONES:
            if parent:
                ebs[name].parent = ebs[parent]
                ebs[name].use_connect = name in S.CONNECTED
        bpy.ops.object.mode_set(mode="OBJECT")
    for pb in rig.pose.bones:
        pb.rotation_mode = "XYZ"
    # sanity: heads and tails survived edit mode exactly
    for name, parent, head, tail, deform in S.BONES:
        b = arm.bones[name]
        assert (b.head_local - Vector(head)).length < 1e-6, name
        assert (b.tail_local - Vector(tail)).length < 1e-6, name
        assert b.use_deform == deform, name
    return rig


def build_sockets(col, rig):
    socks = {}
    for name, bone, pos, normal in S.SOCKETS:
        em = bpy.data.objects.new(name, None)
        em.empty_display_type = "PLAIN_AXES"
        em.empty_display_size = 0.03
        col.objects.link(em)
        em.parent = rig
        em.parent_type = "BONE"
        em.parent_bone = bone
        socks[name] = (em, pos, normal)
    bpy.context.view_layer.update()
    for name, (em, pos, normal) in socks.items():
        rot = Matrix.Identity(3)
        if normal is not None:
            # glTF +Y is Blender +Z after the Y-up conversion: aim Blender +Z along the contact
            # normal so the exported socket's +Y points along it (the runtime reads glTF)
            rot = Vector((0, 0, 1)).rotation_difference(Vector(normal)).to_matrix()
        em.matrix_world = Matrix.Translation(pos) @ rot.to_4x4()
    bpy.context.view_layer.update()
    for name, (em, pos, normal) in socks.items():
        assert (em.matrix_world.translation - Vector(pos)).length < 1e-6, name
    return {k: v[0] for k, v in socks.items()}


# ---------------------------------------------------------------- weights
DEFORM = [b[0] for b in S.BONES if b[4]]


def _assign(ob, weights):
    """weights: dict bone -> np.array per vertex. Normalize, top 4, renormalize, write."""
    names = list(weights.keys())
    W = np.stack([weights[n] for n in names], axis=1).astype(float)
    W = np.clip(W, 0.0, None)
    tot = W.sum(axis=1, keepdims=True)
    assert np.all(tot > 1e-9), ob.name + ": vertex without weight"
    W /= tot
    if W.shape[1] > 4:
        idx = np.argsort(-W, axis=1)[:, 4:]
        np.put_along_axis(W, idx, 0.0, axis=1)
        W /= W.sum(axis=1, keepdims=True)
    W[W < 1e-5] = 0.0
    W /= W.sum(axis=1, keepdims=True)
    for vg in list(ob.vertex_groups):
        ob.vertex_groups.remove(vg)
    for n in DEFORM:
        ob.vertex_groups.new(name=n)
    for j, n in enumerate(names):
        vg = ob.vertex_groups[n]
        col = W[:, j]
        nz = np.nonzero(col)[0]
        # group by identical weight would be faster; per vertex add is fine at this size
        for vi in nz:
            vg.add([int(vi)], float(col[vi]), "REPLACE")
    return W, names


def body_weights(body, bvh_ray):
    co = np.array([tuple(v.co) for v in body.data.vertices])
    x, y, z = co[:, 0], co[:, 1], co[:, 2]
    import jelly_geo as G
    s = G.ANALYTIC["jelly_body"]["s"]
    w = {}
    # docs/creature.md; the hard |x| and z windows get a 0.02 m soft edge so they do not crease
    w["belly_bar"] = smoothstep(0.22, 0.14, z) * smoothstep(0.22, 0.18, np.abs(x))
    zwin = smoothstep(0.10, 0.14, z) * smoothstep(0.48, 0.44, z)
    w["pillar_L"] = smoothstep(0.10, 0.20, x) * zwin
    w["pillar_R"] = smoothstep(0.10, 0.20, -x) * zwin
    # docs/creature.md: smoothstep(0.42, 0.50); widened to 0.38..0.56 because the narrow band creased
    # visibly whenever the crown squashed or twisted against the cog (sad_droop, crouches)
    w["crown"] = smoothstep(0.38, 0.56, z)
    w["hole"] = smoothstep(0.17, 0.13, s)
    for side, sx in (("L", 1.0), ("R", -1.0)):
        hit, _, _, _ = bvh_ray.ray_cast(Vector((sx * S.CHEEK_X, -1.0, S.CHEEK_Z)), Vector((0, 1, 0)))
        c = np.array(tuple(hit))
        d2 = ((co - c) ** 2).sum(axis=1)
        w["cheek_" + side] = 0.6 * np.exp(-d2 / (2 * 0.035 ** 2))
    root = np.array(S.STEM_PTS[0])
    dr = np.sqrt(((co - root) ** 2).sum(axis=1))
    w["antenna_01"] = 0.3 * smoothstep(0.03, 0.02, dr)
    others = sum(w.values())
    w["cog"] = np.clip(1.0 - others, 0.0, None)
    return w


def feet_weights(ob):
    co = np.array([tuple(v.co) for v in ob.data.vertices])
    x, z = co[:, 0], co[:, 2]
    t = (z - S.FOOT_SOLE_Z) / (S.FOOT_C[2] + S.FOOT_TOP - S.FOOT_SOLE_Z)
    up = smoothstep(0.35, 0.65, t)
    L = (x > 0).astype(float)
    return {"leg_L": up * L, "foot_L": (1 - up) * L, "leg_R": up * (1 - L), "foot_R": (1 - up) * (1 - L)}


def nub_weights(ob):
    import jelly_geo as G
    co = np.array([tuple(v.co) for v in ob.data.vertices])
    out = {"arm_L_01": np.zeros(len(co)), "hand_L": np.zeros(len(co)),
           "arm_R_01": np.zeros(len(co)), "hand_R": np.zeros(len(co))}
    for side, sx in (("L", 1.0), ("R", -1.0)):
        root, d = G.nub_frame(sx)
        t = ((co - np.array(root)) @ np.array(d)) / (2 * S.NUB_HALF_LEN)
        m = (co[:, 0] * sx > 0).astype(float)
        tip = smoothstep(0.35, 0.65, t)
        out["arm_%s_01" % side] = (1 - tip) * m
        out["hand_" + side] = tip * m
    return out


def stem_weights(ob):
    co = np.array([tuple(v.co) for v in ob.data.vertices])
    z = co[:, 2]
    chain = ["antenna_01", "antenna_02", "antenna_03", "antenna_04"]
    heads = [0.745, 0.790, 0.830, 0.865, 0.896]
    mids = [(heads[i] + heads[i + 1]) / 2 for i in range(4)]
    out = {n: np.zeros(len(co)) for n in chain + ["antenna_loop"]}
    for vi, zz in enumerate(z):
        if zz > heads[-1] + 0.002:
            out["antenna_loop"][vi] = 1.0
        elif zz <= mids[0]:
            out[chain[0]][vi] = 1.0
        elif zz >= mids[-1]:
            out[chain[-1]][vi] = 1.0
        else:
            for i in range(3):
                if mids[i] <= zz <= mids[i + 1]:
                    t = (zz - mids[i]) / (mids[i + 1] - mids[i])
                    out[chain[i]][vi] = 1 - t
                    out[chain[i + 1]][vi] = t
                    break
    return out


def film_weights(ob):
    co = np.array([tuple(v.co) for v in ob.data.vertices])
    r = np.hypot(co[:, 0] - S.C[0], co[:, 2] - S.C[2])
    fc = (1.0 - np.clip(r / S.FILM_R, 0, 1)) ** 2
    return {"film_center": fc, "hole": 1.0 - fc}


def skin(parts, rig):
    import jelly_geo as G
    bvh = G.body_bvh(parts["jelly_body"])
    report = {}
    plan = {
        "jelly_body": body_weights(parts["jelly_body"], bvh),
        "jelly_eye_L": {"eye_L": np.ones(len(parts["jelly_eye_L"].data.vertices))},
        "jelly_eye_R": {"eye_R": np.ones(len(parts["jelly_eye_R"].data.vertices))},
        "jelly_feet": feet_weights(parts["jelly_feet"]),
        "jelly_nubs": nub_weights(parts["jelly_nubs"]),
        "jelly_antenna_stem": stem_weights(parts["jelly_antenna_stem"]),
        "jelly_antenna_loop": {"antenna_loop": np.ones(len(parts["jelly_antenna_loop"].data.vertices))},
        "jelly_film": film_weights(parts["jelly_film"]),
    }
    for name, weights in plan.items():
        ob = parts[name]
        W, names = _assign(ob, weights)
        ob.parent = rig
        ob.parent_type = "OBJECT"
        ob.matrix_parent_inverse = Matrix.Identity(4)
        mod = ob.modifiers.new("Armature", "ARMATURE")
        mod.object = rig
        mod.use_vertex_groups = True
        report[name] = verify_weights(ob)
    return report


def verify_weights(ob):
    worst, max_inf = 0.0, 0
    for v in ob.data.vertices:
        gs = [g.weight for g in v.groups if g.weight > 0.0]
        max_inf = max(max_inf, len(gs))
        worst = max(worst, abs(sum(gs) - 1.0))
    assert worst <= 1e-4, "%s: weights do not sum to 1 (%g)" % (ob.name, worst)
    assert max_inf <= 4, "%s: %d influences" % (ob.name, max_inf)
    return {"max_sum_error": worst, "max_influences": max_inf}


# ---------------------------------------------------------------- data bones
def rest_rel(rig, bone):
    b = rig.data.bones[bone]
    if b.parent is None:
        return b.matrix_local.copy()
    return b.parent.matrix_local.inverted() @ b.matrix_local


def ctrl_to_pose_loc(rig, bone, g):
    return ctrl_delta_to_loc(rest_rel(rig, bone), g)


def set_ctrl(rig, bone, gx, gy, gz, frame=None):
    assert bone in S.CTRL_BONES, bone
    loc = ctrl_to_pose_loc(rig, bone, (gx, gy, gz))
    pb = rig.pose.bones[bone]
    pb.location = loc
    if frame is not None:
        pb.keyframe_insert("location", frame=frame, group=bone)
    return loc
