"""Caillou's toys (docs/caillou.md, "Toys"): a little slate with three crystal shards it eats (the jelly's dish
and berries), and a river pebble it rolls and juggles (the jelly's marble). No rig.

Built as the jelly's props are, deterministic; their colours come from its variant at runtime (the toy
shader: the slate and the pebble its stone's tones, the shards its crystal and their light), so the
materials' colours here only stand in for the previews.
"""

import math

import bmesh
import bpy

import caillou_spec as S
import creature_props as P
import jelly_props as JP

TAU = 2 * math.pi

MATERIALS = {
    "M_slate": ("#6F665F", "a flat slate, the stone's speckle colour, matte"),
    "M_shard": ("#9A6AD8", "a crystal shard, the variant's crystal, its light inside"),
    "M_pebble": ("#8C847D", "a smooth river pebble, the stone's tones, a pale quartz band round it"),
}


def _mat(name):
    hexc, role = MATERIALS[name]
    return P.mat(name, hexc, role, S.hex_lin)


def slate_mesh(name):
    """An irregular flat slab: a wobbly outline, flat top at DISH_TOP, a soft chamfered edge."""
    n = 40
    def radius(a):
        return 0.098 * (1.0 + 0.07 * math.sin(3 * a + 0.4) + 0.045 * math.cos(5 * a + 1.1)
                        + 0.025 * math.sin(7 * a + 2.0))
    rings = [(0.93, 0.0), (1.0, 0.004), (1.0, P.DISH_TOP - 0.004), (0.95, P.DISH_TOP)]
    verts = []
    for scale, z in rings:
        for k in range(n):
            a = TAU * k / n
            r = radius(a) * scale
            verts.append((r * math.cos(a), r * math.sin(a), z))
    faces = P.grid_faces(len(rings), n, closed=True)
    uvs = P.grid_uvs(len(rings), n, closed=True)
    bottom, top = len(verts), len(verts) + 1
    verts += [(0.0, 0.0, 0.0), (0.0, 0.0, P.DISH_TOP)]
    last = (len(rings) - 1) * n
    for k in range(n):
        k2 = (k + 1) % n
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


def shard_mesh(name, height=0.040, radius=0.0115, lean=(0.0, 0.0), twist=0.0):
    """A little quartz point: a hexagonal prism capped by a six-faced point, centred on its origin, flat-shaded
    (each facet its own normal)."""
    body = height * 0.58
    verts = []
    for z in (-height / 2.0, -height / 2.0 + body):
        for k in range(6):
            a = TAU * k / 6.0 + twist
            # a little irregular, as a real point is
            r = radius * (1.0 + 0.12 * math.sin(3.0 * a + 0.7))
            verts.append((r * math.cos(a) + lean[0] * (z + height / 2.0),
                          r * math.sin(a) + lean[1] * (z + height / 2.0), z))
    tip = len(verts)
    verts.append((lean[0] * height, lean[1] * height, height / 2.0))
    base = len(verts)
    verts.append((0.0, 0.0, -height / 2.0))
    faces, uvs = [], []
    for k in range(6):
        k2 = (k + 1) % 6
        faces.append((k, k2, 6 + k2, 6 + k))
        uvs.append([(k / 6.0, 0.0), ((k + 1) / 6.0, 0.0), ((k + 1) / 6.0, 0.6), (k / 6.0, 0.6)])
        faces.append((6 + k, 6 + k2, tip))
        uvs.append([(k / 6.0, 0.6), ((k + 1) / 6.0, 0.6), ((k + 0.5) / 6.0, 1.0)])
        faces.append((base, k2, k))
        uvs.append([(0.5, 0.0)] * 3)
    me = P.mesh_from(name, verts, faces, uvs)
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bm.to_mesh(me)
    bm.free()
    return me


def build_crystals(col):
    saucer = P.obj("prop_dish_saucer", slate_mesh("prop_dish_saucer"), col, [_mat("M_slate")])
    obs = [saucer]
    # big enough to read in its mitten on the desktop (it holds one up to its mouth, up to the light)
    shapes = [dict(height=0.058, radius=0.0158, lean=(0.10, -0.05), twist=0.2),
              dict(height=0.053, radius=0.0172, lean=(-0.12, 0.04), twist=0.9),
              dict(height=0.057, radius=0.0152, lean=(0.04, 0.12), twist=0.5)]
    for k, shape in enumerate(shapes):
        name = "prop_bite_%d" % k
        ob = P.obj(name, shard_mesh(name, **shape), col, [_mat("M_shard")], smooth=False)
        # its bottom on the slate: centred half its height over the top
        x, y, _ = P.bite_spot(k)
        ob.location = (x, y, P.DISH_TOP + shape["height"] / 2.0)
        obs.append(ob)
    return obs


def build_pebble(col):
    me = JP._sphere_mesh("prop_pebble", 0.040, 40, 20)
    # a river pebble: a little longer than wide, a touch flattened, never quite round
    for v in me.vertices:
        x, y, z = v.co
        bump = 1.0 + 0.035 * math.sin(3.0 * x / 0.04 + 0.5) * math.cos(2.0 * y / 0.04)
        v.co = (x * 1.08 * bump, y * 0.96 * bump, z * 0.90 * bump)
    ob = P.obj("prop_pebble", me, col, [_mat("M_pebble")])
    ob.location = (0.0, 0.0, P.BALL_Z)
    return [ob]


def build_all(scene):
    out = {}
    out["prop_crystals"] = build_crystals(P.collection(scene, "prop_crystals"))
    out["prop_pebble"] = build_pebble(P.collection(scene, "prop_pebble"))
    return out
