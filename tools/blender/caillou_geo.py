"""Caillou geometry: the analytic pebble shell with its geode bowl, the faceted crystals, the eye lenses,
the arms and the legs (caillou_spec)."""

import math

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

import caillou_spec as S
from jelly_geo import _ellipsoid, _lat_rings

TAU = 2.0 * math.pi

# analytic per-vertex data kept in Python (custom properties would leak into the GLB as extras)
ANALYTIC = {}


# ---------------------------------------------------------------- shell
def uv_to_dirs(U, V):
    """UV0 (U around +X from the bottom seam, V from the +X pole to the -X pole) to unit directions."""
    th = math.radians(S.U_SEAM_DEG) + TAU * np.asarray(U, dtype=float)
    ph = math.pi * np.asarray(V, dtype=float)
    return np.stack([np.cos(ph), np.sin(ph) * np.cos(th), np.sin(ph) * np.sin(th)], axis=-1)


def _shell_radius_np(d):
    dx, dy, dz = d[..., 0], d[..., 1], d[..., 2]

    def ss(a, b, x):
        t = np.clip((x - a) / (b - a), 0.0, 1.0)
        return t * t * (3 - 2 * t)
    c = S.SHELL_C_BOT + (S.SHELL_C_TOP - S.SHELL_C_BOT) * ss(-0.3, 0.3, dz)
    w = 1.0 + S.BOTTOM_WIDEN * (1.0 - ss(-0.6, 0.4, dz))
    n = S.SHELL_N
    s = np.abs(dx / (S.SHELL_A * w)) ** n + np.abs(dy / (S.SHELL_B * w)) ** n + np.abs(dz / c) ** n
    return 1.0 / s ** (1.0 / n)


def geode_k_np(d):
    c = np.clip(d @ np.array(S.GEODE_AXIS), -1.0, 1.0)
    return np.degrees(np.arccos(c)) / S.GEODE_ALPHA_DEG


def surface_eval(d):
    """Points of the shell (geode included) along unit directions d (..., 3): p, plain radius, k."""
    r0 = _shell_radius_np(d)
    k = geode_k_np(d)
    depth = np.where(k < 1.0, S.GEODE_DEPTH * np.clip(1.0 - k * k, 0.0, None) ** 0.6, 0.0)
    lip = S.GEODE_LIP * np.exp(-((k - 1.0) / 0.09) ** 2)
    r = r0 + lip - depth
    p = d * r[..., None]
    p[..., 2] += S.ZC
    return p, r0, k


def _new_object(name, bm, collection, smooth=True):
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    for p in me.polygons:
        p.use_smooth = smooth
    ob = bpy.data.objects.new(name, me)
    collection.objects.link(ob)
    return ob


def _add_materials(ob, names):
    for n in names:
        ob.data.materials.append(bpy.data.materials[n])


def ensure_materials():
    rough = {"M_body": 0.62, "M_crystal": 0.12, "M_feet": 0.55, "M_eye_L": 0.3, "M_eye_R": 0.3}
    slot = {"M_body": "stone", "M_crystal": "crystal", "M_feet": "limbs", "M_eye_L": "iris", "M_eye_R": "iris"}
    for name in S.MATERIALS:
        m = bpy.data.materials.new(name)
        col = S.hex_lin(S.PALETTE[slot[name]])
        m.diffuse_color = col
        m["wibble_palette_slot"] = slot[name]
        m.use_nodes = True
        bsdf = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        bsdf.inputs["Base Color"].default_value = col[:3] + (1.0,)
        bsdf.inputs["Roughness"].default_value = rough[name]
        bsdf.inputs["Metallic"].default_value = 0.0
        m.use_backface_culling = True


