"""Props shared helpers (docs/creature.md, "Toys"): what a kind's own toys are built with, as the jelly's are
(jelly_props.py): no rig, one collection per prop, exported with a stable triangle order.

A prop's file follows the toy it stands in for, so the renderer reads it the same way:

- a dish (eaten from, three bites): the saucer node `prop_dish_saucer` (its bottom at the origin, its top
  0.016 m up), and the three bites `prop_bite_0` .. `prop_bite_2`, each centred on its node, sitting where the
  jelly's berries do (0.032 m off the middle at 90, 210 and 330 degrees, centred 0.0367 m up);
- a ball (rolled in, chased, batted): one top node named after the prop (`prop_pebble`) centred 0.040 m up,
  about 0.08 m across, its parts parented to it.

Every material is named `M_<what>`; the toy shader shades each by that name (src/render/toys.rs).
"""

import math

import bmesh
import bpy
from mathutils import Vector

import creature_export as EX

TAU = 2 * math.pi
# where the jelly's berries sit on its dish (jelly_props.build_dish): the bites sit there too
BITE_RING = 0.032
BITE_ANGLES = (90.0, 210.0, 330.0)
BITE_Z = 0.0367
DISH_TOP = 0.016
BALL_Z = 0.040


def mat(name, hexc, role, hex_lin):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    m.diffuse_color = hex_lin(hexc)
    m["wibble_role"] = role
    m["wibble_color"] = hexc
    return m


def obj(name, me, col, mats, smooth=True):
    for p in me.polygons:
        p.use_smooth = smooth
    for m in mats:
        me.materials.append(m)
    ob = bpy.data.objects.new(name, me)
    col.objects.link(ob)
    return ob


def mesh_from(name, verts, faces, uvs=None):
    """A mesh from vertex positions and faces (vertex indices), with UV0 per face corner when given (a list of
    per-face lists of (u, v))."""
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new("UV0")
    vs = [bm.verts.new(v) for v in verts]
    for k, f in enumerate(faces):
        face = bm.faces.new([vs[i] for i in f])
        if uvs is not None:
            for loop, uv in zip(face.loops, uvs[k]):
                loop[uvl].uv = uv
    bm.normal_update()
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    return me


def grid_uvs(rows, cols, closed=False):
    """Per-face UVs of a (rows x cols) quad grid's faces, in the order grid_faces makes them."""
    out = []
    span = cols if closed else cols - 1
    for r in range(rows - 1):
        for c in range(span):
            u0, u1 = c / float(span), (c + 1) / float(span)
            v0, v1 = r / float(rows - 1), (r + 1) / float(rows - 1)
            out.append([(u0, v0), (u1, v0), (u1, v1), (u0, v1)])
    return out


def grid_faces(rows, cols, closed=False, base=0):
    faces = []
    span = cols if closed else cols - 1
    for r in range(rows - 1):
        for c in range(span):
            c2 = (c + 1) % cols
            a, b = base + r * cols + c, base + r * cols + c2
            faces.append((a, b, b + cols, a + cols))
    return faces


def bite_spot(k):
    a = math.radians(BITE_ANGLES[k])
    return (BITE_RING * math.cos(a), BITE_RING * math.sin(a), BITE_Z)


def export(out, props):
    """Each prop's objects to `<out>/<name>.glb` (no skin, no animation), then hidden."""
    paths = []
    for name, objs in props.items():
        path = EX.export_glb(out + "/" + name + ".glb", objs, active=objs[0], export_skins=False,
                             export_animations=False)
        paths.append(path)
        for ob in objs:
            ob.hide_render = True
            ob.hide_set(True)
    return paths


def collection(scene, name):
    col = bpy.data.collections.new(name)
    scene.collection.children.link(col)
    return col


def tube(name, pts, radius, sides=8):
    """A closed-ended tube along the points `pts` (a yarn's loose end), `radius` a number or one per point."""
    radii = radius if isinstance(radius, (list, tuple)) else [radius] * len(pts)
    pts = [Vector(p) for p in pts]
    verts, faces = [], []
    up = Vector((0.0, 0.0, 1.0))
    for k, p in enumerate(pts):
        t = (pts[min(k + 1, len(pts) - 1)] - pts[max(k - 1, 0)]).normalized()
        side = t.cross(up)
        if side.length < 1e-6:
            side = t.cross(Vector((1.0, 0.0, 0.0)))
        side.normalize()
        n2 = t.cross(side).normalized()
        for s in range(sides):
            a = TAU * s / sides
            verts.append(tuple(p + (side * math.cos(a) + n2 * math.sin(a)) * radii[k]))
    faces = grid_faces(len(pts), sides, closed=True)
    uvs = grid_uvs(len(pts), sides, closed=True)
    # caps
    n = len(verts)
    verts.append(tuple(pts[0]))
    verts.append(tuple(pts[-1]))
    for s in range(sides):
        s2 = (s + 1) % sides
        faces.append((n, s2, s))
        uvs.append([(0.5, 0.0)] * 3)
        last = (len(pts) - 1) * sides
        faces.append((n + 1, last + s, last + s2))
        uvs.append([(0.5, 1.0)] * 3)
    me = mesh_from(name, verts, faces, uvs)
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bm.to_mesh(me)
    bm.free()
    return me
