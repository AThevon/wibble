"""Melow's toys (docs/melow.md, "Toys"): a little woven beach tray with three juice boxes it drinks (the jelly's
dish and berries), and a beach ball it rolls and plays with (the jelly's marble). No rig.

Built as the jelly's props are, deterministic. Each juice box is one mesh (its straw included) the toy shader
paints by height: the carton, its label band and the straw; each box a flavour of its own (the renderer's).
The beach ball is one sphere the shader paints by its own longitude and latitude: six gores round a white cap
at each pole, so they turn with it as it rolls. The materials' colours here only stand in for the previews.
"""

import math

import bmesh
from mathutils import Matrix

import creature_props as P
import jelly_props as JP
import melow_spec as S

TAU = 2 * math.pi

MATERIALS = {
    "M_tray": ("#D9B77E", "a little woven beach tray, sun-bleached rattan, matte"),
    "M_juice": ("#FF8A3D", "a juice box: its carton (a flavour each), a pale label band, a bent pink straw"),
    "M_beachball": ("#F2F2EE", "a beach ball: six gores (red, white, yellow, white, blue, white), white caps"),
}

# a juice box: its carton, centred on its node; the straw out of its top, bent toward the viewer's right
BOX_W = 0.024
BOX_D = 0.016
BOX_H = 0.032
STRAW_R = 0.0018


def _mat(name):
    hexc, role = MATERIALS[name]
    return P.mat(name, hexc, role, S.hex_lin)


def tray_mesh(name, seg=48):
    """A shallow round tray: a flat floor at DISH_TOP and a low rounded rim round it, a soft bevel underneath."""
    r_in, r_out = 0.084, 0.096
    rings = [(r_out * 0.92, 0.0), (r_out, 0.004), (r_out, P.DISH_TOP + 0.004), (r_out - 0.004, P.DISH_TOP + 0.008),
             (r_in + 0.002, P.DISH_TOP + 0.007), (r_in, P.DISH_TOP)]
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


def juice_mesh(name, lean=0.0):
    """One juice box centred on its origin (its bottom BOX_H / 2 down), its straw out of the top: a carton with
    softly bevelled edges, then the straw's tube, bent over at its top. `lean` turns the straw's bend."""
    bm = bmesh.new()
    res = bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=(BOX_W, BOX_D, BOX_H), verts=res["verts"])
    bmesh.ops.bevel(bm, geom=bm.verts[:] + bm.edges[:], offset=0.0022, segments=2, affect="EDGES")
    # the top's ridge: a carton's sealed fold, a little higher across its width
    for v in bm.verts:
        if v.co.z > BOX_H / 2 - 0.001 and abs(v.co.y) < BOX_D * 0.2:
            v.co.z += 0.0012
    uvl = bm.loops.layers.uv.new("UV0")
    for f in bm.faces:
        for loop in f.loops:
            loop[uvl].uv = (loop.vert.co.x / BOX_W + 0.5, loop.vert.co.z / BOX_H + 0.5)
    me_box = bpy_mesh(name + "_box", bm)
    # the straw: up from near a corner of the top, then bent over
    x0, y0 = BOX_W * 0.22, -BOX_D * 0.1
    top = BOX_H / 2
    pts = [(x0, y0, top - 0.004), (x0, y0, top + 0.010), (x0, y0, top + 0.017)]
    for k in range(1, 5):
        a = (k / 4.0) * math.radians(65.0)
        pts.append((x0 + 0.006 * math.sin(a) * math.cos(lean), y0 - 0.006 * math.sin(a) * math.sin(lean),
                    top + 0.017 + 0.006 * math.sin(a) * 0.6 + 0.004 * (1 - math.cos(a))))
    me_straw = P.tube(name + "_straw", pts, STRAW_R, sides=8)
    # one mesh: the box and its straw
    out = bmesh.new()
    out.from_mesh(me_box)
    out.from_mesh(me_straw)
    bmesh.ops.recalc_face_normals(out, faces=out.faces[:])
    me = bpy_mesh(name, out)
    import bpy
    bpy.data.meshes.remove(me_box)
    bpy.data.meshes.remove(me_straw)
    return me


def bpy_mesh(name, bm):
    import bpy
    me = bpy.data.meshes.new(name)
    bm.normal_update()
    bm.to_mesh(me)
    bm.free()
    return me


def build_juice(col):
    saucer = P.obj("prop_dish_saucer", tray_mesh("prop_dish_saucer"), col, [_mat("M_tray")])
    obs = [saucer]
    turns = (0.35, -0.25, 0.9)
    spins = (0.30, -0.45, 0.10)
    for k in range(3):
        name = "prop_bite_%d" % k
        me = juice_mesh(name, lean=turns[k])
        # turned on the tray in the mesh itself: the renderer keeps a bite's place, not its turn
        me.transform(Matrix.Rotation(spins[k], 4, "Z"))
        ob = P.obj(name, me, col, [_mat("M_juice")], smooth=False)
        x, y, _ = P.bite_spot(k)
        ob.location = (x, y, P.DISH_TOP + BOX_H / 2.0)
        obs.append(ob)
    return obs


def build_beach_ball(col):
    me = JP._sphere_mesh("prop_beachball", 0.040, 48, 24)
    ob = P.obj("prop_beachball", me, col, [_mat("M_beachball")])
    ob.location = (0.0, 0.0, P.BALL_Z)
    return [ob]


def build_all(scene):
    out = {}
    out["prop_beachball"] = build_beach_ball(P.collection(scene, "prop_beachball"))
    out["prop_juice"] = build_juice(P.collection(scene, "prop_juice"))
    return out