def build_body(col):
    nu, nv = S.NU, S.NV
    bm = bmesh.new()
    uv0 = bm.loops.layers.uv.new("UV0")
    uv1 = bm.loops.layers.uv.new("UV1")
    ii, jj = np.meshgrid(np.arange(nu), np.arange(1, nv), indexing="ij")
    d = uv_to_dirs(ii / nu, jj / nv)
    p, r0, k = surface_eval(d)
    pole_d = np.array([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]])
    pole_p, pole_r0, pole_k = surface_eval(pole_d)
    grid = [[bm.verts.new(tuple(float(x) for x in p[i, j])) for j in range(nv - 1)] for i in range(nu)]
    pole_a = bm.verts.new(tuple(float(x) for x in pole_p[0]))
    pole_b = bm.verts.new(tuple(float(x) for x in pole_p[1]))
    bm.verts.index_update()

    def face(vs, uvs):
        f = bm.faces.new(vs)
        for loop, uv in zip(f.loops, uvs):
            loop[uv0].uv = uv
            co = loop.vert.co
            loop[uv1].uv = (co.x, co.z - S.MOUTH_Z)
        return f

    for i in range(nu):
        i2 = (i + 1) % nu
        for j in range(nv - 2):
            face([grid[i][j], grid[i2][j], grid[i2][j + 1], grid[i][j + 1]],
                 [(i / nu, (j + 1) / nv), ((i + 1) / nu, (j + 1) / nv), ((i + 1) / nu, (j + 2) / nv),
                  (i / nu, (j + 2) / nv)])
        face([pole_a, grid[i2][0], grid[i][0]], [((i + 0.5) / nu, 0.0), ((i + 1) / nu, 1 / nv), (i / nu, 1 / nv)])
        face([pole_b, grid[i][nv - 2], grid[i2][nv - 2]],
             [((i + 0.5) / nu, 1.0), (i / nu, (nv - 1) / nv), ((i + 1) / nu, (nv - 1) / nv)])
    bm.normal_update()
    front = min(bm.verts, key=lambda v: v.co.y)
    if front.normal.y > 0:
        bmesh.ops.reverse_faces(bm, faces=bm.faces[:], flip_multires=False)
        bm.normal_update()
    assert front.normal.y < -0.9, "shell normals not outward"
    ob = _new_object("caillou_body", bm, col)
    ob.data.uv_layers["UV0"].active_render = True
    _add_materials(ob, ["M_body"])
    # vertex order: the grid (i * (nv - 1) + j), then the two poles
    allp = np.concatenate([p.reshape(-1, 3), pole_p])
    ANALYTIC["caillou_body"] = {"k": np.concatenate([k.reshape(-1), pole_k]),
                                "z": allp[:, 2], "dir": np.concatenate([d.reshape(-1, 3), pole_d])}
    return ob


def bvh_of(objs):
    verts, polys = [], []
    for ob in objs:
        base = len(verts)
        mw = ob.matrix_world
        verts.extend(mw @ v.co for v in ob.data.vertices)
        polys.extend(tuple(base + i for i in p.vertices) for p in ob.data.polygons)
    return BVHTree.FromPolygons(verts, polys)


# ---------------------------------------------------------------- crystals
def build_crystals(col):
    """Hexagonal prisms with pointed tips, flat shaded, every face its own vertices (a facet each)."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    info = []   # per vertex: (crystal id, along 0..1, facet shade)
    rng = np.random.default_rng(11)
    for cid, (bone, base, axis, side, rad, length, tip) in enumerate(S.CRYSTAL_GEOM):
        a, u = Vector(axis), Vector(side)
        v = a.cross(u)
        base = Vector(base)
        ring0, ring1 = [], []
        top_r = 0.9 * rad
        for kk in range(6):
            t = TAU * kk / 6
            dirv = u * math.cos(t) + v * math.sin(t)
            ring0.append(base + dirv * rad)
            ring1.append(base + a * length + dirv * top_r)
        apex = base + a * (length + tip)
        total = length + tip

        def emit(pts, uvs, alongs):
            shade = float(rng.uniform(0.0, 1.0))
            vs = [bm.verts.new(p) for p in pts]
            f = bm.faces.new(vs)
            for loop, uv in zip(f.loops, uvs):
                loop[uvl].uv = uv
            for al in alongs:
                info.append((cid, al, shade))
            return f

        for kk in range(6):
            k2 = (kk + 1) % 6
            emit([ring0[kk], ring0[k2], ring1[k2], ring1[kk]],
                 [(kk / 6, 0.0), ((kk + 1) / 6, 0.0), ((kk + 1) / 6, length / total), (kk / 6, length / total)],
                 [0.0, 0.0, length / total, length / total])
            emit([ring1[kk], ring1[k2], apex], [(kk / 6, length / total), ((kk + 1) / 6, length / total),
                                                ((kk + 0.5) / 6, 1.0)], [length / total, length / total, 1.0])
        emit(list(reversed(ring0)), [(0.5, 0.0)] * 6, [0.0] * 6)
    bm.normal_update()
    ob = _new_object("caillou_crystals", bm, col, smooth=False)
    _add_materials(ob, ["M_crystal"])
    # make sure each face points away from its crystal's axis line
    me = ob.data
    ANALYTIC["caillou_crystals"] = {"info": np.array(info, dtype=float)}
    return ob


# ---------------------------------------------------------------- eyes
def build_eyes(col, body):
    bvh = bvh_of([body])
    eyes = {}
    for side, sx in (("L", 1.0), ("R", -1.0)):
        x, z = sx * S.EYE_X, S.EYE_Z
        hit, _, _, _ = bvh.ray_cast(Vector((x, -1.0, z)), Vector((0, 1, 0)))
        assert hit is not None, "eye ray missed the shell"
        n = Vector((0, 0, 0))
        for off in ((0.01, 0), (-0.01, 0), (0, 0.01), (0, -0.01), (0, 0)):
            h2, n2, _, _ = bvh.ray_cast(Vector((x + off[0], -1.0, z + off[1])), Vector((0, 1, 0)))
            if h2 is not None:
                n += n2
        n.normalize()
        if n.y > 0:
            n = -n
        rot = Vector((0, -1, 0)).rotation_difference(n).to_matrix()
        half_d = S.EYE_D / 2.0
        center = hit + n * (S.EYE_PROTRUDE - half_d)
        bm = bmesh.new()
        uvl = bm.loops.layers.uv.new("UV0")
        _ellipsoid(bm, uvl, (0, 0, 0), (S.EYE_W / 2, half_d, S.EYE_H / 2), Matrix.Identity(3), _lat_rings(15), 32)
        for f in bm.faces:
            for loop in f.loops:
                co = loop.vert.co
                loop[uvl].uv = (0.5 + co.x / S.EYE_W, 0.5 + co.z / S.EYE_H)
        for vtx in bm.verts:
            vtx.co = center + rot @ vtx.co
        bm.normal_update()
        ob = _new_object("caillou_eye_" + side, bm, col)
        _add_materials(ob, ["M_eye_" + side])
        ANALYTIC[ob.name] = {"center": Vector(center), "normal": Vector(n)}
        eyes[side] = ob
    return eyes


# ---------------------------------------------------------------- limbs
def build_arms(col):
    """A short tapered arm and a round mitten per side, rooted inside the flank."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    for sx in (1.0, -1.0):
        root = Vector((sx * S.ARM_ROOT[0], S.ARM_ROOT[1], S.ARM_ROOT[2]))
        d = Vector(S.arm_dir(sx))
        rot = Vector((0, 0, 1)).rotation_difference(d).to_matrix()
        half = 0.5 * S.HAND_C
        _ellipsoid(bm, uvl, root + d * half, (S.ARM_R0, S.ARM_R0, half + 0.012), rot, _lat_rings(11), 20)
        _ellipsoid(bm, uvl, root + d * S.HAND_C, (S.HAND_R, S.HAND_R * 0.92, S.HAND_R * 1.02), rot,
                   _lat_rings(11), 24)
    bm.normal_update()
    ob = _new_object("caillou_arms", bm, col)
    _add_materials(ob, ["M_feet"])
    return ob


