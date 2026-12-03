"""Armature, sockets, skin weights and the data-bone helper, for any wibble described by a spec module
(BONES, CONNECTED, SOCKETS, CTRL_BONES)."""

import bpy
import numpy as np
from mathutils import Matrix, Vector

from creature_anim import ctrl_delta_to_loc


def _ctx(ob):
    return bpy.context.temp_override(active_object=ob, object=ob, selected_objects=[ob],
                                     selected_editable_objects=[ob])


def build_armature(col, spec, name):
    arm = bpy.data.armatures.new(name)
    rig = bpy.data.objects.new(name, arm)
    col.objects.link(rig)
    vl = bpy.context.view_layer
    vl.objects.active = rig
    rig.select_set(True)
    with _ctx(rig):
        bpy.ops.object.mode_set(mode="EDIT")
        ebs = {}
        for bname, parent, head, tail, deform in spec.BONES:
            eb = arm.edit_bones.new(bname)
            eb.head = head
            eb.tail = tail
            eb.roll = 0.0
            eb.use_deform = deform
            ebs[bname] = eb
        for bname, parent, head, tail, deform in spec.BONES:
            if parent:
                ebs[bname].parent = ebs[parent]
                ebs[bname].use_connect = bname in spec.CONNECTED
        bpy.ops.object.mode_set(mode="OBJECT")
    for pb in rig.pose.bones:
        pb.rotation_mode = "XYZ"
    for bname, parent, head, tail, deform in spec.BONES:
        b = arm.bones[bname]
        assert (b.head_local - Vector(head)).length < 1e-6, bname
        assert (b.tail_local - Vector(tail)).length < 1e-6, bname
        assert b.use_deform == deform, bname
    return rig


def build_sockets(col, rig, spec):
    socks = {}
    for sname, bone, pos, normal in spec.SOCKETS:
        em = bpy.data.objects.new(sname, None)
        em.empty_display_type = "PLAIN_AXES"
        em.empty_display_size = 0.03
        col.objects.link(em)
        em.parent = rig
        em.parent_type = "BONE"
        em.parent_bone = bone
        socks[sname] = (em, pos, normal)
    bpy.context.view_layer.update()
    for sname, (em, pos, normal) in socks.items():
        rot = Matrix.Identity(3)
        if normal is not None:
            # glTF +Y is Blender +Z after the Y-up conversion
            rot = Vector((0, 0, 1)).rotation_difference(Vector(normal)).to_matrix()
        em.matrix_world = Matrix.Translation(pos) @ rot.to_4x4()
    bpy.context.view_layer.update()
    for sname, (em, pos, normal) in socks.items():
        assert (em.matrix_world.translation - Vector(pos)).length < 1e-6, sname
    return {k: v[0] for k, v in socks.items()}


def assign(ob, weights, deform):
    """weights: bone -> per-vertex array. Normalize, keep the top 4, renormalize, write."""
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
    for n in deform:
        ob.vertex_groups.new(name=n)
    for j, n in enumerate(names):
        vg = ob.vertex_groups[n]
        col = W[:, j]
        for weight in np.unique(col[col > 0]):
            vg.add([int(i) for i in np.nonzero(col == weight)[0]], float(weight), "REPLACE")
    return W, names


def attach(ob, rig):
    ob.parent = rig
    ob.parent_type = "OBJECT"
    ob.matrix_parent_inverse = Matrix.Identity(4)
    mod = ob.modifiers.new("Armature", "ARMATURE")
    mod.object = rig
    mod.use_vertex_groups = True


def verify_weights(ob):
    worst, max_inf = 0.0, 0
    for v in ob.data.vertices:
        gs = [g.weight for g in v.groups if g.weight > 0.0]
        max_inf = max(max_inf, len(gs))
        worst = max(worst, abs(sum(gs) - 1.0))
    assert worst <= 1e-4, "%s: weights do not sum to 1 (%g)" % (ob.name, worst)
    assert max_inf <= 4, "%s: %d influences" % (ob.name, max_inf)
    return {"max_sum_error": worst, "max_influences": max_inf}


def rest_rel(rig, bone):
    b = rig.data.bones[bone]
    if b.parent is None:
        return b.matrix_local.copy()
    return b.parent.matrix_local.inverted() @ b.matrix_local


def set_ctrl(rig, spec, bone, gx, gy, gz, frame=None):
    assert bone in spec.CTRL_BONES, bone
    loc = ctrl_delta_to_loc(rest_rel(rig, bone), (gx, gy, gz))
    pb = rig.pose.bones[bone]
    pb.location = loc
    if frame is not None:
        pb.keyframe_insert("location", frame=frame, group=bone)
    return loc
