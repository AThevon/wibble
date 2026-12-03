"""Tiggy geometry (tiggy_spec): the head-body mass from its distance field, the eye lenses, the nose, the
whiskers, the round ears, the arms with their paws, the legs with their feet, the tail, the pebble.

UV0 of every furry part points into one mask atlas (tiggy_masks.py): the body in the lower half, the
tail, the arms, the legs and the ears in tiles of the upper half (TILES).
"""

import math

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

import tiggy_spec as S
from jelly_geo import _ellipsoid, _lat_rings

TAU = 2.0 * math.pi

# atlas tiles (u0, v0, u1, v1) of mask UV0 (Blender V: 0 at the bottom row)
TILES = {
    "body": (0.0, 0.0, 1.0, 0.5),
    "tail": (0.0, 0.5, 0.5, 0.75),
    "arm": (0.5, 0.5, 0.75, 0.75),
    "paw": (0.75, 0.5, 1.0, 0.75),
    "leg": (0.0, 0.75, 0.25, 1.0),
    "foot": (0.25, 0.75, 0.5, 1.0),
    "ear": (0.5, 0.75, 0.75, 1.0),
    "spare": (0.75, 0.75, 1.0, 1.0),
}

# analytic per-vertex data kept in Python (custom properties would leak into the GLB as extras)
ANALYTIC = {}


def tile_uv(tile, u, v):
    u0, v0, u1, v1 = TILES[tile]
    return (u0 + (u1 - u0) * u, v0 + (v1 - v0) * v)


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
    rough = {"M_body": 0.75, "M_feet": 0.75, "M_eye_L": 0.3, "M_eye_R": 0.3, "M_nose": 0.4, "M_whisker": 0.5,
             "M_prop": 0.7}
    for name in S.MATERIALS:
        m = bpy.data.materials.new(name)
        slot = S.MATERIAL_SLOTS.get(name)
        col = S.hex_lin(S.PALETTE[slot]) if slot else S.hex_lin(S.FIXED_COLORS["pebble"])
        m.diffuse_color = col
        m["wibble_palette_slot"] = slot or "pebble"
        m.use_nodes = True
        bsdf = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        bsdf.inputs["Base Color"].default_value = col[:3] + (1.0,)
        bsdf.inputs["Roughness"].default_value = rough[name]
        bsdf.inputs["Metallic"].default_value = 0.0
        m.use_backface_culling = True


def bvh_of(objs):
    verts, polys = [], []
    for ob in objs:
        base = len(verts)
        mw = ob.matrix_world
        verts.extend(mw @ v.co for v in ob.data.vertices)
        polys.extend(tuple(base + i for i in p.vertices) for p in ob.data.polygons)
    return BVHTree.FromPolygons(verts, polys)


# ---------------------------------------------------------------- body
def build_body(col):
    nu, nv = S.NU, S.NV
    bm = bmesh.new()
    uv0 = bm.loops.layers.uv.new("UV0")
    uv1 = bm.loops.layers.uv.new("UV1")
    ii, jj = np.meshgrid(np.arange(nu), np.arange(1, nv), indexing="ij")
    d = S.uv_to_dirs(ii / nu, jj / nv)
    p, _ = S.march(d)
    pole_d = np.array([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]])
    pole_p, _ = S.march(pole_d)
    grid = [[bm.verts.new(tuple(float(x) for x in p[i, j])) for j in range(nv - 1)] for i in range(nu)]
    pole_a = bm.verts.new(tuple(float(x) for x in pole_p[0]))
    pole_b = bm.verts.new(tuple(float(x) for x in pole_p[1]))
    bm.verts.index_update()

    def face(vs, uvs):
        f = bm.faces.new(vs)
        for loop, uv in zip(f.loops, uvs):
            loop[uv0].uv = tile_uv("body", uv[0], uv[1])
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
    assert front.normal.y < -0.9, "body normals not outward"
    ob = _new_object("tiggy_body", bm, col)
    ob.data.uv_layers["UV0"].active_render = True
    _add_materials(ob, ["M_body"])
    allp = np.concatenate([p.reshape(-1, 3), pole_p])
    ANALYTIC["tiggy_body"] = {"p": allp}
    return ob