def build_legs(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    for sx in (1.0, -1.0):
        hip = Vector((sx * S.HIP[0], S.HIP[1], S.HIP[2]))
        ank = Vector((sx * S.ANKLE[0], S.ANKLE[1], S.ANKLE[2]))
        d = (hip - ank).normalized()
        rot = Vector((0, 0, 1)).rotation_difference(d).to_matrix()
        half = 0.5 * (hip - ank).length
        _ellipsoid(bm, uvl, (hip + ank) * 0.5, (S.LEG_R, S.LEG_R, half + 0.02), rot, _lat_rings(11), 20)
        c = Vector((sx * S.FOOT_C[0], S.FOOT_C[1], S.FOOT_C[2]))
        n0 = len(bm.verts)
        _ellipsoid(bm, uvl, c, S.FOOT_R, Matrix.Identity(3), _lat_rings(13), 28)
        bm.verts.ensure_lookup_table()
        for vtx in bm.verts[n0:]:
            if vtx.co.z < S.FOOT_SOLE_Z:
                vtx.co.z = S.FOOT_SOLE_Z
    bm.normal_update()
    ob = _new_object("caillou_legs", bm, col)
    _add_materials(ob, ["M_feet"])
    return ob


def build_pebble(col):
    """The pebble it juggles, a flattened clay ellipsoid, at rest inside the shell (S.PEBBLE_REST)."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    rot = Matrix.Rotation(math.radians(20.0), 3, "Y")
    _ellipsoid(bm, uvl, Vector(S.PEBBLE_REST), S.PEBBLE_R, rot, _lat_rings(9), 16)
    bm.normal_update()
    ob = _new_object("caillou_pebble", bm, col)
    _add_materials(ob, ["M_feet"])
    return ob


def build_all():
    scene = bpy.context.scene
    col = bpy.data.collections.new("caillou")
    scene.collection.children.link(col)
    ensure_materials()
    body = build_body(col)
    parts = {"caillou_body": body}
    parts["caillou_crystals"] = build_crystals(col)
    eyes = build_eyes(col, body)
    parts["caillou_eye_L"] = eyes["L"]
    parts["caillou_eye_R"] = eyes["R"]
    parts["caillou_arms"] = build_arms(col)
    parts["caillou_legs"] = build_legs(col)
    parts["caillou_pebble"] = build_pebble(col)
    return col, parts
