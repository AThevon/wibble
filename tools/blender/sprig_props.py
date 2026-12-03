"""Sprig's toys (docs/sprig.md, "Toys"): a little terracotta plant saucer with three tiny watering cans it waters
itself with (the jelly's dish and berries: a can a bite), and a fluffy dandelion puff it blows on, catches on a
leaf and sneezes away (the jelly's marble). No rig.

Built as the jelly's props are, deterministic. Each can is one mesh (its body, its spout and its rose, its handle):
the toy shader paints it a colour of its own by its index (as the juice boxes' flavours), its rose and handle a
darker tone by COLOR_0. The saucer has a little puddle of water in it. The puff is a seed head: a small core, its
seeds' fine stalks out all round, each ending in a fluffy tuft, and a soft shell the shader draws faintly over
them, so it reads as a ball of fluff at any size. The materials' colours here only stand in for the previews.
"""

import math

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector

import creature_props as P
import sprig_spec as S

TAU = 2 * math.pi

MATERIALS = {
    "M_saucer": ("#C9774A", "a little terracotta plant saucer, matte clay, a darker rim"),
    "M_water": ("#8FD3F4", "a shallow puddle of water in the saucer, glossy, see-through a little"),
    "M_can": ("#6FB7D9", "a tiny tin watering can: its body a colour per can (sky, mint, buttercup), a darker rose "
                         "and handle (COLOR_0.r 0.6), satin"),
    "M_puff": ("#F7F4EA", "the dandelion's fluff: the seeds' tufts and a soft shell over them (COLOR_0.g 1 the "
                          "shell: drawn faint, see-through), soft and bright"),
    "M_puff_seed": ("#A08A5C", "the seed head's core and its seeds' fine stalks"),
}

CAN_R = S.CAN_R
CAN_H = S.CAN_H


def _mat(name):
    hexc, role = MATERIALS[name]
    return P.mat(name, hexc, role, S.hex_lin)


def _bm_mesh(name, bm):
    me = bpy.data.meshes.new(name)
    bm.normal_update()
    bm.to_mesh(me)
    bm.free()
    return me


def saucer_mesh(name, seg=48):
    """A shallow plant saucer: a flat foot, a flared wall with a rolled lip, its floor at DISH_TOP."""
    rings = [(0.070, 0.0), (0.078, 0.001), (0.082, 0.006), (0.088, P.DISH_TOP + 0.004), (0.086, P.DISH_TOP + 0.007),
             (0.081, P.DISH_TOP + 0.006), (0.077, P.DISH_TOP + 0.001), (0.072, P.DISH_TOP)]
    verts = []
    for r, z in rings:
        for k in range(seg):
            a = TAU * k / seg
            verts.append((r * math.cos(a), r * math.sin(a), z))
    faces = P.grid_faces(len(rings), seg, closed=True)
    uvs = P.grid_uvs(len(rings), seg, closed=True)
    bottom, top = len(verts), len(verts) + 1
    verts += [(0.0, 0.0, 0.0), (0.0, 0.0, P.DISH_TOP)]
    last = (len(rings) - 1) * seg
    for k in range(seg):
        k2 = (k + 1) % seg
        faces.append((bottom, k2, k))
        uvs.append([(0.5, 0.5)] * 3)
        faces.append((top, last + k, last + k2))
        uvs.append([(0.5, 0.5)] * 3)
    me = P.mesh_from(name, verts, faces, uvs)
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bm.to_mesh(me)
    bm.free()
    return me


