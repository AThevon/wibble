"""Props (docs/creature.md): bubbleberry dish, marble, suds pile. No rig."""

import math

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector

import jelly_spec as S

TAU = 2 * math.pi

PROP_MATERIALS = {
    "M_dish_glaze": ("#FFF7EC", "cream glaze"),
    "M_dish_rim": ("#3D3A8C", "rim, palette slot feet"),
    "M_berry_raspberry": ("#FF5C8A", "jelly berry, body shader, high transmission"),
    "M_berry_lime": ("#B8F04A", "jelly berry"),
    "M_berry_sky": ("#6FC8FF", "jelly berry"),
    "M_marble": ("#E8F4FF", "opaque-looking glass, fresnel edge, two fixed highlights"),
    "M_marble_swirl": ("#C8F06B", "inner swirl ribbon, palette slot loop"),
    "M_foam": ("#F4F7FF", "opaque foam core, Night Violet AO between bubbles"),
    "M_foam_film": ("#E8F4FF", "thin iridescent film shell, alpha 0.25"),
}
BERRIES = [("raspberry", "#FF5C8A"), ("lime", "#B8F04A"), ("sky", "#6FC8FF")]


def _mat(name):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    hexc, role = PROP_MATERIALS[name]
    m.diffuse_color = S.hex_lin(hexc, 0.25 if name == "M_foam_film" else 1.0)
    m["wibble_role"] = role
    m["wibble_color"] = hexc
    return m


def _obj(name, me, col, mats):
    for p in me.polygons:
        p.use_smooth = True
    for m in mats:
        me.materials.append(_mat(m))
    ob = bpy.data.objects.new(name, me)
    col.objects.link(ob)
    return ob


def _sphere_mesh(name, radius, seg=32, rings=16):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    bmesh.ops.create_uvsphere(bm, u_segments=seg, v_segments=rings, radius=radius, calc_uvs=True)
    src = bm.loops.layers.uv.active
    if src is not None and src != uvl:
        for f in bm.faces:
            for l in f.loops:
                l[uvl].uv = l[src].uv
        bm.loops.layers.uv.remove(src)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    return me


