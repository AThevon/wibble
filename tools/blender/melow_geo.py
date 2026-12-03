"""Melow geometry (melow_spec): the melon from its distance field, the eye lenses behind the sunglasses, the
eyebrows, the curly stem and its leaf, the sunglasses (a frame and two lenses, separate parts with their own
materials), the noodle arms with their elbows, the four-fingered hands, the legs with their long flat feet, the
juice box.

UV0 of the body, stem, leaf, brows and limbs points into one mask atlas (melow_masks.py): the body in the lower
half, the leaf, stem, arms, hands, legs, feet and brows in tiles of the upper half (TILES). The glasses' lenses
have their own UV0 (0..1 over each lens) and a UV1 across both.
"""

import math

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

import melow_spec as S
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
    "brow": (0.5, 0.75, 0.75, 1.0),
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
    rough = {"M_body": 0.45, "M_feet": 0.6, "M_eye_L": 0.3, "M_eye_R": 0.3, "M_brow": 0.7, "M_stem": 0.7,
             "M_leaf": 0.55, "M_glasses_frame": 0.25, "M_glasses_lens": 0.05, "M_prop": 0.6}
    for name in S.MATERIALS:
        m = bpy.data.materials.new(name)
        slot = S.MATERIAL_SLOTS.get(name)
        if slot:
            col = S.hex_lin(S.PALETTE[slot])
        elif name == "M_glasses_lens":
            col = S.hex_lin(S.FIXED_COLORS["lens"])
        else:
            col = S.hex_lin(S.FIXED_COLORS["juice"])
        m.diffuse_color = col
        m["wibble_palette_slot"] = slot or ("lens" if name == "M_glasses_lens" else "juice")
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
    pole_d = np.array([[0.0, 0.0, -1.0], [0.0, 0.0, 1.0]])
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
    ob = _new_object("melow_body", bm, col)
    ob.data.uv_layers["UV0"].active_render = True
    _add_materials(ob, ["M_body"])
    allp = np.concatenate([p.reshape(-1, 3), pole_p])
    ANALYTIC["melow_body"] = {"p": allp}
    return ob


# ---------------------------------------------------------------- eyes (behind the glasses)
def build_eyes(col, body):
    bvh = bvh_of([body])
    eyes = {}
    for side, sx in (("L", 1.0), ("R", -1.0)):
        x, z = sx * S.EYE_X, S.EYE_Z
        hit, _, _, _ = bvh.ray_cast(Vector((x, -1.0, z)), Vector((0, 1, 0)))
        assert hit is not None, "eye ray missed the melon"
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
        ob = _new_object("melow_eye_" + side, bm, col)
        _add_materials(ob, ["M_eye_" + side])
        ANALYTIC[ob.name] = {"center": Vector(center), "normal": Vector(n)}
        eyes[side] = ob
    return eyes


# ---------------------------------------------------------------- tubes (brows, stem, arms, legs)
def _frame_from(z, hint):
    z = Vector(z).normalized()
    x = Vector(hint) - z * Vector(hint).dot(z)
    if x.length < 1e-6:
        x = Vector((1, 0, 0)) - z * z.x
    x.normalize()
    y = z.cross(x)
    return Matrix((x, y, z)).transposed()


def _tube(bm, uvl, centers, radii, tile, up_hint=(0.0, 0.0, 1.0), segs=20, cap_start=True, cap_end=True,
          v_range=(0.0, 1.0), tip=1.0, squash=1.0):
    """A tube through `centers` with a parallel-transported frame (u = 0 on the side of `up_hint`), rounded
    caps; UV0 = (u around, v along by arc length) in `tile`; `squash` flattens the section across its frame's
    y. Returns per-vertex (s, u) along the tube."""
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


# ---------------------------------------------------------------- eyebrows
def brow_curve(sx, n=9):
    """The brow's centreline on side sx at rest: a little arc over the frame, lying on the rind."""
    c = Vector(S.brow_point(sx))
    pts = []
    for k in range(n):
        t = -1.0 + 2.0 * k / (n - 1)
        x = c.x + sx * t * S.BROW_LEN / 2
        z = c.z + S.BROW_ARC * (1.0 - t * t) - 0.003 * t
        p = S.front_point(x, z)
        pts.append(Vector((p[0], p[1] - 0.0035, p[2])))
    return pts