def puddle_mesh(name, seg=40):
    """A shallow puddle on the saucer's floor, a little wobbly at its edge."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    c = bm.verts.new((0.0, 0.0, P.DISH_TOP + 0.0012))
    ring = []
    for k in range(seg):
        a = TAU * k / seg
        r = 0.050 + 0.004 * math.sin(3 * a + 0.4) + 0.002 * math.sin(7 * a)
        ring.append(bm.verts.new((r * math.cos(a), r * math.sin(a), P.DISH_TOP + 0.0010)))
    for k in range(seg):
        f = bm.faces.new((c, ring[k], ring[(k + 1) % seg]))
        for loop in f.loops:
            loop[uvl].uv = (0.5 + loop.vert.co.x * 8, 0.5 + loop.vert.co.y * 8)
    return _bm_mesh(name, bm)


def _smooth(pts, radii, n):
    """A Catmull-Rom curve through `pts`, `n` steps a span (the radii eased along it), so a bent tube reads round."""
    P_ = [Vector(p) for p in pts]
    P_ = [P_[0] * 2 - P_[1]] + P_ + [P_[-1] * 2 - P_[-2]]
    out, rr = [], []
    for i in range(1, len(P_) - 2):
        p0, p1, p2, p3 = P_[i - 1], P_[i], P_[i + 1], P_[i + 2]
        for k in range(n):
            t = k / n
            out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                              + (3 * p1 - p0 - 3 * p2 + p3) * t * t * t))
            rr.append(radii[i - 1] + (radii[i] - radii[i - 1]) * t)
    out.append(P_[-2])
    rr.append(radii[-1])
    return [tuple(p) for p in out], rr


def can_mesh(name):
    """A tiny watering can centred on its origin: a rounded tin body, a long gooseneck spout rising out of its lower
    side toward +X to a rose (sprig_spec.CAN_SPOUT), a handle arching over its back. COLOR_0.r: 1 the body, 0.6 the
    rose and handle."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    seg, rows = 20, 9
    rings = []
    for j in range(rows + 1):
        t = j / rows
        z = -CAN_H / 2 + CAN_H * t
        r = CAN_R * (0.94 + 0.10 * math.sin(math.pi * min(1.0, t * 1.1)))
        if j == 0 or j == rows:
            r *= 0.88
        rings.append([bm.verts.new((r * math.cos(TAU * k / seg), r * math.sin(TAU * k / seg), z)) for k in range(seg)])
    for j in range(rows):
        for k in range(seg):
            k2 = (k + 1) % seg
            bm.faces.new((rings[j][k], rings[j][k2], rings[j + 1][k2], rings[j + 1][k]))
    cb = bm.verts.new((0.0, 0.0, -CAN_H / 2))
    ct = bm.verts.new((0.0, 0.0, CAN_H / 2 + 0.002))
    for k in range(seg):
        k2 = (k + 1) % seg
        bm.faces.new((cb, rings[0][k2], rings[0][k]))
        bm.faces.new((ct, rings[-1][k], rings[-1][k2]))
    n_body = len(bm.verts)
    me_body = _bm_mesh(name + "_body", bm)
    # the spout: a long gooseneck out of the lower side toward +X, rising to its rose
    pts, radii = _smooth(S.CAN_SPOUT, [0.0034, 0.0030, 0.0027, 0.0025, 0.0024], 4)
    me_spout = P.tube(name + "_spout", pts, radii, sides=8)
    # the rose: a little flared cap on the spout's end
    bm = bmesh.new()
    res = bmesh.ops.create_cone(bm, cap_ends=True, segments=12, radius1=0.0028, radius2=0.0055, depth=0.005)
    d = Vector(pts[-1]) - Vector(pts[-2])
    rot = Vector((0, 0, 1)).rotation_difference(d.normalized()).to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=Matrix.Translation(Vector(pts[-1]) + d.normalized() * 0.003) @ rot,
                        verts=bm.verts[:])
    me_rose = _bm_mesh(name + "_rose", bm)
    # the handle: an arc over its back (-X)
    hp = []
    for k in range(9):
        a = math.pi * k / 8
        hp.append((-CAN_R * 0.3 - CAN_R * 0.75 * math.sin(a), 0.0, CAN_H * 0.05 + CAN_H * 0.42 * (1 - math.cos(a)) * 0.6
                   + CAN_H * 0.25 * math.sin(a)))
    me_handle = P.tube(name + "_handle", hp, 0.0018, sides=8)
    out = bmesh.new()
    for m in (me_body, me_spout, me_rose, me_handle):
        out.from_mesh(m)
    bmesh.ops.recalc_face_normals(out, faces=out.faces[:])
    uv = out.loops.layers.uv.get("UV0") or out.loops.layers.uv.new("UV0")
    for f in out.faces:
        for loop in f.loops:
            co = loop.vert.co
            loop[uv].uv = (0.5 + math.atan2(co.y, co.x) / TAU, 0.5 + co.z / CAN_H)
    me = _bm_mesh(name, out)
    for m in (me_body, me_spout, me_rose, me_handle):
        bpy.data.meshes.remove(m)
    tone = np.ones(len(me.vertices))
    tone[n_body:] = 0.6
    attr = me.color_attributes.new("COLOR_0", "FLOAT_COLOR", "POINT")
    attr.data.foreach_set("color", np.stack([tone, np.zeros_like(tone), np.zeros_like(tone),
                                             np.ones_like(tone)], axis=1).astype(np.float32).reshape(-1))
    return me


