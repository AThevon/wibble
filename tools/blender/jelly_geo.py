"""Jelly geometry: analytic ring body and the separate parts (docs/creature.md)."""

import math

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector
from mathutils.bvhtree import BVHTree

import jelly_spec as S

TAU = 2.0 * math.pi

# analytic per-vertex data kept in Python (custom properties would leak into the GLB as extras)
ANALYTIC = {}


# ---------------------------------------------------------------- contour
def _catmull_rom_closed(pts, samples=240, alpha=0.5):
    """Centripetal Catmull-Rom through a closed list of 2D points."""
    pts = [np.array(p, dtype=float) for p in pts]
    n = len(pts)
    out = []
    for i in range(n):
        p0, p1, p2, p3 = pts[(i - 1) % n], pts[i], pts[(i + 1) % n], pts[(i + 2) % n]

        def tj(ti, a, b):
            return ti + max(np.linalg.norm(b - a), 1e-9) ** alpha

        t0 = 0.0
        t1 = tj(t0, p0, p1)
        t2 = tj(t1, p1, p2)
        t3 = tj(t2, p2, p3)
        for k in range(samples):
            t = t1 + (t2 - t1) * k / samples
            a1 = (t1 - t) / (t1 - t0) * p0 + (t - t0) / (t1 - t0) * p1
            a2 = (t2 - t) / (t2 - t1) * p1 + (t - t1) / (t2 - t1) * p2
            a3 = (t3 - t) / (t3 - t2) * p2 + (t - t2) / (t3 - t2) * p3
            b1 = (t2 - t) / (t2 - t0) * a1 + (t - t0) / (t2 - t0) * a2
            b2 = (t3 - t) / (t3 - t1) * a2 + (t - t1) / (t3 - t1) * a3
            out.append((t2 - t) / (t2 - t1) * b1 + (t - t1) / (t2 - t1) * b2)
    return np.array(out)


def contour_points():
    right = list(S.CONTOUR_RIGHT)
    left = [(-x, z) for (x, z) in reversed(right[1:-1])]
    return right + left


class Contour:
    """r_out(u): distance from C to the outer contour along d(u)."""

    def __init__(self):
        poly = _catmull_rom_closed(contour_points())
        cx, cz = S.C[0], S.C[2]
        ang = np.arctan2(poly[:, 1] - cz, poly[:, 0] - cx)
        rad = np.hypot(poly[:, 0] - cx, poly[:, 1] - cz)
        order = np.argsort(ang)
        ang, rad = ang[order], rad[order]
        if np.any(np.diff(ang) <= 0):
            # duplicates only; star-shaped check below
            keep = np.concatenate([[True], np.diff(ang) > 1e-12])
            ang, rad = ang[keep], rad[keep]
        # star-shaped check: the polyline must sweep the angle monotonically
        unsorted = np.unwrap(np.arctan2(poly[:, 1] - cz, poly[:, 0] - cx))
        d = np.diff(unsorted)
        assert np.all(d < 0) or np.all(d > 0), "contour is not star-shaped around C"
        self.ang = np.concatenate([ang - TAU, ang, ang + TAU])
        self.rad = np.concatenate([rad, rad, rad])
        self.poly = poly

    def r_out(self, u):
        u = np.mod(np.asarray(u, dtype=float) + math.pi, TAU) - math.pi
        return np.interp(u, self.ang, self.rad)


CONTOUR = None


def contour():
    global CONTOUR
    if CONTOUR is None:
        CONTOUR = Contour()
    return CONTOUR


def _spow(x, e):
    return np.sign(x) * np.abs(x) ** e


def ring_eval(u, v):
    """Analytic ring. Returns x, y, z, s (radial distance from C), b (half depth)."""
    u = np.asarray(u, dtype=float)
    v = np.asarray(v, dtype=float)
    ro = contour().r_out(u)
    sm = 0.5 * (S.R_IN + ro)
    a = 0.5 * (ro - S.R_IN)
    b = 0.16 + 0.02 * np.sin(u)
    e = 2.0 / S.SQUIRCLE_N
    s = sm + a * _spow(np.cos(v), e)
    y = b * _spow(np.sin(v), e)
    x = S.C[0] + s * np.cos(u)
    z = S.C[2] + s * np.sin(u)
    return x, y, z, s, b, ro


def uv_to_angles(U, V):
    """UV0 to analytic (u, v). Seams: u at 270 deg (belly bottom), v on the back."""
    return S.U_SEAM + TAU * np.asarray(U), S.V_SEAM + TAU * np.asarray(V)