# ---------------------------------------------------------------- eyes
def build_eyes(col, body):
    bvh = bvh_of([body])
    eyes = {}
    for side, sx in (("L", 1.0), ("R", -1.0)):
        x, z = sx * S.EYE_X, S.EYE_Z
        hit, _, _, _ = bvh.ray_cast(Vector((x, -1.0, z)), Vector((0, 1, 0)))
        assert hit is not None, "eye ray missed the head"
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
        ob = _new_object("tiggy_eye_" + side, bm, col)
        _add_materials(ob, ["M_eye_" + side])
        ANALYTIC[ob.name] = {"center": Vector(center), "normal": Vector(n)}
        eyes[side] = ob
    return eyes


# ---------------------------------------------------------------- nose
def build_nose(col):
    """A rounded little triangle, wide on top, on the muzzle between the whisker pads."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    fp = Vector(S.front_point(0.0, S.NOSE_C[2]))
    center = Vector((0.0, fp.y + 0.004, S.NOSE_C[2]))
    _ellipsoid(bm, uvl, (0, 0, 0), (S.NOSE_W / 2, S.NOSE_D / 2, S.NOSE_H / 2), Matrix.Identity(3),
               _lat_rings(11), 24)
    for vtx in bm.verts:
        zn = vtx.co.z / (S.NOSE_H / 2)
        k = 1.0 - 0.42 * max(0.0, -zn) - 0.10 * max(0.0, zn) ** 2      # narrower toward its point
        vtx.co.x *= k
        vtx.co.y -= 0.006 * (1.0 - zn * zn)                           # a little proud in the middle
        vtx.co = center + vtx.co
    for f in bm.faces:
        for loop in f.loops:
            loop[uvl].uv = tile_uv("spare", 0.5, 0.5)
    bm.normal_update()
    ob = _new_object("tiggy_nose", bm, col)
    _add_materials(ob, ["M_nose"])
    return ob


# ---------------------------------------------------------------- whiskers
def _bez(a, b, droop, t):
    a, b = Vector(a), Vector(b)
    mid = (a + b) * 0.5 + Vector((0.0, -0.006, droop))
    return a * (1 - t) ** 2 + mid * 2 * (1 - t) * t + b * t * t


def build_whiskers(col):
    """Thin ribbons facing the viewer, three a side, both faces (they are seen from in front and behind)."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    seg = 8
    for sx in (1.0, -1.0):
        for k, (root, tip) in enumerate(S.WHISKERS):
            r = (sx * root[0], root[1], root[2])
            t_ = (sx * tip[0], tip[1], tip[2])
            droop = 0.008 - 0.004 * k
            pts = [_bez(r, t_, droop, i / seg) for i in range(seg + 1)]
            for face_side in (1.0, -1.0):
                left, right = [], []
                for i, p in enumerate(pts):
                    tang = (pts[min(i + 1, seg)] - pts[max(i - 1, 0)]).normalized()
                    perp = Vector((0.0, -1.0, 0.0)).cross(tang).normalized()
                    w = S.WHISKER_W[0] + (S.WHISKER_W[1] - S.WHISKER_W[0]) * (i / seg)
                    q = p + Vector((0.0, -0.0004 * face_side, 0.0))
                    left.append(bm.verts.new(q + perp * w * 0.5))
                    right.append(bm.verts.new(q - perp * w * 0.5))
                for i in range(seg):
                    quad = [left[i], right[i], right[i + 1], left[i + 1]]
                    f = bm.faces.new(quad if face_side > 0 else list(reversed(quad)))
                    for loop in f.loops:
                        loop[uvl].uv = tile_uv("spare", 0.25, 0.25)
    bm.normal_update()
    ob = _new_object("tiggy_whiskers", bm, col, smooth=False)
    _add_materials(ob, ["M_whisker"])
    return ob