def build_cans(col):
    saucer = P.obj("prop_dish_saucer", saucer_mesh("prop_dish_saucer"), col, [_mat("M_saucer"), _mat("M_water")])
    pm = puddle_mesh("prop_puddle")
    bm = bmesh.new()
    bm.from_mesh(saucer.data)
    n = len(bm.faces)
    bm.from_mesh(pm)
    bm.faces.ensure_lookup_table()
    for k in range(n, len(bm.faces)):
        bm.faces[k].material_index = 1
    bm.to_mesh(saucer.data)
    bm.free()
    bpy.data.meshes.remove(pm)
    obs = [saucer]
    for k in range(3):
        name = "prop_bite_%d" % k
        me = can_mesh(name)
        x, y, _ = P.bite_spot(k)
        # the spout straight out from the middle of the saucer: the engine turns it back by that azimuth (its
        # spot's) once the can is in its mitten, where the clips hold it as built, its spout toward +X
        a = math.atan2(y, x)
        me.transform(Matrix.Rotation(a, 4, "Z"))
        ob = P.obj(name, me, col, [_mat("M_can")], smooth=True)
        ob.location = (x, y, P.BITE_Z)
        obs.append(ob)
    return obs


def build_dandelion(col):
    """The seed head, centred on the top node 0.040 m up: the core, the stalks, the tufts, a soft shell."""
    rng = np.random.default_rng(5)
    bm = bmesh.new()
    seed_faces = []
    res = bmesh.ops.create_icosphere(bm, subdivisions=2, radius=0.0085)
    core_verts = set(res["verts"])
    n = 96
    ga = math.pi * (3.0 - math.sqrt(5.0))
    tufts = []
    for i in range(n):
        z = 1.0 - 2.0 * (i + 0.5) / n
        r = math.sqrt(max(0.0, 1.0 - z * z))
        a = i * ga
        d = Vector((r * math.cos(a), r * math.sin(a), z))
        d = (d + Vector(rng.normal(0.0, 0.06, 3))).normalized()
        L = 0.026 + 0.002 * rng.random()
        side = d.orthogonal().normalized()
        side2 = d.cross(side).normalized()
        w = 0.00045
        base = d * 0.008
        tip = d * L
        quad = []
        for p in (base, tip):
            for s in (side, side2):
                quad.append((p + s * w, p - s * w))
        v = [bm.verts.new(p) for pair in quad for p in pair]
        # two crossed thin ribbons along the stalk
        f1 = bm.faces.new((v[0], v[1], v[5], v[4]))
        f2 = bm.faces.new((v[2], v[3], v[7], v[6]))
        seed_faces += [f1, f2]
        tufts.append((tip, d))
    bm.normal_update()
    me_seeds = _bm_mesh("prop_dandelion_seeds", bm)
    # the tufts: little fluffy domes at each stalk's end
    bm = bmesh.new()
    for tip, d in tufts:
        res = bmesh.ops.create_icosphere(bm, subdivisions=1, radius=1.0)
        R = Vector((0, 0, 1)).rotation_difference(d).to_matrix()
        M = Matrix.Translation(tip) @ R.to_4x4() @ Matrix.Diagonal((0.0060, 0.0060, 0.0026, 1.0))
        bmesh.ops.transform(bm, matrix=M, verts=res["verts"])
    n_tuft = len(bm.verts)
    res = bmesh.ops.create_icosphere(bm, subdivisions=3, radius=0.025)
    me_fluff = _bm_mesh("prop_dandelion_fluff", bm)
    shell = np.zeros(len(me_fluff.vertices))
    shell[n_tuft:] = 1.0
    attr = me_fluff.color_attributes.new("COLOR_0", "FLOAT_COLOR", "POINT")
    attr.data.foreach_set("color", np.stack([np.ones_like(shell), shell, np.zeros_like(shell),
                                             np.ones_like(shell)], axis=1).astype(np.float32).reshape(-1))
    for me in (me_seeds, me_fluff):
        if "UV0" not in me.uv_layers:
            me.uv_layers.new(name="UV0")
    top = P.obj("prop_dandelion", me_seeds, col, [_mat("M_puff_seed")])
    top.location = (0.0, 0.0, P.BALL_Z)
    fluff = P.obj("prop_dandelion_fluff", me_fluff, col, [_mat("M_puff")])
    fluff.parent = top
    return [top, fluff]


def build_all(scene):
    out = {}
    out["prop_dandelion"] = build_dandelion(P.collection(scene, "prop_dandelion"))
    out["prop_watering_can"] = build_cans(P.collection(scene, "prop_watering_can"))
    return out