def build_brows(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    for sx in (1.0, -1.0):
        pts = brow_curve(sx)
        n = len(pts)
        radii = [S.BROW_R * (0.72 + 0.28 * math.sin(math.pi * (0.15 + 0.7 * k / (n - 1)))) for k in range(n)]
        _tube(bm, uvl, pts, radii, "brow", up_hint=(0.0, -1.0, 0.0), segs=12, squash=0.75)
    bm.normal_update()
    ob = _new_object("melow_brows", bm, col)
    _add_materials(ob, ["M_brow"])
    return ob


# ---------------------------------------------------------------- the stem and the leaf
def stem_curve():
    base = Vector(S.STEM_PTS[0]) - Vector((0.0, 0.0, 0.03))      # sunk into the dimple
    pts = _spline([tuple(base)] + S.STEM_PTS, 8)
    radii = []
    R = (S.STEM_R[0] * 1.15,) + S.STEM_R
    seg = len(R) - 1
    for i in range(len(pts)):
        t = i / 8.0
        k = min(int(t), seg - 1)
        f = t - k
        radii.append(R[k] + (R[k + 1] - R[k]) * (f * f * (3 - 2 * f)))
    return pts, radii


def build_stem(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    pts, radii = stem_curve()
    info = _tube(bm, uvl, pts, radii, "stem", up_hint=(0.0, -1.0, 0.0), segs=14)
    bm.normal_update()
    ob = _new_object("melow_stem", bm, col)
    _add_materials(ob, ["M_stem"])
    ANALYTIC["melow_stem"] = {"info": np.array(info)}
    return ob


def leaf_frame(s):
    """The leaf's midrib point at s (0 base, 1 tip), its face's normal and its across direction."""
    p = Vector(S.leaf_point(s))
    e = 1e-3
    tang = (Vector(S.leaf_point(min(1.0, s + e))) - Vector(S.leaf_point(max(0.0, s - e)))).normalized()
    n0, n1 = Vector(S.LEAF_NORMAL[0]).normalized(), Vector(S.LEAF_NORMAL[1]).normalized()
    n = n0.lerp(n1, s)
    n = (n - tang * n.dot(tang)).normalized()
    across = n.cross(tang).normalized()
    return p, n, across


def build_leaf(col):
    """A pointed oval blade with a folded midrib and a little wave, two faces (it is seen from both sides)."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    ns, nw = 18, 9
    info = []
    grid = {}
    for side in (1.0, -1.0):
        for i in range(ns + 1):
            s = i / ns
            p, n, across = leaf_frame(s)
            width = S.LEAF_W / 2 * (math.sin(math.pi * min(1.0, s * 1.08)) ** 0.75) * (1.0 - 0.25 * s)
            if s < 0.06:
                width *= s / 0.06 * 0.25
            for j in range(nw):
                w = -1.0 + 2.0 * j / (nw - 1)
                fold = 0.0065 * (1.0 - abs(w)) * min(1.0, s * 4.0)          # the midrib folds up
                wave = 0.0022 * math.sin(7.0 * s + 2.0 * w) * abs(w)
                q = p + across * (w * width) + n * (fold + wave + side * S.LEAF_T * 0.5)
                grid[(side, i, j)] = bm.verts.new(q)
                info.append((s, w))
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
                for loop in f.loops:
                    v = loop.vert
                    k = [key for key, vv in grid.items() if vv is v]
                    _, ii, jj = k[0]
                    loop[uvl].uv = tile_uv("leaf", jj / (nw - 1), ii / ns)
    # the rim between the two faces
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
    # outward: the top face's normal points along the leaf's surface normal
    _, n_mid, _ = leaf_frame(0.5)
    top = grid[(1.0, ns // 2, nw // 2)]
    if top.normal.dot(n_mid) < 0:
        bmesh.ops.reverse_faces(bm, faces=bm.faces[:], flip_multires=False)
        bm.normal_update()
    ob = _new_object("melow_leaf", bm, col)
    _add_materials(ob, ["M_leaf"])
    ANALYTIC["melow_leaf"] = {"info": np.array(info)}
    return ob


# ---------------------------------------------------------------- the sunglasses
def lens_outline(n=64):
    """A big flat-top wayfarer's outline in lens space (u toward the lens's outer side, v up), meters,
    counter-clockwise for the left lens seen from in front: a flat top swept up at its outer corner, the sides
    sloping in toward a rounded bottom."""
    a, b = S.LENS_W / 2, S.LENS_H / 2
    pts = []
    for k in range(n):
        t = TAU * k / n
        c, s_ = math.cos(t), math.sin(t)
        e = 7.0 if s_ > 0 else 2.8                    # square shoulders on top, round below
        u = a * math.copysign(abs(c) ** (2.0 / e), c)
        v = b * math.copysign(abs(s_) ** (2.0 / e), s_)
        u *= 1.0 - 0.20 * (0.5 - 0.5 * v / b)          # narrower toward the bottom
        if v > 0:
            v += 0.16 * b * (u / a) * (v / b)            # the outer top corner swept up
        pts.append((u, v))
    return pts


def lens_point(sx, u, v, depth=0.0):
    """World rest point of the lens space point (u, v) on side sx, `depth` toward the viewer from the lenses'
    back surface."""
    x = sx * (S.LENS_X + u)
    z = S.GL_Z + v
    return Vector((x, S.glasses_back_y(x, z) - depth, z))


def _outline_normals(pts):
    n = len(pts)
    out = []
    for k in range(n):
        a, b = pts[(k - 1) % n], pts[(k + 1) % n]
        tx, ty = b[0] - a[0], b[1] - a[1]
        L = math.hypot(tx, ty)
        out.append((ty / L, -tx / L))      # outward for a counter-clockwise loop
    return out


def build_lenses(col):
    """Two thin lenses inside the frame: a front face, a back face and an edge; UV0 0..1 over each lens (u to
    screen right, v up), UV1 the lens-space position across both (x, z - GL_Z) meters."""
    bm = bmesh.new()
    uv0 = bm.loops.layers.uv.new("UV0")
    uv1 = bm.loops.layers.uv.new("UV1")
    outline = lens_outline()
    nrm = _outline_normals(outline)
    grow = 0.0025                     # the lens runs a little under the rim
    rings = 5
    for sx in (1.0, -1.0):
        for face_side, depth in ((1.0, S.LENS_T), (-1.0, 0.0)):
            centre = bm.verts.new(lens_point(sx, 0.0, 0.0, depth))
            loops = []
            for r in range(1, rings + 1):
                k = r / rings
                ring = []
                for (u, v), (nu_, nv_) in zip(outline, nrm):
                    ring.append(bm.verts.new(lens_point(sx, k * (u + nu_ * grow), k * (v + nv_ * grow), depth)))
                loops.append(ring)
            n = len(outline)

            def uvs(vs):
                out = []
                for vtx in vs:
                    co = vtx.co
                    out.append(((0.5 + (co.x - sx * S.LENS_X) / S.LENS_W), 0.5 + (co.z - S.GL_Z) / S.LENS_H,
                                co.x, co.z - S.GL_Z))
                return out

            def add(vs):
                # the front faces the viewer (-Y), the back faces the face (+Y); the right lens is mirrored
                flip = (face_side < 0) != (sx < 0)
                if flip:
                    vs = list(reversed(vs))
                f = bm.faces.new(vs)
                for loop, uv in zip(f.loops, uvs(vs)):
                    loop[uv0].uv = (uv[0], uv[1])
                    loop[uv1].uv = (uv[2], uv[3])

            for k in range(n):
                add([centre, loops[0][(k + 1) % n], loops[0][k]][::-1])
            for r in range(rings - 1):
                for k in range(n):
                    k2 = (k + 1) % n
                    add([loops[r][k], loops[r][k2], loops[r + 1][k2], loops[r + 1][k]][::-1])
            if face_side > 0:
                front_outer = loops[-1]
            else:
                back_outer = loops[-1]
        for k in range(len(outline)):
            k2 = (k + 1) % len(outline)
            quad = [front_outer[k], front_outer[k2], back_outer[k2], back_outer[k]]
            if sx < 0:
                quad = list(reversed(quad))
            f = bm.faces.new(quad)
            for loop in f.loops:
                co = loop.vert.co
                loop[uv0].uv = (0.5 + (co.x - sx * S.LENS_X) / S.LENS_W, 0.5 + (co.z - S.GL_Z) / S.LENS_H)
                loop[uv1].uv = (co.x, co.z - S.GL_Z)
    bm.normal_update()
    ob = _new_object("melow_glasses_lens", bm, col)
    _add_materials(ob, ["M_glasses_lens"])
    me = ob.data
    # front faces toward the viewer
    ys = [p.normal.y for p in me.polygons]
    return ob


def _rim_width(v):
    b = S.LENS_H / 2
    t = min(1.0, max(0.0, (v / b + 0.15) / 0.75))
    t = t * t * (3 - 2 * t)
    return S.RIM_W_BOT + (S.RIM_W_TOP - S.RIM_W_BOT) * t


def _rim_front(v):
    """How far the frame's front is in front of the lenses' back at lens height v: the brow bar deeper."""
    b = S.LENS_H / 2
    t = min(1.0, max(0.0, (v / b + 0.3) / 0.9))
    t = t * t * (3 - 2 * t)
    return S.RIM_FRONT[1] + (S.RIM_FRONT[0] - S.RIM_FRONT[1]) * t


def _spow(x, e):
    return math.copysign(abs(x) ** e, x)


def frame_profile(n=20):
    """The frame's section, (across, depth) in 0..1 (across from the lens out, depth from the back toward the
    viewer), a closed loop: a flat back with tight corners, a rounded outer edge, a full round bevel from the front
    down to the lens (it catches the light round each lens and shades into it)."""
    out = []
    for k in range(n):
        t = TAU * (k + 0.5) / n
        c, s_ = math.cos(t), math.sin(t)
        if s_ < 0:
            e = 0.32                           # the back: flat, against nothing
        elif c > 0:
            e = 0.62                           # the outer front edge: rounded
        else:
            e = 1.0                            # the inner front: a round bevel to the lens
        out.append((0.5 + 0.5 * _spow(c, e), 0.5 + 0.5 * _spow(s_, e)))
    return out


def _sweep(bm, uvl, rings, closed, uv_v=None):
    """Quads between consecutive rings (each ring a closed loop of verts); closed: the last ring joins the first."""
    n = len(rings)
    m = len(rings[0])
    for k in range(n if closed else n - 1):
        k2 = (k + 1) % n
        for q in range(m):
            q2 = (q + 1) % m
            f = bm.faces.new([rings[k][q], rings[k2][q], rings[k2][q2], rings[k][q2]])
            for loop, (kk, qq) in zip(f.loops, [(k, q), (k + 1, q), (k + 1, q + 1), (k, q + 1)]):
                loop[uvl].uv = tile_uv("spare", kk / n, qq / m)


def _corner(outline):
    """The outline's outer top corner (index)."""
    return max(range(len(outline)), key=lambda i: outline[i][0] + 0.6 * outline[i][1])