# ---------------------------------------------------------------- ears
def build_ears(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    info = []
    for sx in (1.0, -1.0):
        c, R = S.ear_frame(sx)
        n0 = len(bm.verts)
        nf0 = len(bm.faces)
        _ellipsoid(bm, uvl, (0, 0, 0), S.EAR_R, Matrix.Identity(3), _lat_rings(13), 28)
        bm.verts.ensure_lookup_table()
        bm.faces.ensure_lookup_table()
        for vtx in bm.verts[n0:]:
            x, y, z = vtx.co
            zn = z / S.EAR_R[2]
            # a shallow cup on the front: the inner ear
            if y < 0:
                xn = x / S.EAR_R[0]
                cup = max(0.0, 1.0 - xn * xn - max(0.0, zn) ** 2 * 0.6 - max(0.0, -zn) * 0.2)
                vtx.co.y = y * (1.0 - 0.55 * cup)
            # rounder on top, a little narrower at the base
            vtx.co.x = x * (1.0 - 0.12 * max(0.0, -zn))
            info.append((sx, x / S.EAR_R[0], y / S.EAR_R[1], zn))
            vtx.co = Vector(c) + R @ vtx.co
        for f in bm.faces[nf0:]:
            for loop in f.loops:
                u, v = loop[uvl].uv
                loop[uvl].uv = tile_uv("ear", u, v)
    bm.normal_update()
    ob = _new_object("tiggy_ears", bm, col)
    _add_materials(ob, ["M_feet"])
    ANALYTIC["tiggy_ears"] = {"info": np.array(info)}
    return ob


# ---------------------------------------------------------------- tubes (arms, legs, tail)
def _frame_from(z, hint):
    z = Vector(z).normalized()
    x = Vector(hint) - z * Vector(hint).dot(z)
    if x.length < 1e-6:
        x = Vector((1, 0, 0)) - z * z.x
    x.normalize()
    y = z.cross(x)
    return Matrix((x, y, z)).transposed()


def _tube(bm, uvl, centers, radii, tile, up_hint=(0.0, 0.0, 1.0), segs=20, cap_start=True, cap_end=True,
          v_range=(0.0, 1.0), tip=1.0):
    """A tube through `centers` with a parallel-transported frame (u = 0 on the side of `up_hint`), rounded
    caps; UV0 = (u around, v along by arc length) in `tile`. `tip` > 1 draws the end cap out that many radii
    long into a soft point (a tuft, not a sawn end). Returns per-vertex (s, u) along the tube."""
    C = [Vector(c) for c in centers]
    n = len(C)
    tang = [(C[min(i + 1, n - 1)] - C[max(i - 1, 0)]).normalized() for i in range(n)]
    seglen = [0.0] + [(C[i] - C[i - 1]).length for i in range(1, n)]
    acc = np.cumsum(seglen)
    total = acc[-1]
    cap0 = radii[0] if cap_start else 0.0
    cap1 = radii[-1] * tip if cap_end else 0.0
    L = total + cap0 + cap1
    frames = [_frame_from(tang[0], up_hint)]
    for i in range(1, n):
        prev = frames[-1]
        q = tang[i - 1].rotation_difference(tang[i])
        frames.append((q.to_matrix() @ prev))
    rings = []
    info = []

    def vv(s):
        return v_range[0] + (v_range[1] - v_range[0]) * s

    def ring_at(center, F, r, s):
        ring = []
        for k in range(segs):
            a = TAU * k / segs
            p = center + F @ Vector((r * math.cos(a), r * math.sin(a), 0.0))
            ring.append(bm.verts.new(p))
            info.append((s, k / segs))
        return ring

    cap_rings = 4
    if cap_start:
        for j in range(cap_rings, 0, -1):
            ang = (math.pi / 2) * j / (cap_rings + 1)
            r = radii[0] * math.cos(ang)
            off = radii[0] * math.sin(ang)
            rings.append((ring_at(C[0] - tang[0] * off, frames[0], r, (cap0 - off) / L), (cap0 - off) / L))
    for i in range(n):
        s = (cap0 + acc[i]) / L
        rings.append((ring_at(C[i], frames[i], radii[i], s), s))
    if cap_end:
        end_rings = cap_rings if tip <= 1.0 else cap_rings + 3
        for j in range(1, end_rings + 1):
            ang = (math.pi / 2) * j / (end_rings + 1)
            r = radii[-1] * math.cos(ang) ** (1.0 if tip <= 1.0 else 0.8)
            off = radii[-1] * tip * math.sin(ang)
            s = (cap0 + total + off) / L
            rings.append((ring_at(C[-1] + tang[-1] * off, frames[-1], r, s), s))
    start = bm.verts.new(C[0] - tang[0] * cap0)
    info.append((0.0, 0.0))
    end = bm.verts.new(C[-1] + tang[-1] * cap1)
    info.append((1.0, 0.0))
    for (ra, sa), (rb, sb) in zip(rings[:-1], rings[1:]):
        for k in range(segs):
            k2 = (k + 1) % segs
            f = bm.faces.new((ra[k], ra[k2], rb[k2], rb[k]))
            uvs = [(k / segs, sa), ((k + 1) / segs, sa), ((k + 1) / segs, sb), (k / segs, sb)]
            for loop, uv in zip(f.loops, uvs):
                loop[uvl].uv = tile_uv(tile, uv[0], vv(uv[1]))
    r0, s0 = rings[0]
    r1, s1 = rings[-1]
    for k in range(segs):
        k2 = (k + 1) % segs
        f = bm.faces.new((start, r0[k2], r0[k]))
        for loop, uv in zip(f.loops, [((k + 0.5) / segs, 0.0), ((k + 1) / segs, s0), (k / segs, s0)]):
            loop[uvl].uv = tile_uv(tile, uv[0], vv(uv[1]))
        f = bm.faces.new((r1[k], r1[k2], end))
        for loop, uv in zip(f.loops, [(k / segs, s1), ((k + 1) / segs, s1), ((k + 0.5) / segs, 1.0)]):
            loop[uvl].uv = tile_uv(tile, uv[0], vv(uv[1]))
    return info


def _spline(pts, per_seg):
    """Catmull-Rom through pts (end points repeated), per_seg samples a segment."""
    P = [Vector(p) for p in pts]
    P = [P[0] * 2 - P[1]] + P + [P[-1] * 2 - P[-2]]
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for k in range(per_seg):
            t = k / per_seg
            t2, t3 = t * t, t * t * t
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    out.append(P[-2])
    return out


def paw_frame(sx):
    """The paw's local frame: z along the arm toward its tip, y toward the viewer's side (front)."""
    d = Vector(S.arm_dir(sx))
    F = _frame_from(d, (0.0, -1.0, 0.0))
    # columns: x = the front hint projected (toward the viewer), y = z cross x
    return F


def build_arms(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    info = []
    for sx in (1.0, -1.0):
        root = Vector((sx * S.ARM_ROOT[0], S.ARM_ROOT[1], S.ARM_ROOT[2]))
        d = Vector(S.arm_dir(sx))
        centers = [root - d * 0.03, root + d * (0.5 * S.HAND_C), root + d * S.HAND_C]
        tinfo = _tube(bm, uvl, centers, [S.ARM_R0, 0.5 * (S.ARM_R0 + S.ARM_R1), S.ARM_R1], "arm",
                      up_hint=(0.0, -1.0, 0.0), segs=20)
        info.extend(("arm", sx, s, u, 0.0) for s, u in tinfo)
        F = paw_frame(sx)
        nf0 = len(bm.faces)
        n0 = len(bm.verts)
        _ellipsoid(bm, uvl, root + d * S.HAND_C, (S.PAW_R[0], S.PAW_R[1], S.PAW_R[2]), F, _lat_rings(13), 28)
        bm.verts.ensure_lookup_table()
        bm.faces.ensure_lookup_table()
        for vtx in bm.verts[n0:]:
            loc = F.transposed() @ (vtx.co - (root + d * S.HAND_C))
            info.append(("paw", sx, loc.x / S.PAW_R[0], loc.y / S.PAW_R[1], loc.z / S.PAW_R[2]))
        for f in bm.faces[nf0:]:
            for loop in f.loops:
                u, v = loop[uvl].uv
                loop[uvl].uv = tile_uv("paw", u, v)
    bm.normal_update()
    ob = _new_object("tiggy_arms", bm, col)
    _add_materials(ob, ["M_feet"])
    ANALYTIC["tiggy_arms"] = {"info": info}
    return ob


def build_legs(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    for sx in (1.0, -1.0):
        hip = Vector((sx * S.HIP[0], S.HIP[1], S.HIP[2] + 0.03))
        ank = Vector((sx * S.ANKLE[0], S.ANKLE[1], S.ANKLE[2]))
        _tube(bm, uvl, [hip, (hip + ank) * 0.5, ank], [S.LEG_R0, 0.5 * (S.LEG_R0 + S.LEG_R1), S.LEG_R1], "leg",
              up_hint=(0.0, -1.0, 0.0), segs=20)
        c = Vector((sx * S.FOOT_C[0], S.FOOT_C[1], S.FOOT_C[2]))
        n0 = len(bm.verts)
        nf0 = len(bm.faces)
        _ellipsoid(bm, uvl, c, S.FOOT_R, Matrix.Identity(3), _lat_rings(13), 28)
        bm.verts.ensure_lookup_table()
        bm.faces.ensure_lookup_table()
        for vtx in bm.verts[n0:]:
            if vtx.co.z < S.FOOT_SOLE_Z:
                vtx.co.z = S.FOOT_SOLE_Z
        for f in bm.faces[nf0:]:
            for loop in f.loops:
                u, v = loop[uvl].uv
                loop[uvl].uv = tile_uv("foot", u, v)
    bm.normal_update()
    ob = _new_object("tiggy_legs", bm, col)
    _add_materials(ob, ["M_feet"])
    return ob


def tail_curve():
    pts = _spline(S.TAIL_PTS, 8)
    seg = len(S.TAIL_PTS) - 1
    radii = []
    for i in range(len(pts)):
        t = i / 8.0
        k = min(int(t), seg - 1)
        f = t - k
        radii.append(S.TAIL_R[k] + (S.TAIL_R[k + 1] - S.TAIL_R[k]) * (f * f * (3 - 2 * f)))
    return pts, radii


def build_tail(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    pts, radii = tail_curve()
    info = _tube(bm, uvl, pts, radii, "tail", up_hint=(0.0, 0.0, 1.0), segs=18, tip=1.9)
    bm.normal_update()
    ob = _new_object("tiggy_tail", bm, col)
    _add_materials(ob, ["M_feet"])
    ANALYTIC["tiggy_tail"] = {"info": np.array(info)}
    return ob


def build_pebble(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    rot = Matrix.Rotation(math.radians(18.0), 3, "Y")
    _ellipsoid(bm, uvl, Vector(S.PEBBLE_REST), S.PEBBLE_R, rot, _lat_rings(9), 16)
    for f in bm.faces:
        for loop in f.loops:
            loop[uvl].uv = tile_uv("spare", 0.75, 0.75)
    bm.normal_update()
    ob = _new_object("tiggy_pebble", bm, col)
    _add_materials(ob, ["M_prop"])
    return ob


def build_all():
    scene = bpy.context.scene
    col = bpy.data.collections.new("tiggy")
    scene.collection.children.link(col)
    ensure_materials()
    body = build_body(col)
    parts = {"tiggy_body": body}
    eyes = build_eyes(col, body)
    parts["tiggy_eye_L"] = eyes["L"]
    parts["tiggy_eye_R"] = eyes["R"]
    parts["tiggy_nose"] = build_nose(col)
    parts["tiggy_whiskers"] = build_whiskers(col)
    parts["tiggy_ears"] = build_ears(col)
    parts["tiggy_arms"] = build_arms(col)
    parts["tiggy_legs"] = build_legs(col)
    parts["tiggy_tail"] = build_tail(col)
    parts["tiggy_pebble"] = build_pebble(col)
    return col, parts
