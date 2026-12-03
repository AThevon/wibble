"""COLOR_0 vertex masks and the jelly_masks.png texture (docs/creature.md)."""

import math
import os

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

import jelly_geo as G
import jelly_spec as S

MASK_W, MASK_H = 1024, 512


def smoothstep(a, b, x):
    t = np.clip((np.asarray(x, dtype=float) - a) / (b - a), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def _bvh_of(objs):
    verts, polys = [], []
    for ob in objs:
        base = len(verts)
        mw = ob.matrix_world
        verts.extend(mw @ v.co for v in ob.data.vertices)
        polys.extend(tuple(base + i for i in p.vertices) for p in ob.data.polygons)
    return BVHTree.FromPolygons(verts, polys)


def _hemisphere_dirs(n, rng):
    """Cosine-weighted directions around +Z (deterministic, golden spiral)."""
    dirs = []
    ga = math.pi * (3.0 - math.sqrt(5.0))
    for i in range(n):
        r = math.sqrt((i + 0.5) / n)
        a = i * ga
        dirs.append((r * math.cos(a), r * math.sin(a), math.sqrt(max(0.0, 1 - r * r))))
    return np.array(dirs)


def _frame(n):
    n = Vector(n)
    t = Vector((1, 0, 0)) if abs(n.x) < 0.9 else Vector((0, 1, 0))
    t = (t - n * t.dot(n)).normalized()
    return t, n.cross(t), n


def vertex_ao(ob, bvh, rng, rays=16, max_d=0.15):
    dirs = _hemisphere_dirs(rays, rng)
    ao = np.ones(len(ob.data.vertices))
    mw = ob.matrix_world
    for vi, v in enumerate(ob.data.vertices):
        p = mw @ v.co
        n = (mw.to_3x3() @ v.normal).normalized()
        t, b, nn = _frame(n)
        spin = rng.uniform(0, 2 * math.pi)
        cs, sn = math.cos(spin), math.sin(spin)
        occ = 0.0
        origin = p + nn * 1e-4
        for dx, dy, dz in dirs:
            rx, ry = dx * cs - dy * sn, dx * sn + dy * cs
            d = t * rx + b * ry + nn * dz
            hit, _, _, dist = bvh.ray_cast(origin, d, max_d)
            if hit is not None:
                occ += 1.0 - dist / max_d
        ao[vi] = 1.0 - occ / rays
    return ao


def vertex_thickness(ob, bvh):
    th = np.zeros(len(ob.data.vertices))
    mw = ob.matrix_world
    for vi, v in enumerate(ob.data.vertices):
        p = mw @ v.co
        n = (mw.to_3x3() @ v.normal).normalized()
        hit, _, _, dist = bvh.ray_cast(p - n * 1e-4, -n, 0.4)
        th[vi] = 1.0 if hit is None else min(1.0, dist / 0.4)
    return th


def _set_color(ob, rgba):
    me = ob.data
    if "COLOR_0" in me.color_attributes:
        me.color_attributes.remove(me.color_attributes["COLOR_0"])
    attr = me.color_attributes.new("COLOR_0", "FLOAT_COLOR", "POINT")
    attr.data.foreach_set("color", np.asarray(rgba, dtype=np.float32).reshape(-1))
    me.color_attributes.active_color = attr
    me.color_attributes.render_color_index = me.color_attributes.find("COLOR_0")
    me.color_attributes.active_color_index = me.color_attributes.find("COLOR_0")


def build_vertex_colors(parts):
    rng = np.random.default_rng(7)
    body = parts["jelly_body"]
    occluders = [parts[n] for n in ("jelly_body", "jelly_feet", "jelly_nubs", "jelly_eye_L",
                                    "jelly_eye_R", "jelly_antenna_stem")]
    bvh_all = _bvh_of(occluders)
    bvh_body = _bvh_of([body])
    ao = vertex_ao(body, bvh_all, rng)
    th = vertex_thickness(body, bvh_body)
    me = body.data
    nrm = np.array([tuple(v.normal) for v in me.vertices])
    co = np.array([tuple(v.co) for v in me.vertices])
    sheen = smoothstep(0.2, 0.7, nrm[:, 2]) * (co[:, 2] > 0.45)
    s = G.ANALYTIC["jelly_body"]["s"]
    ro = G.ANALYTIC["jelly_body"]["ro"]
    radial = np.clip((s - S.R_IN) / (ro - S.R_IN), 0.0, 1.0)
    _set_color(body, np.stack([ao, th, sheen, radial], axis=1))
    stats = {"jelly_body": {"ao_min": float(ao.min()), "ao_mean": float(ao.mean()),
                           "thickness_min": float(th.min()), "thickness_max": float(th.max())}}
    for name in ("jelly_eye_L", "jelly_eye_R", "jelly_feet", "jelly_nubs", "jelly_antenna_stem",
                 "jelly_antenna_loop", "jelly_film"):
        ob = parts[name]
        n = len(ob.data.vertices)
        if name == "jelly_film":
            t = np.zeros(n)
        else:
            t = vertex_thickness(ob, _bvh_of([ob]))
        # the feet and the nubs darken where they meet the body: contact, not castors
        ao_part = vertex_ao(ob, bvh_all, rng, max_d=0.06) if name in ("jelly_feet", "jelly_nubs") \
            else np.ones(n)
        _set_color(ob, np.stack([ao_part, t, np.zeros(n), np.ones(n)], axis=1))
    return stats


# ---------------------------------------------------------------- mask texture
def freckle_layout():
    """The freckles: (x, z, diameter, id). Seeded with 7, deterministic."""
    rng = np.random.default_rng(7)
    out = []
    for i in range(S.FRECKLE_COUNT):
        ang = math.radians(S.FRECKLE_PHASE_DEG - S.FRECKLE_STEP_DEG * i)
        r = S.FRECKLE_RING + rng.uniform(-S.FRECKLE_JITTER, S.FRECKLE_JITTER)
        d = rng.uniform(*S.FRECKLE_D)
        out.append((S.C[0] + r * math.cos(ang), S.C[2] + r * math.sin(ang), d, i))
    return out


def paint_masks():
    cols = (np.arange(MASK_W) + 0.5) / MASK_W
    rows = (np.arange(MASK_H) + 0.5) / MASK_H
    U, V = np.meshgrid(cols, rows)  # shape (H, W); row 0 = V near 0 (Blender bottom row)
    u, v = G.uv_to_angles(U, V)
    x, y, z, s, b, ro = G.ring_eval(u, v)
    # texel size in meters (for 1.5 texel antialiased edges)
    x2, y2, z2, *_ = G.ring_eval(u + 2 * math.pi / MASK_W, v)
    x3, y3, z3, *_ = G.ring_eval(u, v + 2 * math.pi / MASK_H)
    texel = np.maximum(np.sqrt((x2 - x) ** 2 + (y2 - y) ** 2 + (z2 - z) ** 2),
                       np.sqrt((x3 - x) ** 2 + (y3 - y) ** 2 + (z3 - z) ** 2))
    front = y < -0.5 * b
    R = smoothstep(0.172, 0.158, s)
    Gc = np.zeros_like(s)
    for sx in (1.0, -1.0):
        e = np.sqrt(((x - sx * S.CHEEK_X) / (S.CHEEK_W / 2)) ** 2 + ((z - S.CHEEK_Z) / (S.CHEEK_H / 2)) ** 2)
        Gc = np.maximum(Gc, 1.0 - smoothstep(0.55, 1.0, e))
    Gc *= front
    B = np.zeros_like(s)
    A = np.zeros_like(s)
    w = 1.5 * texel
    for fx, fz, d, i in freckle_layout():
        dist = np.hypot(x - fx, z - fz)
        cov = np.clip((d / 2 - dist) / w + 0.5, 0.0, 1.0) * front
        B = np.maximum(B, cov)
        A = np.where(cov > 0.0, (i + 1) / 13.0, A)
    img = np.stack([R, Gc, B, A], axis=-1).astype(np.float32)
    (u0, v0), (u1, v1) = S.NUB_UV_BOX
    box = img[int(v0 * MASK_H) - 2:int(math.ceil(v1 * MASK_H)) + 2, int(u0 * MASK_W) - 2:int(math.ceil(u1 * MASK_W)) + 2]
    assert float(box.max()) == 0.0, "nub UV box is not mask-free"
    return img


def save_mask_image(img, path):
    name = "jelly_masks"
    if name in bpy.data.images:
        bpy.data.images.remove(bpy.data.images[name])
    im = bpy.data.images.new(name, MASK_W, MASK_H, alpha=True, float_buffer=False)
    im.colorspace_settings.name = "Non-Color"
    im.alpha_mode = "CHANNEL_PACKED"
    im.pixels.foreach_set(img.reshape(-1))
    im.filepath_raw = path
    im.file_format = "PNG"
    os.makedirs(os.path.dirname(path), exist_ok=True)
    im.save()
    return im


MASK_LAYOUT = {
    "file": "jelly_masks.png",
    "size": [MASK_W, MASK_H],
    "format": "RGBA 8-bit, non-colour, sampled with TEXCOORD_0 of jelly_body",
    "channels": {
        "R": "lining: smoothstep(0.172, 0.158, s), inner tunnel plus a 0.04 m band round the aperture",
        "G": "cheeks: two soft ellipses 0.060 x 0.035 m at x = +-0.135, z = 0.525 (front faces)",
        "B": "freckle coverage, 1.5 texel antialiased edge",
        "A": "freckle id (i+1)/13 inside freckle i, 0 elsewhere; sample with nearest filtering",
    },
    "uv0": "U = ((u - 270deg) mod 360)/360, V = ((v - 90deg) mod 360)/360; u = major angle (0 at +X, "
           "counter-clockwise toward +Z), v = minor angle (0 outer edge, 90 back, 180 inner wall, 270 front)",
    "uv1": "TEXCOORD_1 = front planar projection in meters, origin at the mouth: (x, z - %.3f)" % S.MOUTH_Z,
    "freckles": "%d dots at radius %.3f +- %.3f around the hole centre, a horseshoe open at the top: "
                "freckle 0 at u = %.0f deg, ids run clockwise seen from the front every %.2f deg, to %.0f deg, "
                "so no freckle sits by the mouth" % (S.FRECKLE_COUNT, S.FRECKLE_RING, S.FRECKLE_JITTER,
                                                    S.FRECKLE_PHASE_DEG, S.FRECKLE_STEP_DEG,
                                                    S.FRECKLE_PHASE_DEG - S.FRECKLE_STEP_DEG * (S.FRECKLE_COUNT - 1) + 360.0),
    "color_0_body": {"R": "AO (16 BVH rays, 0.15 m)", "G": "thickness / 0.4 m", "B": "sheen mask",
                     "A": "normalized radial distance from the hole (s - r_in)/(r_out - r_in)"},
    "color_0_parts": "(AO, thickness, 0, 1): AO 1 but on the feet and nubs (0.06 m rays, where they meet "
                     "the body); the film has thickness 0",
    "nub_uv0": "jelly_nubs shares M_body, so its UV0 is packed into the mask-free box U 0.20..0.30, "
               "V 0.88..0.96 (all four channels are 0 there), and its TEXCOORD_1 is the constant (5, 5) m, "
               "outside the mouth decal",
}