def hinge_point(sx, outline=None):
    """Where the temple hinges on the frame's back, behind its outer top corner (world, the glasses at rest)."""
    outline = outline or lens_outline(72)
    nrm = _outline_normals(outline)
    k = _corner(outline)
    (u, v), (nu, nv) = outline[k], nrm[k]
    w = _rim_width(v)
    p = lens_point(sx, u + nu * 0.75 * w, v + nv * 0.75 * w - 0.45 * w, -S.RIM_BACK + 0.002)
    return p + Vector((sx * 0.004, 0.0, 0.0))


def rims_fwd(pts, clear=0.0035):
    """How far forward the lowered glasses must slide for these points (the rims') to stay `clear` off the rind,
    lowered any way and cocked up to S.GLASSES_TILT_MAX (as build_melow.glasses_clearance finds it for the whole
    frame): the slide the temples are shaped round."""
    pts = np.asarray(pts, dtype=float)
    for k in range(0, 121):
        fwd = 0.0005 * k
        if all(float(S.body_sdf(S.glasses_lowered(pts, dd, fwd, tl)).min()) >= clear
               for dd in (0.0, 0.25, 0.5, 0.75, 1.0) for tl in (-S.GLASSES_TILT_MAX, 0.0, S.GLASSES_TILT_MAX)):
            return fwd
    raise RuntimeError("the lowered rims cannot clear the rind")