# ---------------------------------------------------------------- helpers
def _new_object(name, bm, collection):
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    for p in me.polygons:
        p.use_smooth = True
    ob = bpy.data.objects.new(name, me)
    collection.objects.link(ob)
    return ob


def _ellipsoid(bm, uv_layer, center, radii, rot, z_rings, segments, mat_fn=None):
    """Lat-long ellipsoid with explicit ring heights (normalized -1..1 along local z).

    Local frame: x, y, z radii; rot maps local to world. UV0 = (angle, (z+1)/2).
    Returns the list of (local_z_normalized) per created vertex for later use.
    """
    center = Vector(center)
    rings = []
    zs = sorted(z_rings)
    bottom = bm.verts.new(center + rot @ Vector((0, 0, -radii[2])))
    top = bm.verts.new(center + rot @ Vector((0, 0, radii[2])))
    for zn in zs:
        r = math.sqrt(max(0.0, 1 - zn * zn))
        ring = []
        for k in range(segments):
            a = TAU * k / segments
            p = Vector((radii[0] * r * math.cos(a), radii[1] * r * math.sin(a), radii[2] * zn))
            ring.append(bm.verts.new(center + rot @ p))
        rings.append(ring)
    faces = []

    def uvk(k, zn):
        return (k / segments, 0.5 * (zn + 1.0))

    # bottom cap
    for k in range(segments):
        k2 = (k + 1) % segments
        f = bm.faces.new((bottom, rings[0][k2], rings[0][k]))
        uvs = [((k + 0.5) / segments, 0.0), uvk(k + 1, zs[0]), uvk(k, zs[0])]
        faces.append((f, uvs, -1.0))
    for i in range(len(rings) - 1):
        for k in range(segments):
            k2 = (k + 1) % segments
            f = bm.faces.new((rings[i][k], rings[i][k2], rings[i + 1][k2], rings[i + 1][k]))
            uvs = [uvk(k, zs[i]), uvk(k + 1, zs[i]), uvk(k + 1, zs[i + 1]), uvk(k, zs[i + 1])]
            faces.append((f, uvs, 0.5 * (zs[i] + zs[i + 1])))
    for k in range(segments):
        k2 = (k + 1) % segments
        f = bm.faces.new((rings[-1][k], rings[-1][k2], top))
        uvs = [uvk(k, zs[-1]), uvk(k + 1, zs[-1]), ((k + 0.5) / segments, 1.0)]
        faces.append((f, uvs, 1.0))
    for f, uvs, zmid in faces:
        for loop, uv in zip(f.loops, uvs):
            loop[uv_layer].uv = uv
        if mat_fn is not None:
            f.material_index = mat_fn(zmid)
    return faces


def _lat_rings(n):
    """n ring heights from uniform latitudes (like a UV sphere with n+1 segments)."""
    return [-math.cos(math.pi * (i + 1) / (n + 1)) for i in range(n)]


def _add_materials(ob, names):
    for n in names:
        ob.data.materials.append(bpy.data.materials[n])


def ensure_materials():
    for name in S.MATERIALS:
        if name not in bpy.data.materials:
            bpy.data.materials.new(name)
    slot_of = {"M_body": "body", "M_feet": "feet", "M_eye_L": "iris_left",
               "M_eye_R": "iris_right", "M_antenna_stem": "body",
               "M_antenna_loop": "loop", "M_film": None}
    rough = {"M_body": 0.5, "M_feet": 0.45, "M_eye_L": 0.3, "M_eye_R": 0.3, "M_antenna_stem": 0.5,
             "M_antenna_loop": 0.35, "M_film": 0.05}
    for name, slot in slot_of.items():
        m = bpy.data.materials[name]
        col = S.hex_lin(S.PALETTE[slot][1]) if slot else S.hex_lin(S.FIXED_COLORS["film_base"], 0.3)
        m.diffuse_color = col
        m["wibble_palette_slot"] = slot or "film"
        # plain glTF values (the Metal shaders own the look): palette base colour, no culling
        # issues on the closed meshes, the film blended and double-sided
        m.use_nodes = True
        bsdf = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        bsdf.inputs["Base Color"].default_value = col[:3] + (1.0,)
        bsdf.inputs["Roughness"].default_value = rough[name]
        bsdf.inputs["Metallic"].default_value = 0.0
        if name == "M_film":
            bsdf.inputs["Alpha"].default_value = 0.3
            m.use_backface_culling = False
            try:
                m.surface_render_method = "BLENDED"
            except Exception:
                pass
        else:
            m.use_backface_culling = True