def _lathe(name, profile, seg, rim_from):
    """Revolve a (r, z) profile around Z. Faces whose mean radius >= rim_from use material 1."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    rings = []
    for r, z in profile:
        if r < 1e-9:
            rings.append([bm.verts.new((0, 0, z))])
        else:
            rings.append([bm.verts.new((r * math.cos(TAU * k / seg), r * math.sin(TAU * k / seg), z))
                          for k in range(seg)])
    n = len(profile)
    for i in range(n - 1):
        a, b = rings[i], rings[i + 1]
        for k in range(seg):
            k2 = (k + 1) % seg
            if len(a) == 1:
                vs = (a[0], b[k], b[k2])
                uvs = [((k + 0.5) / seg, i / (n - 1)), (k / seg, (i + 1) / (n - 1)), ((k + 1) / seg, (i + 1) / (n - 1))]
            elif len(b) == 1:
                vs = (a[k], b[0], a[k2])
                uvs = [(k / seg, i / (n - 1)), ((k + 0.5) / seg, (i + 1) / (n - 1)), ((k + 1) / seg, i / (n - 1))]
            else:
                vs = (a[k], b[k], b[k2], a[k2])
                uvs = [(k / seg, i / (n - 1)), (k / seg, (i + 1) / (n - 1)),
                       ((k + 1) / seg, (i + 1) / (n - 1)), ((k + 1) / seg, i / (n - 1))]
            f = bm.faces.new(vs)
            for l, uv in zip(f.loops, uvs):
                l[uvl].uv = uv
            rmean = sum(Vector((v.co.x, v.co.y)).length for v in vs) / len(vs)
            f.material_index = 1 if rmean >= rim_from else 0
    bm.normal_update()
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    return me


def build_dish(col):
    # closed profile: underside from the centre out to the foot ring, up to the rim, back along the bowl
    profile = [(0.0, 0.006), (0.050, 0.006), (0.055, 0.0), (0.066, 0.0), (0.071, 0.006), (0.090, 0.020),
               (0.104, 0.036), (0.110, 0.043), (0.108, 0.045), (0.103, 0.044), (0.094, 0.034),
               (0.075, 0.020), (0.045, 0.013), (0.0, 0.011)]
    me = _lathe("prop_dish_saucer", profile, 48, rim_from=0.100)
    obs = [_obj("prop_dish_saucer", me, col, ["M_dish_glaze", "M_dish_rim"])]
    r = 0.0225
    for k, (name, hexc) in enumerate(BERRIES):
        a = math.radians(90 + 120 * k)
        pos = (0.032 * math.cos(a), 0.032 * math.sin(a), 0.016 + r * 0.92)
        bme = _sphere_mesh("prop_berry_" + name, r, 24, 12)
        ob = _obj("prop_berry_" + name, bme, col, ["M_berry_" + name])
        ob.location = pos
        ob["wibble_flash_color"] = hexc
        obs.append(ob)
    return obs


def build_marble(col):
    me = _sphere_mesh("prop_marble", 0.040, 32, 16)
    ob = _obj("prop_marble", me, col, ["M_marble"])
    ob.location = (0, 0, 0.040)
    # swirl ribbon: a twisted strip inside the sphere
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    n = 40
    rows = []
    for i in range(n + 1):
        t = i / n
        ang = TAU * 0.75 * t
        z = -0.026 + 0.052 * t
        c = Vector((0.012 * math.cos(ang * 2), 0.012 * math.sin(ang * 2), z))
        w = Vector((math.cos(ang), math.sin(ang), 0.0)) * 0.009
        rows.append((bm.verts.new(c - w), bm.verts.new(c + w)))
    for i in range(n):
        f = bm.faces.new((rows[i][0], rows[i][1], rows[i + 1][1], rows[i + 1][0]))
        for l, uv in zip(f.loops, [(0, i / n), (1, i / n), (1, (i + 1) / n), (0, (i + 1) / n)]):
            l[uvl].uv = uv
    sme = bpy.data.meshes.new("prop_marble_swirl")
    bm.to_mesh(sme)
    bm.free()
    sw = _obj("prop_marble_swirl", sme, col, ["M_marble_swirl"])
    sw.parent = ob
    return [ob, sw]


def build_foam(col):
    core = _sphere_mesh("prop_foam_core", 1.0, 20, 10)
    shell = _sphere_mesh("prop_foam_shell", 1.0, 20, 10)
    for m in ("M_foam",):
        core.materials.append(_mat(m))
    shell.materials.append(_mat("M_foam_film"))
    for p in list(core.polygons) + list(shell.polygons):
        p.use_smooth = True
    # A pile that reads at 150 pt seen from the front: big bubbles on the
    # floor, smaller ones in the valleys between them, a little crown on
    # top, each pressed into what holds it up (foam squashes together), so
    # nothing seems to float. (x, depth y, radius), bottom row first.
    layout = [
        (-0.060, 0.010, 0.019), (-0.024, -0.012, 0.027), (0.019, 0.008, 0.030),
        (0.058, -0.010, 0.022), (0.078, 0.016, 0.012),
        (-0.044, 0.004, 0.018), (0.000, 0.000, 0.021), (0.041, -0.002, 0.017),
        (-0.019, -0.004, 0.014), (0.022, 0.006, 0.013), (0.002, -0.006, 0.010),
    ]
    placed = []
    for (x, y, r) in layout:
        z = r
        for (px, py, pz, pr) in placed:
            reach = (r + pr) * 0.86
            dxy = math.hypot(x - px, y - py)
            if dxy < reach:
                z = max(z, pz + math.sqrt(reach ** 2 - dxy ** 2))
        placed.append((x, y, z, r))
    obs = []
    for k, (x, y, z, r) in enumerate(placed):
        a = bpy.data.objects.new("prop_foam_%02d" % k, core)
        a.location = (x, y, z)
        a.scale = (r, r, r)
        col.objects.link(a)
        b = bpy.data.objects.new("prop_foam_%02d_film" % k, shell)
        b.parent = a
        b.scale = (1.06, 1.06, 1.06)
        col.objects.link(b)
        obs += [a, b]
    return obs, placed


def build_all(scene):
    out = {}
    for key, fn in (("prop_dish", build_dish), ("prop_marble", build_marble)):
        col = bpy.data.collections.new(key)
        scene.collection.children.link(col)
        out[key] = fn(col)
    col = bpy.data.collections.new("prop_foam")
    scene.collection.children.link(col)
    obs, placed = build_foam(col)
    out["prop_foam"] = obs
    return out, placed