def temple_radii(m):
    """A temple's half height at m samples from its hinge to its tip: tapering to S.TEMPLE_TIP of it."""
    return [0.5 * S.TEMPLE_H * (1.0 - (1.0 - S.TEMPLE_TIP) * (i / (m - 1)) ** 1.2) for i in range(m)]


def temple_path(sx, fwd, n=12):
    """The temple's centreline on side sx: from inside the frame's outer top corner back through its hinge, then
    in one easy curve round the melon's side, as near the rind as it can be (TEMPLE_GAP, and as far off as it needs
    to be that the glasses pushed up, lowered all the way (sliding `fwd` forward) and cocked never put it in the
    rind), dropping a little toward its end, which stops well short of the melon's outline seen from the front."""
    outline = lens_outline(72)
    nrm = _outline_normals(outline)
    k = _corner(outline)
    (u, v), (nu, nv) = outline[k], nrm[k]
    w = _rim_width(v)
    inside = lens_point(sx, u + nu * 0.3 * w, v + nv * 0.3 * w - 0.35 * w, 0.3 * _rim_front(v))
    H = hinge_point(sx, outline)
    phi0 = math.degrees(math.atan2(abs(H.x), -H.y))
    phi1, drop = S.TEMPLE_END
    radii = temple_radii(n + 1)
    downs = np.linspace(-0.5, 1.0, 13)
    tilts = (-S.GLASSES_TILT_MAX, 0.0, S.GLASSES_TILT_MAX)

    C, R = np.array(S.BODY_C), np.array(S.BODY_R)

    def foot(s_, g):
        """The point under the centreline at s_ (round from the hinge) on the melon's smooth shell (its ribs
        left out: they would put kinks in the temple), the centreline g off it at the height the temple drops to
        there; and the shell's normal."""
        th = math.radians(phi0 + (phi1 - phi0) * s_)
        d = np.array([sx * math.sin(th), -math.cos(th), 0.0])
        zt = H.z + drop * s_ * s_
        z = zt
        for _ in range(6):
            t = math.sqrt(max(1.0 - ((z - C[2]) / R[2]) ** 2, 0.0)) / math.hypot(d[0] / R[0], d[1] / R[1])
            q = np.array([d[0] * t, d[1] * t, z])
            nn = (q - C) / (R * R)
            nn = nn / np.linalg.norm(nn)
            z += zt - (q[2] + nn[2] * g)
        return q, nn

    gh = float(S.body_sdf(np.array([tuple(H)]))[0])
    need = []
    for j in range(n + 1):
        s_ = j / n
        g = radii[j] + S.TEMPLE_GAP
        while g < 0.08:
            q, nn = foot(s_, g)
            p = (q + nn * g)[None]
            if all(float(S.body_sdf(S.glasses_lowered(p, dd, fwd, tl))[0]) >= radii[j] + S.TEMPLE_GAP
                   for dd in downs for tl in tilts):
                break
            g += 0.0005
        need.append(g)
    # one easy curve: the standoff a parabola from the hinge's own, the lowest over what the rind needs
    best = None
    for c1 in np.arange(-0.04, 0.0401, 0.0005):
        for c2 in np.arange(-0.04, 0.0401, 0.0005):
            g = [gh + c1 * (j / n) + c2 * (j / n) ** 2 for j in range(n + 1)]
            if all(g[j] >= need[j] for j in range(1, n + 1)):
                area = sum(g)
                if best is None or area < best[0]:
                    best = (area, g)
    gaps = best[1]
    path = [H]
    for j in range(1, n + 1):
        q, nn = foot(j / n, gaps[j])
        path.append(Vector(tuple(q + nn * gaps[j])))
    # into the frame's corner on the line the temple leaves the hinge on (no hump, no elbow at the hinge)
    out = (path[1] - H).normalized()
    inside = H - (0.6 * out + 0.4 * (H - inside).normalized()).normalized() * 0.018
    return [inside] + path


