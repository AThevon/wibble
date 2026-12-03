"""Sprig geometry (sprig_spec): the pot (a surface of revolution of its profile: a round belly, a rolled rim, the
inside wall down under the soil), the soil, the eye lenses, the stem with the leaves' petioles, the three round
leaves (both faces), the bud's sepals and the flower's heart, the five petals (each its own part, closed into a
bud at rest), the stubby arms, the mitten hands, the short legs and round little feet.

UV0 of the pot, soil, stem, leaves, bud, petals and limbs points into one mask atlas (sprig_masks.py): the pot in
the lower half, the others in tiles of the upper half (TILES).
"""

import math

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

import sprig_spec as S
from jelly_geo import _ellipsoid, _lat_rings

TAU = 2.0 * math.pi

# atlas tiles (u0, v0, u1, v1) of mask UV0 (Blender V: 0 at the bottom row)
TILES = {
    "body": (0.0, 0.0, 1.0, 0.5),
    "leaf": (0.0, 0.5, 0.25, 0.75),
    "stem": (0.25, 0.5, 0.5, 0.75),
    "arm": (0.5, 0.5, 0.75, 0.75),
    "hand": (0.75, 0.5, 1.0, 0.75),
    "leg": (0.0, 0.75, 0.25, 1.0),
    "foot": (0.25, 0.75, 0.5, 1.0),
    "petal": (0.5, 0.75, 0.75, 1.0),
    "soil": (0.75, 0.75, 1.0, 1.0),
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
    rough = {"M_body": 0.6, "M_soil": 0.95, "M_feet": 0.65, "M_eye_L": 0.3, "M_eye_R": 0.3, "M_stem": 0.6,
             "M_leaf": 0.5, "M_bud": 0.6, "M_petal": 0.55}
    for name in S.MATERIALS:
        m = bpy.data.materials.new(name)
        slot = S.MATERIAL_SLOTS[name]
        col = S.hex_lin(S.PALETTE[slot])
        m.diffuse_color = col
        m["wibble_palette_slot"] = slot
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


# ---------------------------------------------------------------- the pot
def pot_point(u, s):
    """The pot's surface at its UV (u round from the seam down its back, s along its profile)."""
    rz = S.profile_at(s)
    th = math.radians(S.U_SEAM_DEG) + TAU * np.asarray(u, dtype=float)
    return np.stack([rz[..., 0] * np.cos(th), rz[..., 0] * np.sin(th), rz[..., 1]], axis=-1)


def build_body(col):
    nu, nv = S.NU, S.NV
    bm = bmesh.new()
    uv0 = bm.loops.layers.uv.new("UV0")
    uv1 = bm.loops.layers.uv.new("UV1")
    P = S.PROFILE
    sv = S.PROFILE_S
    grid = []
    pts = []
    for i in range(nu):
        th = math.radians(S.U_SEAM_DEG) + TAU * i / nu
        ring = []
        for j in range(1, nv - 1):
            r, z = P[j]
            co = (r * math.cos(th), r * math.sin(th), z)
            ring.append(bm.verts.new(co))
            pts.append(co)
        grid.append(ring)
    pole_a = bm.verts.new((0.0, 0.0, P[0][1]))
    pole_b = bm.verts.new((0.0, 0.0, P[-1][1]))
    pts += [(0.0, 0.0, P[0][1]), (0.0, 0.0, P[-1][1])]

    def face(vs, uvs):
        f = bm.faces.new(vs)
        for loop, uv in zip(f.loops, uvs):
            loop[uv0].uv = tile_uv("body", uv[0], uv[1])
            co = loop.vert.co
            loop[uv1].uv = (co.x, co.z - S.MOUTH_Z)
        return f

    m = nv - 2
    for i in range(nu):
        i2 = (i + 1) % nu
        for j in range(m - 1):
            face([grid[i][j], grid[i2][j], grid[i2][j + 1], grid[i][j + 1]],
                 [(i / nu, sv[j + 1]), ((i + 1) / nu, sv[j + 1]), ((i + 1) / nu, sv[j + 2]), (i / nu, sv[j + 2])])
        face([pole_a, grid[i2][0], grid[i][0]], [((i + 0.5) / nu, 0.0), ((i + 1) / nu, sv[1]), (i / nu, sv[1])])
        face([pole_b, grid[i][m - 1], grid[i2][m - 1]],
             [((i + 0.5) / nu, 1.0), (i / nu, sv[m]), ((i + 1) / nu, sv[m])])
    bm.normal_update()
    front = min(bm.verts, key=lambda v: v.co.y)
    if front.normal.y > 0:
        bmesh.ops.reverse_faces(bm, faces=bm.faces[:], flip_multires=False)
        bm.normal_update()
    assert front.normal.y < -0.9, "pot normals not outward"
    ob = _new_object("sprig_body", bm, col)
    ob.data.uv_layers["UV0"].active_render = True
    _add_materials(ob, ["M_body"])
    s_of = [sv[j] for i in range(nu) for j in range(1, nv - 1)] + [0.0, 1.0]
    ANALYTIC["sprig_body"] = {"p": np.array(pts), "s": np.array(s_of)}
    return ob


def soil_height(r, a):
    """The soil's top at radius r, azimuth a: crowned toward the middle, lumpy with little clods."""
    u = min(1.0, r / S.SOIL_R)
    crown = S.SOIL_CROWN * (1.0 - u * u)
    lump = 0.0022 * math.sin(7.0 * a + 13.0 * r) * math.sin(5.0 * a - 31.0 * r + 1.3)
    lump += 0.0013 * math.sin(17.0 * a + 41.0 * r + 0.7)
    edge = 1.0 - max(0.0, (u - 0.9) / 0.1)
    return S.SOIL_Z + crown + lump * (0.4 + 0.6 * edge)


def build_soil(col):
    """The soil in the pot: a crowned lumpy disc, its rim a hair into the inside wall."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    rings, seg = 14, 72
    centre = bm.verts.new((0.0, 0.0, soil_height(0.0, 0.0)))
    grid = []
    for k in range(1, rings + 1):
        r = S.SOIL_R * k / rings
        ring = []
        for q in range(seg):
            a = TAU * q / seg
            z = soil_height(r, a)
            if k == rings:
                z -= 0.004
            ring.append(bm.verts.new((r * math.cos(a), r * math.sin(a), z)))
        grid.append(ring)
    # a short skirt down into the pot, so no gap shows at the wall
    skirt = [bm.verts.new((S.SOIL_R * 0.995 * math.cos(TAU * q / seg), S.SOIL_R * 0.995 * math.sin(TAU * q / seg),
                           S.SOIL_Z - 0.016)) for q in range(seg)]
    grid.append(skirt)

    def uv(v):
        x, y = v.co.x, v.co.y
        return tile_uv("soil", 0.5 + 0.5 * x / (S.SOIL_R * 1.01), 0.5 + 0.5 * y / (S.SOIL_R * 1.01))

    for q in range(seg):
        q2 = (q + 1) % seg
        f = bm.faces.new((centre, grid[0][q], grid[0][q2]))
        for loop in f.loops:
            loop[uvl].uv = uv(loop.vert)
    for k in range(len(grid) - 1):
        for q in range(seg):
            q2 = (q + 1) % seg
            f = bm.faces.new((grid[k][q], grid[k + 1][q], grid[k + 1][q2], grid[k][q2]))
            for loop in f.loops:
                loop[uvl].uv = uv(loop.vert)
    bm.normal_update()
    if centre.normal.z < 0:
        bmesh.ops.reverse_faces(bm, faces=bm.faces[:], flip_multires=False)
        bm.normal_update()
    ob = _new_object("sprig_soil", bm, col)
    _add_materials(ob, ["M_soil"])
    return ob


# ---------------------------------------------------------------- eyes
def build_eyes(col, body):
    bvh = bvh_of([body])
    eyes = {}
    for side, sx in (("L", 1.0), ("R", -1.0)):
        x, z = sx * S.EYE_X, S.EYE_Z
        hit, _, _, _ = bvh.ray_cast(Vector((x, -1.0, z)), Vector((0, 1, 0)))
        assert hit is not None, "eye ray missed the pot"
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
        ob = _new_object("sprig_eye_" + side, bm, col)
        _add_materials(ob, ["M_eye_" + side])
        ANALYTIC[ob.name] = {"center": Vector(center), "normal": Vector(n)}
        eyes[side] = ob
    return eyes


# ---------------------------------------------------------------- tubes (stem, petioles, arms, legs)
def _frame_from(z, hint):
    z = Vector(z).normalized()
    x = Vector(hint) - z * Vector(hint).dot(z)
    if x.length < 1e-6:
        x = Vector((1, 0, 0)) - z * z.x
    x.normalize()
    y = z.cross(x)
    return Matrix((x, y, z)).transposed()


def _tube(bm, uvl, centers, radii, tile, up_hint=(0.0, 0.0, 1.0), segs=20, cap_start=True, cap_end=True,
          v_range=(0.0, 1.0), squash=1.0):
    """A tube through `centers` with a parallel-transported frame, rounded caps; UV0 = (u around, v along by arc
    length) in `tile`. Returns per-vertex (s, u) along the tube."""
    C = [Vector(c) for c in centers]
    n = len(C)
    tang = [(C[min(i + 1, n - 1)] - C[max(i - 1, 0)]).normalized() for i in range(n)]
    seglen = [0.0] + [(C[i] - C[i - 1]).length for i in range(1, n)]
    acc = np.cumsum(seglen)
    total = acc[-1]
    cap0 = radii[0] if cap_start else 0.0
    cap1 = radii[-1] if cap_end else 0.0
    L = total + cap0 + cap1
    frames = [_frame_from(tang[0], up_hint)]
    for i in range(1, n):
        q = tang[i - 1].rotation_difference(tang[i])
        frames.append(q.to_matrix() @ frames[-1])
    rings = []
    info = []

    def vv(s):
        return v_range[0] + (v_range[1] - v_range[0]) * s

    def ring_at(center, F, r, s):
        ring = []
        for k in range(segs):
            a = TAU * k / segs
            p = center + F @ Vector((r * math.cos(a), r * squash * math.sin(a), 0.0))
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
        for j in range(1, cap_rings + 1):
            ang = (math.pi / 2) * j / (cap_rings + 1)
            r = radii[-1] * math.cos(ang)
            off = radii[-1] * math.sin(ang)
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


# ---------------------------------------------------------------- the stem and the petioles
def stem_curve():
    pts = _spline(S.STEM_PTS + [S.bud_point(0.010)], 8)
    radii = []
    R = S.STEM_R + (S.STEM_R[-1] * 1.35,)
    seg = len(R) - 1
    for i in range(len(pts)):
        t = i / 8.0
        k = min(int(t), seg - 1)
        f = t - k
        radii.append(R[k] + (R[k + 1] - R[k]) * (f * f * (3 - 2 * f)))
    return pts, radii


def petiole_curve(name):
    base, bb, _, n, _ = S.LEAVES[name]
    b, e = Vector(base) - Vector((0.0, 0.0, 0.018)), Vector(bb)
    nn = Vector(S._norm(n))
    mid = (Vector(base) + e) * 0.5 + Vector((0.0, 0.0, 0.010)) - nn * 0.004
    return [b, Vector(base), mid, e + (e - mid).normalized() * 0.012]


def build_stem(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    pts, radii = stem_curve()
    info = [(0, s, u) for s, u in _tube(bm, uvl, pts, radii, "stem", up_hint=(0.0, -1.0, 0.0), segs=14,
                                         v_range=(0.0, 0.6))]
    for k, nm in enumerate(S.LEAF_NAMES):
        c = _spline([tuple(p) for p in petiole_curve(nm)], 4)
        rr = [S.PETIOLE_R[0] + (S.PETIOLE_R[1] - S.PETIOLE_R[0]) * j / (len(c) - 1) for j in range(len(c))]
        info += [(k + 1, s, u) for s, u in _tube(bm, uvl, c, rr, "stem", up_hint=(0.0, -1.0, 0.0), segs=10,
                                                 v_range=(0.62, 1.0))]
    bm.normal_update()
    ob = _new_object("sprig_stem", bm, col)
    _add_materials(ob, ["M_stem"])
    ANALYTIC["sprig_stem"] = {"info": np.array(info)}
    return ob


# ---------------------------------------------------------------- the leaves
def leaf_frame(name, s):
    """A leaf's midrib point at s (0 base, 1 tip), its face's normal and its across direction (at rest)."""
    p = Vector(S.leaf_point(name, s))
    e = 1e-3
    tang = (Vector(S.leaf_point(name, min(1.0, s + e))) - Vector(S.leaf_point(name, max(0.0, s - e)))).normalized()
    n = Vector(S._norm(S.LEAVES[name][3]))
    n = (n - tang * n.dot(tang)).normalized()
    across = n.cross(tang).normalized()
    return p, n, across


def leaf_half_width(s, W):
    """A big round leaf: a full round blade, its base rounded into the petiole, a short soft point at its tip."""
    s = min(max(s, 0.0), 1.0)
    w = math.sin(math.pi * s ** 0.80) ** 0.45
    if s > 0.90:
        w *= 1.0 - 0.45 * ((s - 0.90) / 0.10) ** 1.3
    return 0.5 * W * w


def build_leaves(col):
    """Three round blades with a midrib folded a little up, cupped, a soft wave at the edge, two faces (seen from
    both sides), each its own part."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    ns, nw = 20, 11
    info = []
    for li, nm in enumerate(S.LEAF_NAMES):
        W = S.LEAVES[nm][4]
        grid = {}
        for side in (1.0, -1.0):
            for i in range(ns + 1):
                s = i / ns
                p, n, across = leaf_frame(nm, s)
                width = leaf_half_width(s, W)
                for j in range(nw):
                    w = -1.0 + 2.0 * j / (nw - 1)
                    fold = 0.006 * (1.0 - abs(w)) * min(1.0, s * 5.0)
                    cup = 0.014 * (w * w) * math.sin(math.pi * min(1.0, s * 1.05))
                    wave = 0.0018 * math.sin(9.0 * s + 3.0 * w + li) * abs(w) ** 2
                    q = p + across * (w * width) + n * (fold + cup + wave + side * S.LEAF_T * 0.5)
                    grid[(side, i, j)] = bm.verts.new(q)
                    info.append((li, s, w, 1.0 if side > 0 else 0.0))
        top_ref = None
        for side in (1.0, -1.0):
            for i in range(ns):
                for j in range(nw - 1):
                    quad = [grid[(side, i, j)], grid[(side, i + 1, j)], grid[(side, i + 1, j + 1)],
                            grid[(side, i, j + 1)]]
                    if side < 0:
                        quad = list(reversed(quad))
                    try:
                        f = bm.faces.new(quad)
                    except ValueError:
                        continue
                    idx = {(side, i, j): (j, i), (side, i + 1, j): (j, i + 1), (side, i + 1, j + 1): (j + 1, i + 1),
                           (side, i, j + 1): (j + 1, i)}
                    for loop in f.loops:
                        key = next(k for k, vv in grid.items() if vv is loop.vert and k in idx)
                        jj, ii = idx[key]
                        loop[uvl].uv = tile_uv("leaf", jj / (nw - 1), ii / ns)
                    if side > 0 and i == ns // 2 and j == nw // 2:
                        top_ref = f
        for i in range(ns):
            for j in (0, nw - 1):
                a, b = grid[(1.0, i, j)], grid[(1.0, i + 1, j)]
                c, d = grid[(-1.0, i + 1, j)], grid[(-1.0, i, j)]
                quad = [a, d, c, b] if j == 0 else [a, b, c, d]
                try:
                    f = bm.faces.new(quad)
                except ValueError:
                    continue
                for loop in f.loops:
                    loop[uvl].uv = tile_uv("leaf", j / (nw - 1), i / ns)
        bm.normal_update()
        _, n_mid, _ = leaf_frame(nm, 0.5)
        if top_ref is not None and top_ref.normal.dot(n_mid) < 0:
            pass
    bm.normal_update()
    # the top faces' normals along each leaf's face normal
    me_faces = list(bm.faces)
    bad = 0
    for f in me_faces:
        c = f.calc_center_median()
        best = min(S.LEAF_NAMES, key=lambda nm: (Vector(S.leaf_point(nm, 0.5)) - c).length)
        _, n_mid, _ = leaf_frame(best, 0.5)
        if f.normal.dot(n_mid) < -0.2:
            bad += 1
    ob = _new_object("sprig_leaves", bm, col)
    _add_materials(ob, ["M_leaf"])
    ANALYTIC["sprig_leaves"] = {"info": np.array(info)}
    return ob


# ---------------------------------------------------------------- the bud: sepals and the flower's heart
def build_bud(col):
    """The calyx where the stem meets the flower, five little pointed sepals cupping the bud's base, and the
    flower's heart inside (hidden while it is closed)."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    part = []
    base = Vector(S.BUD_BASE)
    # the calyx: a little bulb
    n0 = len(bm.verts)
    _ellipsoid(bm, uvl, base + Vector((0.0, 0.0, 0.004)), (0.013, 0.013, 0.010), Matrix.Identity(3),
               _lat_rings(7), 16)
    part += [0.0] * (len(bm.verts) - n0)
    # the heart: a domed disc
    n0 = len(bm.verts)
    _ellipsoid(bm, uvl, base + Vector((0.0, 0.0, S.PETAL_BASE_H + 0.004)), (S.HEART_R, S.HEART_R, 0.008),
               Matrix.Identity(3), _lat_rings(9), 24)
    part += [1.0] * (len(bm.verts) - n0)
    # the sepals: little pointed leaflets hugging the bud's base, between the petals
    for k in range(S.PETALS):
        a = S.petal_azimuth(k) + math.pi / S.PETALS
        rad = Vector((math.cos(a), math.sin(a), 0.0))
        tan = Vector((-math.sin(a), math.cos(a), 0.0))
        rows = 6
        cols = 5
        vs = {}
        for side in (1.0, -1.0):
            for i in range(rows + 1):
                t = i / rows
                h = 0.002 + t * S.SEPAL_LEN * 0.9
                r = S.bud_radius(h) + 0.0018 + 0.004 * t * t
                w = 0.010 * math.sin(math.pi * min(1.0, 0.25 + t * 0.8)) * (1.0 - t * 0.85)
                for j in range(cols):
                    x = -1.0 + 2.0 * j / (cols - 1)
                    off = tan * (x * w)
                    nrm = rad
                    p = base + Vector((0.0, 0.0, h)) + rad * r + off + nrm * (side * 0.0008)
                    vs[(side, i, j)] = bm.verts.new(p)
                    part.append(0.0)
        for side in (1.0, -1.0):
            for i in range(rows):
                for j in range(cols - 1):
                    quad = [vs[(side, i, j)], vs[(side, i, j + 1)], vs[(side, i + 1, j + 1)], vs[(side, i + 1, j)]]
                    if side < 0:
                        quad = list(reversed(quad))
                    try:
                        f = bm.faces.new(quad)
                    except ValueError:
                        continue
                    for loop in f.loops:
                        loop[uvl].uv = tile_uv("stem", 0.5, 0.95)
    for f in bm.faces:
        for loop in f.loops:
            if loop[uvl].uv[0] < 0.25 or loop[uvl].uv[1] < 0.5:
                loop[uvl].uv = tile_uv("stem", 0.5, 0.95)
    bm.normal_update()
    ob = _new_object("sprig_bud", bm, col)
    _add_materials(ob, ["M_bud"])
    ANALYTIC["sprig_bud"] = {"part": np.array(part)}
    return ob


# ---------------------------------------------------------------- the petals: closed into the bud at rest
PETAL_W = 0.064


def petal_half_width(t):
    """A petal's half width (meters) at t along it: a narrow claw at its base, broad, a round tip."""
    if t < 0.62:
        w = 0.42 + 0.58 * math.sin(0.5 * math.pi * t / 0.62)
    else:
        w = math.sqrt(max(0.0, 1.0 - ((t - 0.62) / 0.40) ** 2))
    return 0.5 * PETAL_W * max(w, 0.04)


def petal_point(k, t, x, shell=0.0):
    """Petal k's surface at t along it (0 its base, 1 its tip) and x across it (-1..1), closed into the bud: its
    width wraps round the bud (far round near the bud's point, where the bud is thin); `shell` pushes it out
    along its normal (its two faces)."""
    a0 = S.petal_azimuth(k)
    h = S.PETAL_BASE_H + t * (S.BUD_H * 0.97 - S.PETAL_BASE_H)
    r = S.bud_radius(h) + 0.0011 * (k % S.PETALS) + 0.0004 + shell
    span = min(petal_half_width(t) / max(r, 1e-4), math.radians(150.0))
    a = a0 + x * span + 0.20 * t * t
    base = Vector(S.BUD_BASE)
    return base + Vector((r * math.cos(a), r * math.sin(a), h))


def build_petals(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    info = []
    rows, cols = 12, 9
    for k in range(S.PETALS):
        vs = {}
        for side in (1.0, -1.0):
            for i in range(rows + 1):
                t = i / rows
                for j in range(cols):
                    x = -1.0 + 2.0 * j / (cols - 1)
                    p = petal_point(k, t, x, shell=0.0009 * side)
                    vs[(side, i, j)] = bm.verts.new(p)
                    info.append((k, t, x, 1.0 if side > 0 else 0.0))
        for side in (1.0, -1.0):
            for i in range(rows):
                for j in range(cols - 1):
                    quad = [vs[(side, i, j)], vs[(side, i, j + 1)], vs[(side, i + 1, j + 1)], vs[(side, i + 1, j)]]
                    if side < 0:
                        quad = list(reversed(quad))
                    f = bm.faces.new(quad)
                    for loop, (ii, jj) in zip(f.loops, ([(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)] if side > 0
                                                        else [(i + 1, j), (i + 1, j + 1), (i, j + 1), (i, j)])):
                        loop[uvl].uv = tile_uv("petal", jj / (cols - 1), ii / rows)
        for i in range(rows):
            for j in (0, cols - 1):
                a, b = vs[(1.0, i, j)], vs[(1.0, i + 1, j)]
                c, d = vs[(-1.0, i + 1, j)], vs[(-1.0, i, j)]
                quad = [a, b, c, d] if j == 0 else [a, d, c, b]
                f = bm.faces.new(quad)
                for loop in f.loops:
                    loop[uvl].uv = tile_uv("petal", j / (cols - 1), i / rows)
        top = [vs[(1.0, rows, j)] for j in range(cols)]
        bot = [vs[(-1.0, rows, j)] for j in range(cols)]
        for j in range(cols - 1):
            f = bm.faces.new((top[j], top[j + 1], bot[j + 1], bot[j]))
            for loop in f.loops:
                loop[uvl].uv = tile_uv("petal", 0.5, 1.0)
    bm.normal_update()
    # outward: the outer faces' normals away from the bud's axis
    ax = Vector(S.BUD_BASE)
    flip = 0
    for f in bm.faces:
        c = f.calc_center_median()
        radial = Vector((c.x - ax.x, c.y - ax.y, 0.0))
        flip += 1 if f.normal.dot(radial) < 0 else -1
    if flip > 0:
        bmesh.ops.reverse_faces(bm, faces=bm.faces[:], flip_multires=False)
        bm.normal_update()
    ob = _new_object("sprig_petals", bm, col)
    _add_materials(ob, ["M_petal"])
    ANALYTIC["sprig_petals"] = {"info": np.array(info)}
    return ob


# ---------------------------------------------------------------- arms and hands
def arm_centres(sx, step=0.010):
    total = S.UPPER + S.FORE
    ks = [-0.03] + list(np.arange(0.0, total + 1e-6, step))
    if ks[-1] < total - 1e-6:
        ks.append(total)
    pts = [Vector(S.arm_point(sx, k)) for k in ks]
    radii = []
    for k in ks:
        if k <= S.UPPER:
            t = max(0.0, k) / S.UPPER
            radii.append(S.ARM_R[0] + (S.ARM_R[1] - S.ARM_R[0]) * t)
        else:
            t = (k - S.UPPER) / S.FORE
            radii.append(S.ARM_R[1] + (S.ARM_R[2] - S.ARM_R[1]) * t)
    return pts, radii


def build_arms(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    info = []
    for sx in (1.0, -1.0):
        pts, radii = arm_centres(sx)
        tinfo = _tube(bm, uvl, pts, radii, "arm", up_hint=(0.0, -1.0, 0.0), segs=16)
        info.extend((sx, s, u) for s, u in tinfo)
    bm.normal_update()
    ob = _new_object("sprig_arms", bm, col)
    _add_materials(ob, ["M_feet"])
    ANALYTIC["sprig_arms"] = {"info": np.array(info)}
    return ob


def build_hands(col):
    """Each hand: a round mitten palm, a thumb and three stubby nubs, each its own bone."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    info = []
    for sx in (1.0, -1.0):
        F = S.hand_frame(sx)
        c = Vector(S.palm_centre(sx))
        n0 = len(bm.verts)
        nf0 = len(bm.faces)
        R = Matrix((F.col[0], F.col[1], F.col[2])).transposed()
        _ellipsoid(bm, uvl, c, S.PALM_R, R, _lat_rings(11), 22)
        bm.verts.ensure_lookup_table()
        bm.faces.ensure_lookup_table()
        for vtx in bm.verts[n0:]:
            loc = R.transposed() @ (vtx.co - c)
            if loc.x < 0:
                vtx.co = c + R @ Vector((loc.x * 0.82, loc.y, loc.z))
            info.append((sx, 0))
        for f in bm.faces[nf0:]:
            for loop in f.loops:
                u, v = loop[uvl].uv
                loop[uvl].uv = tile_uv("hand", u * 0.5, v)
        for k, name in enumerate(S.FINGER_NAMES):
            base, tip = (Vector(p) for p in S.finger_base_tip(sx, name))
            r = S.FINGERS[name][3]
            d = (tip - base).normalized()
            start = base - d * 0.006
            cs = [start + (tip - start) * (j / 3.0) for j in range(4)]
            rr = [r * (1.0 - 0.08 * j / 3.0) for j in range(4)]
            n0 = len(bm.verts)
            _tube(bm, uvl, cs, rr, "hand", up_hint=tuple(F.col[0]), segs=10)
            for _ in range(len(bm.verts) - n0):
                info.append((sx, k + 1))
    bm.normal_update()
    ob = _new_object("sprig_hands", bm, col)
    _add_materials(ob, ["M_feet"])
    ANALYTIC["sprig_hands"] = {"info": np.array(info)}
    return ob


# ---------------------------------------------------------------- legs and feet
def build_legs(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    info = []
    for sx in (1.0, -1.0):
        hip = Vector((sx * S.HIP[0], S.HIP[1], S.HIP[2] + 0.02))
        ank = Vector((sx * S.ANKLE[0], S.ANKLE[1], S.ANKLE[2]))
        n0 = len(bm.verts)
        cs = [hip + (ank - hip) * (j / 6.0) for j in range(7)]
        rr = [S.LEG_R[0] + (S.LEG_R[1] - S.LEG_R[0]) * j / 6.0 for j in range(7)]
        _tube(bm, uvl, cs, rr, "leg", up_hint=(0.0, -1.0, 0.0), segs=16)
        info.extend([(sx, 0)] * (len(bm.verts) - n0))
        c = Vector((sx * S.FOOT_C[0], S.FOOT_C[1], S.FOOT_C[2]))
        n0 = len(bm.verts)
        nf0 = len(bm.faces)
        _ellipsoid(bm, uvl, c, S.FOOT_R, Matrix.Identity(3), _lat_rings(13), 28)
        bm.verts.ensure_lookup_table()
        bm.faces.ensure_lookup_table()
        for vtx in bm.verts[n0:]:
            # a round little foot: the toe fuller and a touch higher, the heel tucked, the sole flat
            yn = (vtx.co.y - c.y) / S.FOOT_R[1]
            if yn < 0:
                vtx.co.z += 0.006 * yn * yn * (vtx.co.z - c.z + S.FOOT_R[2]) / (2 * S.FOOT_R[2])
            if vtx.co.z < S.FOOT_SOLE_Z:
                vtx.co.z = S.FOOT_SOLE_Z
            info.append((sx, 1))
        for f in bm.faces[nf0:]:
            for loop in f.loops:
                u, v = loop[uvl].uv
                loop[uvl].uv = tile_uv("foot", u, v)
    bm.normal_update()
    ob = _new_object("sprig_legs", bm, col)
    _add_materials(ob, ["M_feet"])
    ANALYTIC["sprig_legs"] = {"info": np.array(info)}
    return ob


def build_all():
    scene = bpy.context.scene
    col = bpy.data.collections.new("sprig")
    scene.collection.children.link(col)
    ensure_materials()
    body = build_body(col)
    parts = {"sprig_body": body}
    parts["sprig_soil"] = build_soil(col)
    eyes = build_eyes(col, body)
    parts["sprig_eye_L"] = eyes["L"]
    parts["sprig_eye_R"] = eyes["R"]
    parts["sprig_stem"] = build_stem(col)
    parts["sprig_leaves"] = build_leaves(col)
    parts["sprig_bud"] = build_bud(col)
    parts["sprig_petals"] = build_petals(col)
    parts["sprig_arms"] = build_arms(col)
    parts["sprig_hands"] = build_hands(col)
    parts["sprig_legs"] = build_legs(col)
    return col, parts