# ---------------------------------------------------------------- body
def build_body(col):
    nu, nv = S.NU, S.NV
    ii, jj = np.meshgrid(np.arange(nu), np.arange(nv), indexing="ij")
    U = ii / nu
    V = jj / nv
    u, v = uv_to_angles(U, V)
    x, y, z, s, b, ro = ring_eval(u, v)

    bm = bmesh.new()
    uv0 = bm.loops.layers.uv.new("UV0")
    uv1 = bm.loops.layers.uv.new("UV1")
    verts = [[None] * nv for _ in range(nu)]
    for i in range(nu):
        for j in range(nv):
            verts[i][j] = bm.verts.new((float(x[i, j]), float(y[i, j]), float(z[i, j])))
    bm.verts.index_update()
    for i in range(nu):
        for j in range(nv):
            i2, j2 = (i + 1) % nu, (j + 1) % nv
            quad = [(i, j), (i, j2), (i2, j2), (i2, j)]
            f = bm.faces.new([verts[a][c] for a, c in quad])
            uvq = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            for loop, (a, c) in zip(f.loops, uvq):
                loop[uv0].uv = (a / nu, c / nv)
                co = loop.vert.co
                loop[uv1].uv = (co.x, co.z - S.MOUTH_Z)
    bm.normal_update()
    # outward check: the front vertex at u=90 deg, v=270 deg must face -Y
    i_f = int(round((0.5 * math.pi - S.U_SEAM) % TAU / TAU * nu)) % nu
    j_f = int(round((1.5 * math.pi - S.V_SEAM) % TAU / TAU * nv)) % nv
    if verts[i_f][j_f].normal.y > 0:
        bmesh.ops.reverse_faces(bm, faces=bm.faces[:], flip_multires=False)
        bm.normal_update()
    assert verts[i_f][j_f].normal.y < -0.9, "body normals not outward"
    ob = _new_object("jelly_body", bm, col)
    ob.data.uv_layers["UV0"].active_render = True
    _add_materials(ob, ["M_body"])
    # analytic per-vertex data kept for masks and weights (vertex index = i*nv + j)
    ANALYTIC["jelly_body"] = {"u": u.reshape(-1), "v": v.reshape(-1), "s": s.reshape(-1), "ro": ro.reshape(-1)}
    return ob


def body_bvh(body):
    me = body.data
    verts = [v.co.copy() for v in me.vertices]
    polys = [tuple(p.vertices) for p in me.polygons]
    return BVHTree.FromPolygons(verts, polys)


# ---------------------------------------------------------------- parts
def build_eyes(col, body):
    bvh = body_bvh(body)
    eyes = {}
    for side, sx in (("L", 1.0), ("R", -1.0)):
        x, z = sx * S.EYE_X, S.EYE_Z
        hit, normal, _, _ = bvh.ray_cast(Vector((x, -1.0, z)), Vector((0, 1, 0)))
        assert hit is not None, "eye ray missed the body"
        # smooth normal from the analytic surface: average face normals around the hit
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
        # sphere modelled along local y for depth: build with local z = height
        radii = (S.EYE_W / 2, half_d, S.EYE_H / 2)
        # _ellipsoid puts the poles on local z; reuse with the matrix mapping z->z
        _ellipsoid(bm, uvl, (0, 0, 0), radii, Matrix.Identity(3), _lat_rings(15), 32)
        # planar front projection UV0 over the lens (0..1)
        for f in bm.faces:
            for loop in f.loops:
                co = loop.vert.co
                loop[uvl].uv = (0.5 + co.x / S.EYE_W, 0.5 + co.z / S.EYE_H)
        for vtx in bm.verts:
            vtx.co = center + rot @ vtx.co
        bm.normal_update()
        ob = _new_object("jelly_eye_" + side, bm, col)
        _add_materials(ob, ["M_eye_" + side])
        ANALYTIC[ob.name] = {"center": Vector(center), "normal": Vector(n)}
        eyes[side] = ob
    return eyes