def build_frame(col):
    """The frame in relief: a rim round each lens (flat at the back, rounded at its outer edge, a round bevel from
    its front down to the lens; a deep brow bar on top, thinner below), a saddle bridge between the brow bars, a
    hinge behind each outer top corner and short temples round the melon's sides. UV0 (along, round) per part;
    COLOR_0 sets each part apart."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    outline = lens_outline(72)
    nrm = _outline_normals(outline)
    prof = frame_profile()
    part = []          # per vertex: 0 the rims, 0.5 the bridge, 1 the hinges and temples
    for sx in (1.0, -1.0):
        rings = []
        for (u, v), (nu_, nv_) in zip(outline, nrm):
            w = _rim_width(v)
            front = _rim_front(v)
            ring = []
            for a, b in prof:
                du = -0.0015 + a * (w + 0.0015)
                dd = -S.RIM_BACK + b * (S.RIM_BACK + front)
                ring.append(bm.verts.new(lens_point(sx, u + nu_ * du, v + nv_ * du, dd)))
                part.append(0.0)
            rings.append(ring)
        _sweep(bm, uvl, rings, True)
    # the bridge: a saddle between the brow bars' inner ends, the rims' section on its side (its bevel below)
    inner = min(range(len(outline)), key=lambda i: outline[i][0] - 0.4 * outline[i][1])
    ui, vi = outline[inner]
    xa = S.LENS_X + ui + 0.012
    rings = []
    for k in range(13):
        t = -1.0 + 2.0 * k / 12
        x = t * xa
        zc = S.BRIDGE[2] + 0.004 * (1.0 - t * t)
        ring = []
        for a, b in prof:
            z = zc - 0.5 * S.BRIDGE_W + a * S.BRIDGE_W
            dd = -0.7 * S.RIM_BACK + b * (0.7 * S.RIM_BACK + 0.95 * S.RIM_FRONT[0])
            ring.append(bm.verts.new(Vector((x, S.glasses_back_y(x, z) - dd, z))))
            part.append(0.5)
        rings.append(ring)
    _sweep(bm, uvl, rings, False)
    fwd = rims_fwd([tuple(v.co) for v in bm.verts])
    for sx in (1.0, -1.0):
        # the hinge: a little barrel behind the end piece
        H = hinge_point(sx, outline)
        n0 = len(bm.verts)
        _tube(bm, uvl, [H + Vector((0.0, 0.0, dz)) for dz in (-0.0016, 0.0, 0.0016)], [0.0042] * 3, "spare",
              up_hint=(0.0, -1.0, 0.0), segs=12)
        # the temple, a thin rod a little fuller at the end piece, its tip rounded
        sm = _spline([tuple(p) for p in temple_path(sx, fwd)], 3)
        _tube(bm, uvl, sm, temple_radii(len(sm)), "spare", up_hint=(0.0, 0.0, 1.0), segs=12,
              squash=S.TEMPLE_T / S.TEMPLE_H)
        part.extend([1.0] * (len(bm.verts) - n0))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bm.normal_update()
    ob = _new_object("melow_glasses_frame", bm, col)
    _add_materials(ob, ["M_glasses_frame"])
    ANALYTIC["melow_glasses_frame"] = {"part": np.array(part)}
    return ob


# ---------------------------------------------------------------- arms and hands
def arm_centres(sx, step=0.010):
    """The rest arm's centreline from inside the shoulder to the wrist, and its radius there."""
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
    ob = _new_object("melow_arms", bm, col)
    _add_materials(ob, ["M_feet"])
    ANALYTIC["melow_arms"] = {"info": np.array(info)}
    return ob


