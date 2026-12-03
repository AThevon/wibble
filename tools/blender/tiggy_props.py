"""Tiggy's toys (docs/tiggy.md, "Toys"): a ball of yarn with its loose end and a feather, both rolled in and
batted (the jelly's marble). No rig.

Built as the jelly's props are, deterministic; their colours come from its variant at runtime (the toy
shader: the yarn in its eyes' colour, the feather its cream turning to that colour toward the tip), so the
materials' colours here only stand in for the previews.
"""

import math

import bmesh

import creature_props as P
import jelly_props as JP
import tiggy_spec as S

TAU = 2 * math.pi

MATERIALS = {
    "M_yarn": ("#7FB23A", "wool wound round and round, the variant's iris colour"),
    "M_feather": ("#FFF0D9", "a soft vane, the variant's cream turning to its iris colour toward the tip"),
    "M_quill": ("#FFF8EE", "the feather's shaft, pale and a little glossy"),
}


def _mat(name):
    hexc, role = MATERIALS[name]
    return P.mat(name, hexc, role, S.hex_lin)


def build_yarn(col):
    me = JP._sphere_mesh("prop_yarn", 0.040, 40, 20)
    yarn = _mat("M_yarn")
    ob = P.obj("prop_yarn", me, col, [yarn])
    ob.location = (0.0, 0.0, P.BALL_Z)
    # the loose end: out of its side low down, trailing on the floor and curling up at its tip
    pts = [(0.026, -0.006, -0.026), (0.040, -0.004, -0.034), (0.056, 0.000, -0.0365), (0.072, 0.006, -0.0365),
           (0.086, 0.014, -0.0355), (0.095, 0.026, -0.033), (0.096, 0.038, -0.030)]
    end = P.obj("prop_yarn_end", P.tube("prop_yarn_end", pts, 0.0032, sides=8), col, [yarn])
    end.parent = ob
    return [ob, end]


QUILL = 0.0016
# the feather is bigger than the yarn and mostly its eyes' colour: it reads at desktop size against Tiggy's cream
# muzzle and belly and against a light desktop (its play holds it up there, docs/tiggy.md, "Its play")
FEATHER_SCALE = 1.5
FEATHER_U0 = 0.6   # where its UV u (the shader's cream to eye colour, 0.5 to 0.92) starts at its base


def _quill_at(t):
    """The feather's shaft, t 0 (its base) .. 1 (its tip), in the ball's space (its centre BALL_Z up): an arch
    lying along X whose ends come down near the floor, bending a little back."""
    x = -0.066 + 0.132 * t
    s = x / 0.066
    z = 0.010 + 0.020 * (1.0 - s * s)
    y = 0.010 * math.sin(math.pi * t)
    k = FEATHER_SCALE
    return (k * x, k * y, -P.BALL_Z + k * z)


def _half_width(t, side):
    """Narrow at the base (the bare shaft), widest past the middle, a rounded tip; a split in the barbs on each
    side (side -1 or 1), at a different place, as a real feather has."""
    if t < 0.12:
        return FEATHER_SCALE * 0.0025 * t / 0.12
    k = (t - 0.12) / 0.88
    w = 0.0025 * (1.0 - k) + 0.021 * math.sin(math.pi * k ** 0.85) ** 0.5
    split = 0.38 if side < 0 else 0.62
    return FEATHER_SCALE * w * (1.0 - 0.3 * math.exp(-((k - split) / 0.025) ** 2))


def vane_mesh(name, rows=48, cols=9):
    """The vane on both sides of the shaft, tilted back toward the viewer (it would read edge on lying flat),
    a hair thick: a front sheet and a back sheet. UV0 u along it (0 base, 1 tip), v across (0.5 the shaft)."""
    across = (0.0, 0.42, 0.91)
    verts = []
    for side, off in ((0, -0.0006), (1, 0.0006)):
        for r in range(rows):
            t = r / float(rows - 1)
            q = _quill_at(t)
            for c in range(cols):
                v = c / float(cols - 1)
                a = (v - 0.5) * 2.0 * _half_width(t, 1.0 if v >= 0.5 else -1.0)
                # the barbs droop a little away from the shaft, the tip curling
                droop = -0.004 * abs(v - 0.5) * 2.0
                verts.append((q[0] + 0.004 * (abs(v - 0.5) * 2.0) * t,
                              q[1] + across[1] * a - off * across[2],
                              q[2] + across[2] * a + droop + off * across[1]))
    faces = P.grid_faces(rows, cols)
    uvs = P.grid_uvs(rows, cols)
    back = [tuple(reversed(f)) for f in P.grid_faces(rows, cols, base=rows * cols)]
    faces += back
    uvs += [list(reversed(u)) for u in P.grid_uvs(rows, cols)]
    # UVs: the grid's (u along cols, v along rows): swap so u runs along the feather
    uvs = [[(FEATHER_U0 + (1.0 - FEATHER_U0) * b, a) for a, b in face] for face in uvs]
    me = P.mesh_from(name, verts, faces, uvs)
    bm = bmesh.new()
    bm.from_mesh(me)
    bm.normal_update()
    bm.to_mesh(me)
    bm.free()
    return me


def build_feather(col):
    feather = P.obj("prop_feather", vane_mesh("prop_feather"), col, [_mat("M_feather")])
    feather.location = (0.0, 0.0, P.BALL_Z)
    pts = [_quill_at(t) for t in (0.0, 0.08, 0.2, 0.35, 0.5, 0.65, 0.8, 0.92)]
    radii = [QUILL * (1.0 - 0.6 * k / (len(pts) - 1)) for k in range(len(pts))]
    quill = P.obj("prop_feather_quill", P.tube("prop_feather_quill", pts, radii, sides=6), col, [_mat("M_quill")])
    quill.parent = feather
    return [feather, quill]


def build_all(scene):
    out = {}
    out["prop_feather"] = build_feather(P.collection(scene, "prop_feather"))
    out["prop_yarn"] = build_yarn(P.collection(scene, "prop_yarn"))
    return out