def build_feet(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    for sx in (1.0, -1.0):
        c = (sx * S.FOOT_C[0], S.FOOT_C[1], S.FOOT_C[2])
        _ellipsoid(bm, uvl, c, S.FOOT_R, Matrix.Identity(3), _lat_rings(15), 32)
    for vtx in bm.verts:
        # upper half taller so the foot sinks 0.02 m into the belly (top at z 0.105)
        dz = vtx.co.z - S.FOOT_C[2]
        if dz > 0:
            vtx.co.z = S.FOOT_C[2] + dz * S.FOOT_TOP / S.FOOT_R[2]
        if vtx.co.z < S.FOOT_SOLE_Z:
            vtx.co.z = S.FOOT_SOLE_Z
    bm.normal_update()
    ob = _new_object("jelly_feet", bm, col)
    _add_materials(ob, ["M_feet"])
    return ob


def nub_frame(sx):
    """World direction of the nub axis and its root point."""
    a = math.radians(S.NUB_DOWN_DEG)
    d = Vector((sx * math.cos(a), 0.0, -math.sin(a)))
    root = Vector((sx * S.NUB_ROOT[0], S.NUB_ROOT[1], S.NUB_ROOT[2]))
    return root, d


def build_nubs(col):
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    # ring heights: uniform latitudes plus one exact ring at 70% of the length
    tip_split = -1.0 + 2.0 * 0.70
    zs = sorted(set([round(z, 6) for z in _lat_rings(13)] + [tip_split]))
    for sx in (1.0, -1.0):
        root, d = nub_frame(sx)
        rot = Vector((0, 0, 1)).rotation_difference(d).to_matrix()
        center = root + d * S.NUB_HALF_LEN
        _ellipsoid(bm, uvl, center, (S.NUB_R, S.NUB_R, S.NUB_HALF_LEN), rot, zs, 24,
                   mat_fn=lambda zmid: 1 if zmid > tip_split else 0)
    # the nubs share M_body: pack their UV0 into a mask-free box of the atlas so the lining,
    # cheek and freckle masks never land on them (checked in jelly_masks.paint_masks)
    (u0, v0), (u1, v1) = S.NUB_UV_BOX
    uv1 = bm.loops.layers.uv.new("UV1")
    for f in bm.faces:
        for loop in f.loops:
            u, v = loop[uvl].uv
            loop[uvl].uv = (u0 + (u1 - u0) * u, v0 + (v1 - v0) * v)
            # the mouth decal of M_body reads TEXCOORD_1 in meters from the mouth: park the nubs
            # 5 m away so the shared material never draws a mouth on them
            loop[uv1].uv = S.NUB_UV1
    bm.normal_update()
    ob = _new_object("jelly_nubs", bm, col)
    _add_materials(ob, ["M_body", "M_feet"])
    return ob


def _stem_curve(n):
    """Catmull-Rom through the 4 stem points, extended 0.012 into the loop tube."""
    P = [Vector(p) for p in S.STEM_PTS]
    ext = P[-1] + (P[-1] - P[-2]).normalized() * 0.012
    pts = [P[0] + (P[0] - P[1]).normalized() * 0.0] + P + [ext]
    ctrl = [pts[0] + (pts[0] - pts[1])] + pts + [pts[-1] + (pts[-1] - pts[-2])]
    seg_pts = []
    nseg = len(pts) - 1
    for i in range(nseg):
        p0, p1, p2, p3 = ctrl[i], ctrl[i + 1], ctrl[i + 2], ctrl[i + 3]
        steps = n if i < nseg - 1 else 3
        for k in range(steps):
            t = k / steps
            t2, t3 = t * t, t * t * t
            seg_pts.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2
                                  + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    seg_pts.append(pts[-1])
    return seg_pts


def build_antenna_stem(col):
    pts = _stem_curve(8)
    sides = 12
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    # parallel transport frames
    tangents = []
    for i in range(len(pts)):
        a = pts[max(i - 1, 0)]
        b = pts[min(i + 1, len(pts) - 1)]
        tangents.append((b - a).normalized())
    nrm = Vector((1, 0, 0))
    rings = []
    length = [0.0]
    for i in range(1, len(pts)):
        length.append(length[-1] + (pts[i] - pts[i - 1]).length)
    total = length[-1]
    for i, p in enumerate(pts):
        t = tangents[i]
        nrm = (nrm - t * nrm.dot(t)).normalized()
        bin_ = t.cross(nrm)
        ring = []
        for k in range(sides):
            a = TAU * k / sides
            ring.append(bm.verts.new(p + S.STEM_RADIUS * (math.cos(a) * nrm + math.sin(a) * bin_)))
        rings.append(ring)
    for i in range(len(rings) - 1):
        for k in range(sides):
            k2 = (k + 1) % sides
            f = bm.faces.new((rings[i][k], rings[i][k2], rings[i + 1][k2], rings[i + 1][k]))
            uvs = [(k / sides, length[i] / total), ((k + 1) / sides, length[i] / total),
                   ((k + 1) / sides, length[i + 1] / total), (k / sides, length[i + 1] / total)]
            for loop, uv in zip(f.loops, uvs):
                loop[uvl].uv = uv
    for idx, flip in ((0, True), (len(rings) - 1, False)):
        cv = bm.verts.new(pts[idx])
        for k in range(sides):
            k2 = (k + 1) % sides
            tri = (cv, rings[idx][k2], rings[idx][k]) if flip else (cv, rings[idx][k], rings[idx][k2])
            f = bm.faces.new(tri)
            for loop in f.loops:
                loop[uvl].uv = (0.5, 0.0 if flip else 1.0)
    bm.normal_update()
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    ob = _new_object("jelly_antenna_stem", bm, col)
    _add_materials(ob, ["M_antenna_stem"])
    return ob


def build_antenna_loop(col):
    nmaj, nmin = 32, 12
    c = Vector(S.LOOP_C)
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    verts = []
    for i in range(nmaj):
        th = TAU * i / nmaj
        row = []
        for j in range(nmin):
            ph = TAU * j / nmin
            rr = S.LOOP_MAJOR + S.LOOP_MINOR * math.cos(ph)
            row.append(bm.verts.new(c + Vector((rr * math.cos(th), S.LOOP_MINOR * math.sin(ph),
                                                 rr * math.sin(th)))))
        verts.append(row)
    for i in range(nmaj):
        for j in range(nmin):
            i2, j2 = (i + 1) % nmaj, (j + 1) % nmin
            f = bm.faces.new((verts[i][j], verts[i2][j], verts[i2][j2], verts[i][j2]))
            uvs = [(i / nmaj, j / nmin), ((i + 1) / nmaj, j / nmin),
                   ((i + 1) / nmaj, (j + 1) / nmin), (i / nmaj, (j + 1) / nmin)]
            for loop, uv in zip(f.loops, uvs):
                loop[uvl].uv = uv
    bm.normal_update()
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    ob = _new_object("jelly_antenna_loop", bm, col)
    _add_materials(ob, ["M_antenna_loop"])
    return ob


def build_film(col):
    segs, rings = 32, 8
    cx, cz = S.C[0], S.C[2]
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    centre = bm.verts.new((cx, 0.0, cz))
    ring_v = []
    for r in range(1, rings + 1):
        rad = S.FILM_R * r / rings
        ring_v.append([bm.verts.new((cx + rad * math.cos(TAU * k / segs), 0.0,
                                     cz + rad * math.sin(TAU * k / segs))) for k in range(segs)])
    for k in range(segs):
        bm.faces.new((centre, ring_v[0][k], ring_v[0][(k + 1) % segs]))
    for r in range(rings - 1):
        for k in range(segs):
            k2 = (k + 1) % segs
            bm.faces.new((ring_v[r][k], ring_v[r + 1][k], ring_v[r + 1][k2], ring_v[r][k2]))
    bm.normal_update()
    for f in bm.faces:
        if f.normal.y > 0:
            f.normal_flip()
        for loop in f.loops:
            co = loop.vert.co
            loop[uvl].uv = (0.5 + (co.x - cx) / (2 * S.FILM_R), 0.5 + (co.z - cz) / (2 * S.FILM_R))
    bm.normal_update()
    ob = _new_object("jelly_film", bm, col)
    _add_materials(ob, ["M_film"])
    return ob


def build_all():
    scene = bpy.context.scene
    col = bpy.data.collections.new("jelly")
    scene.collection.children.link(col)
    ensure_materials()
    body = build_body(col)
    parts = {"jelly_body": body}
    eyes = build_eyes(col, body)
    parts["jelly_eye_L"] = eyes["L"]
    parts["jelly_eye_R"] = eyes["R"]
    parts["jelly_feet"] = build_feet(col)
    parts["jelly_nubs"] = build_nubs(col)
    parts["jelly_antenna_stem"] = build_antenna_stem(col)
    parts["jelly_antenna_loop"] = build_antenna_loop(col)
    parts["jelly_film"] = build_film(col)
    return col, parts