def build_hands(col):
    """Each hand: a rounded palm (a mitten) and four fingers (thumb, index, middle, pinky), each its own bone."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    info = []     # per vertex: (side, part) part 0 the palm, 1..4 the fingers in FINGER_NAMES order
    for sx in (1.0, -1.0):
        F = S.hand_frame(sx)
        c = Vector(S.palm_centre(sx))
        n0 = len(bm.verts)
        nf0 = len(bm.faces)
        # the palm: radii in the hand frame (x the back, y across, z along); the frame's columns map them
        R = Matrix((F.col[0], F.col[1], F.col[2])).transposed()
        _ellipsoid(bm, uvl, c, S.PALM_R, R, _lat_rings(11), 22)
        bm.verts.ensure_lookup_table()
        bm.faces.ensure_lookup_table()
        for vtx in bm.verts[n0:]:
            loc = R.transposed() @ (vtx.co - c)
            # flatter palm side, fuller back
            if loc.x < 0:
                vtx.co = c + R @ Vector((loc.x * 0.8, loc.y, loc.z))
            info.append((sx, 0))
        for f in bm.faces[nf0:]:
            for loop in f.loops:
                u, v = loop[uvl].uv
                loop[uvl].uv = tile_uv("hand", u * 0.5, v)
        for k, name in enumerate(S.FINGER_NAMES):
            base, tip = (Vector(p) for p in S.finger_base_tip(sx, name))
            r = S.FINGERS[name][3]
            d = (tip - base).normalized()
            start = base - d * 0.007
            cs = [start + (tip - start) * (j / 4.0) for j in range(5)]
            rr = [r * (1.0 - 0.12 * j / 4.0) for j in range(5)]
            n0 = len(bm.verts)
            _tube(bm, uvl, cs, rr, "hand", up_hint=tuple(F.col[0]), segs=10, v_range=(0.0, 1.0))
            for _ in range(len(bm.verts) - n0):
                info.append((sx, k + 1))
    bm.normal_update()
    ob = _new_object("melow_hands", bm, col)
    _add_materials(ob, ["M_feet"])
    ANALYTIC["melow_hands"] = {"info": np.array(info)}
    return ob


# ---------------------------------------------------------------- legs and feet
def build_legs(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    info = []
    for sx in (1.0, -1.0):
        hip = Vector((sx * S.HIP[0], S.HIP[1], S.HIP[2] + 0.03))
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
            # a little shoe: the toe rounder and higher, the heel lower, the sole flat
            yn = (vtx.co.y - c.y) / S.FOOT_R[1]
            if yn < 0:
                vtx.co.z += 0.008 * yn * yn * (vtx.co.z - c.z + S.FOOT_R[2]) / (2 * S.FOOT_R[2])
            if vtx.co.z < S.FOOT_SOLE_Z:
                vtx.co.z = S.FOOT_SOLE_Z
            info.append((sx, 1))
        for f in bm.faces[nf0:]:
            for loop in f.loops:
                u, v = loop[uvl].uv
                loop[uvl].uv = tile_uv("foot", u, v)
    bm.normal_update()
    ob = _new_object("melow_legs", bm, col)
    _add_materials(ob, ["M_feet"])
    ANALYTIC["melow_legs"] = {"info": np.array(info)}
    return ob


# ---------------------------------------------------------------- the juice box
def build_juice(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    c = Vector(S.JUICE_REST)
    hx, hy, hz = (v / 2 for v in S.JUICE_SIZE)
    res = bmesh.ops.create_cube(bm, size=1.0)
    for vtx in res["verts"]:
        vtx.co = Vector((vtx.co.x * 2 * hx, vtx.co.y * 2 * hy, vtx.co.z * 2 * hz))
    bmesh.ops.bevel(bm, geom=list(bm.verts) + list(bm.edges), offset=0.004, segments=2, affect="EDGES",
                    profile=0.5)
    for vtx in bm.verts:
        vtx.co = c + vtx.co
    n_box = len(bm.verts)
    # the straw: up from a corner of the top, bent toward the viewer
    pts = [c + Vector((0.0, 0.0, hz)) + Vector(p) for p in S.JUICE_STRAW]
    _tube(bm, uvl, _spline([tuple(p) for p in pts], 3), [S.STRAW_R] * 10, "spare", segs=8)
    for f in bm.faces:
        for loop in f.loops:
            loop[uvl].uv = tile_uv("spare", 0.75, 0.25)
    bm.normal_update()
    ob = _new_object("melow_juice", bm, col)
    _add_materials(ob, ["M_prop"])
    ANALYTIC["melow_juice"] = {"n_box": n_box}
    return ob


def build_all():
    scene = bpy.context.scene
    col = bpy.data.collections.new("melow")
    scene.collection.children.link(col)
    ensure_materials()
    body = build_body(col)
    parts = {"melow_body": body}
    eyes = build_eyes(col, body)
    parts["melow_eye_L"] = eyes["L"]
    parts["melow_eye_R"] = eyes["R"]
    parts["melow_brows"] = build_brows(col)
    parts["melow_stem"] = build_stem(col)
    parts["melow_leaf"] = build_leaf(col)
    parts["melow_glasses_frame"] = build_frame(col)
    parts["melow_glasses_lens"] = build_lenses(col)
    parts["melow_arms"] = build_arms(col)
    parts["melow_hands"] = build_hands(col)
    parts["melow_legs"] = build_legs(col)
    parts["melow_juice"] = build_juice(col)
    return col, parts
