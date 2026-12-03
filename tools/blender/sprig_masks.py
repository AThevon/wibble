"""Sprig's COLOR_0 vertex data and sprig_masks.png: one atlas for the pot, the soil, the stem, the leaves, the
petals and the limbs (sprig_geo.TILES).

The pot's channels: R the glaze (1 where the pot was dipped: from the rim down to a wavy drip line near its foot,
and inside the rim; 0 the raw clay of its foot), G the blush (the cheeks), B the painted band under the rim, A the
hairline cracks (a few fine crazing lines on its back and sides, off the face). Every variant has every channel:
its colours and its glaze decide what shows. The soil's tile: R crumbs, G damp patches, B little grits; the leaf's:
R its veins, G its pale margin; the petal's: R fine streaks from its base, G its base (a deeper tone); the feet's:
B the soles.
"""

import math

import numpy as np

import sprig_geo as G
import sprig_spec as S
from jelly_masks import _set_color, smoothstep, vertex_ao, vertex_thickness

MASK_W, MASK_H = 1024, 1024
PART_ID = {"sprig_arms": 0.125, "sprig_hands": 0.25, "sprig_legs": 0.375, "sprig_soil": 0.5, "sprig_stem": 0.625,
           "sprig_leaves": 0.75, "sprig_petals": 0.875, "sprig_bud": 1.0}


def _convexity(ob):
    me = ob.data
    n = len(me.vertices)
    co = np.array([tuple(v.co) for v in me.vertices])
    nrm = np.array([tuple(v.normal) for v in me.vertices])
    acc = np.zeros((n, 3))
    cnt = np.zeros(n)
    for e in me.edges:
        a, b = e.vertices
        acc[a] += co[b]
        acc[b] += co[a]
        cnt[a] += 1
        cnt[b] += 1
    avg = acc / np.maximum(cnt, 1)[:, None]
    h = ((co - avg) * nrm).sum(axis=1)
    return np.clip(0.5 + h / 0.003, 0.0, 1.0)


def rim_s():
    """The profile's arc length fraction where the rolled rim begins on the outside."""
    k = int(np.argmax(S.PROFILE[:, 1] >= S.RIM_Z[0]))
    return float(S.PROFILE_S[k])


def rim_weight(s):
    a = rim_s()
    return smoothstep(a - 0.012, a + 0.012, np.asarray(s, dtype=float))


def build_vertex_colors(parts):
    rng = np.random.default_rng(7)
    body = parts["sprig_body"]
    # not the eye lenses nor the petals: a shade baked from them would stay on the pot when they move
    occluders = [parts[n] for n in ("sprig_body", "sprig_soil", "sprig_stem", "sprig_leaves", "sprig_arms",
                                    "sprig_hands", "sprig_legs")]
    bvh_all = G.bvh_of(occluders)
    ao = vertex_ao(body, bvh_all, rng)
    conv = _convexity(body)
    p = G.ANALYTIC["sprig_body"]["p"]
    rim = rim_weight(G.ANALYTIC["sprig_body"]["s"])
    _set_color(body, np.stack([ao, conv, rim, S.face_weight(p)], axis=1))
    stats = {"sprig_body": {"ao_min": float(ao.min()), "ao_mean": float(ao.mean()),
                            "convexity_min": float(conv.min()), "convexity_max": float(conv.max())}}
    for name in ("sprig_eye_L", "sprig_eye_R"):
        ob = parts[name]
        n = len(ob.data.vertices)
        t = vertex_thickness(ob, G.bvh_of([ob]))
        _set_color(ob, np.stack([np.ones(n), t, np.zeros(n), np.ones(n)], axis=1))
    for name in ("sprig_arms", "sprig_hands", "sprig_legs", "sprig_stem", "sprig_leaves", "sprig_soil",
                 "sprig_petals", "sprig_bud"):
        ob = parts[name]
        n = len(ob.data.vertices)
        co = np.array([tuple(v.co) for v in ob.data.vertices])
        a = vertex_ao(ob, bvh_all, rng, rays=12, max_d=0.06)
        t = np.full(n, 1.0)
        along = np.zeros(n)
        pid = np.full(n, PART_ID[name])
        if name in ("sprig_arms", "sprig_hands", "sprig_legs", "sprig_stem"):
            t = vertex_thickness(ob, G.bvh_of([ob]))
        if name == "sprig_stem":
            along = G.ANALYTIC["sprig_stem"]["info"][:, 1]
        elif name == "sprig_leaves":
            info = G.ANALYTIC["sprig_leaves"]["info"]
            along = info[:, 1]
            t = info[:, 3]
        elif name == "sprig_petals":
            info = G.ANALYTIC["sprig_petals"]["info"]
            along = info[:, 1]
            t = info[:, 3]
        elif name == "sprig_hands":
            along = G.ANALYTIC["sprig_hands"]["info"][:, 1] / 4.0
        elif name == "sprig_soil":
            along = np.clip(np.sqrt(co[:, 0] ** 2 + co[:, 1] ** 2) / S.SOIL_R, 0.0, 1.0)
        elif name == "sprig_bud":
            pid = G.ANALYTIC["sprig_bud"]["part"]
            along = np.ones(n)
        _set_color(ob, np.stack([a, t, pid, along], axis=1))
        stats[name] = {"ao_min": float(a.min()), "ao_mean": float(a.mean())}
    return stats


# ---------------------------------------------------------------- painting helpers
def _band(dist, half, aa):
    return smoothstep(half + aa, half - aa, dist) * (half > 1e-5)


def _hash(i, j):
    h = np.sin(i * 127.1 + j * 311.7) * 43758.5453
    return h - np.floor(h)


def _cells2(x, y, scale):
    """Distance to the nearest jittered cell point in 2D, and its cell's id hash."""
    qx, qy = x * scale, y * scale
    bx, by = np.floor(qx), np.floor(qy)
    d1 = np.full(x.shape, 9.0)
    idh = np.zeros(x.shape)
    for di in (-1, 0, 1):
        for dj in (-1, 0, 1):
            cx, cy = bx + di, by + dj
            jx = _hash(cx, cy)
            jy = _hash(cy + 17.0, cx + 3.0)
            d = np.hypot(qx - (cx + 0.15 + 0.7 * jx), qy - (cy + 0.15 + 0.7 * jy))
            better = d < d1
            idh = np.where(better, _hash(cx + 41.0, cy - 7.0), idh)
            d1 = np.minimum(d1, d)
    return d1 / scale, idh


def _crack_paths():
    """A few hairline cracks: wandering lines in (around, z) meters on the pot's back and sides."""
    rng = np.random.default_rng(11)
    paths = []
    # (start azimuth, degrees from the front toward its left; z), off the face
    for a0, z0, n in ((118.0, 0.46, 9), (205.0, 0.44, 11), (250.0, 0.30, 7), (-120.0, 0.45, 8), (160.0, 0.22, 6)):
        a = math.radians(a0)
        z = z0
        pts = []
        for k in range(n):
            r = S.radius_at(min(max(z, 0.12), 0.45))
            pts.append((a * r, z))
            a += rng.normal(0.0, 0.05)
            z -= 0.018 + abs(rng.normal(0.0, 0.006))
        paths.append(pts)
        # a short branch
        k = n // 2
        b = [pts[k]]
        bx, bz = pts[k]
        for _ in range(3):
            bx += 0.012 * (1 if rng.random() > 0.5 else -1)
            bz -= 0.012
            b.append((bx, bz))
        paths.append(b)
    return paths


CRACKS = _crack_paths()


def _seg_dist(px, py, pts):
    d = np.full(px.shape, 9.0)
    for (ax, ay), (bx, by) in zip(pts[:-1], pts[1:]):
        abx, aby = bx - ax, by - ay
        t = np.clip(((px - ax) * abx + (py - ay) * aby) / max(abx * abx + aby * aby, 1e-12), 0.0, 1.0)
        d = np.minimum(d, np.hypot(px - ax - t * abx, py - ay - t * aby))
    return d


def paint_body(U, V):
    p = G.pot_point(U, V)
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    r = np.sqrt(x * x + y * y)
    face = S.face_weight(p)
    ang = np.arctan2(x, -y)          # 0 at the front, + toward its left (screen right)
    rim = rim_weight(V)
    # R: the glaze, dipped from the rim down to a wavy drip line; a few longer drips; the inside glazed too
    wave = 0.010 * np.sin(3.0 * ang + 0.7) + 0.006 * np.sin(7.0 * ang - 1.1)
    drips = np.zeros(x.shape)
    for a0, L in ((0.9, 0.040), (2.2, 0.030), (-1.6, 0.046), (-2.7, 0.026), (3.0, 0.034), (-0.4, 0.020)):
        da = np.angle(np.exp(1j * (ang - a0)))
        drips = np.maximum(drips, L * np.clip(1.0 - (np.abs(da) / 0.07) ** 2, 0.0, 1.0) ** 0.5)
    line = S.GLAZE_LINE + wave - drips
    R = smoothstep(line - 0.004, line + 0.004, z)
    R = np.maximum(R, rim)
    # G: the cheeks
    Gc = np.zeros(x.shape)
    for sx in (1.0, -1.0):
        eg = np.sqrt(((x - sx * S.CHEEK_X) / (S.CHEEK_W / 2)) ** 2 + ((z - S.CHEEK_Z) / (S.CHEEK_H / 2)) ** 2)
        Gc = np.maximum(Gc, 1.0 - smoothstep(0.45, 1.0, eg))
    Gc *= (y < -0.05) * (1.0 - rim)
    # B: the painted band under the rim's neck, a hairline under it, a little hand-painted wobble
    zc = 0.5 * (S.BAND_Z[0] + S.BAND_Z[1]) + 0.0018 * np.sin(5.0 * ang + 0.3)
    half = 0.5 * (S.BAND_Z[1] - S.BAND_Z[0]) * (1.0 + 0.08 * np.sin(11.0 * ang))
    B = _band(np.abs(z - zc), half, 0.0012)
    B = np.maximum(B, 0.8 * _band(np.abs(z - (S.BAND_Z[0] - 0.010 + 0.001 * np.sin(4.0 * ang))), 0.0011, 0.0008))
    B *= (1.0 - rim) * (r > 0.15)
    # A: the hairline cracks, off the face
    px = ang * np.maximum(r, 1e-3)
    d = np.full(x.shape, 9.0)
    for path in CRACKS:
        d = np.minimum(d, _seg_dist(px, z, path))
        # wrapped round the back
        d = np.minimum(d, _seg_dist(px + 2 * math.pi * r, z, path))
        d = np.minimum(d, _seg_dist(px - 2 * math.pi * r, z, path))
    A = _band(d, 0.0007, 0.0006) * (1.0 - face) * (1.0 - rim) * (z > 0.13)
    return np.stack([R, Gc, B, A], axis=-1)


def paint_soil(u, v):
    """Crumbs (R, lighter clods), damp patches (G) and grits (B) of the soil, seen from above."""
    x, y = (2.0 * u - 1.0) * S.SOIL_R, (2.0 * v - 1.0) * S.SOIL_R
    out = np.zeros(u.shape + (4,))
    d1, h = _cells2(x, y, 160.0)
    out[..., 0] = (1.0 - smoothstep(0.0012, 0.0026, d1)) * (h > 0.45)
    d2, h2 = _cells2(x + 0.3, y - 0.2, 40.0)
    out[..., 1] = (1.0 - smoothstep(0.004, 0.012, d2)) * (h2 > 0.6) * 0.7
    d3, h3 = _cells2(x - 0.11, y + 0.07, 90.0)
    out[..., 2] = (1.0 - smoothstep(0.0010, 0.0018, d3)) * (h3 > 0.8)
    return out


def paint_leaf(u, v):
    """The veins of a round leaf: a midrib, side veins curving out toward the edge; a pale margin."""
    out = np.zeros(u.shape + (4,))
    w = 2.0 * u - 1.0
    s = v
    mid = _band(np.abs(w), 0.05 * (1.0 - 0.7 * s), 0.025)
    side = np.zeros(u.shape)
    for k in range(6):
        s0 = 0.10 + 0.14 * k
        centre = s0 + 0.30 * np.abs(w) ** 1.4
        side = np.maximum(side, _band(np.abs(s - centre), 0.010, 0.010) * (np.abs(w) < 0.92) * (np.abs(w) > 0.04))
    out[..., 0] = np.clip(np.maximum(mid, side * 0.75), 0.0, 1.0)
    out[..., 1] = smoothstep(0.80, 0.98, np.abs(w))
    return out


def paint_petal(u, v):
    """Fine streaks from the petal's base (R), its base a deeper tone (G)."""
    out = np.zeros(u.shape + (4,))
    w = 2.0 * u - 1.0
    st = 0.5 + 0.5 * np.cos(w * 9.0 * math.pi)
    out[..., 0] = st * (1.0 - smoothstep(0.2, 0.75, v)) * 0.7
    out[..., 1] = 1.0 - smoothstep(0.0, 0.35, v)
    return out


def paint_foot(u, v):
    out = np.zeros(u.shape + (4,))
    zn = 2.0 * v - 1.0
    out[..., 2] = smoothstep(-0.35, -0.55, zn)
    return out


PAINTERS = {"leaf": paint_leaf, "foot": paint_foot, "petal": paint_petal, "soil": paint_soil}


def paint_masks():
    img = np.zeros((MASK_H, MASK_W, 4), dtype=np.float32)
    cols = (np.arange(MASK_W) + 0.5) / MASK_W
    rows = (np.arange(MASK_H) + 0.5) / MASK_H
    for tile, (u0, v0, u1, v1) in G.TILES.items():
        c0, c1 = int(round(u0 * MASK_W)), int(round(u1 * MASK_W))
        r0, r1 = int(round(v0 * MASK_H)), int(round(v1 * MASK_H))
        U, V = np.meshgrid((cols[c0:c1] - u0) / (u1 - u0), (rows[r0:r1] - v0) / (v1 - v0))
        if tile == "body":
            for a in range(0, r1 - r0, 32):
                img[r0 + a:r0 + a + 32, c0:c1] = paint_body(U[a:a + 32], V[a:a + 32])
        elif tile in PAINTERS:
            img[r0:r1, c0:c1] = PAINTERS[tile](U, V)
    return np.clip(img, 0.0, 1.0)


def save_mask_image(img, path):
    import os

    import bpy
    name = "sprig_masks"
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
    "file": "sprig_masks.png",
    "size": [MASK_W, MASK_H],
    "format": "RGBA 8-bit, non-colour, an atlas sampled with TEXCOORD_0 (sprig_body with M_body; sprig_soil with "
              "M_soil; sprig_arms, sprig_hands, sprig_legs with M_feet; sprig_stem with M_stem, sprig_leaves with "
              "M_leaf, sprig_petals with M_petal), linear filtering",
    "channels": {
        "R": "the pot: the glaze, 1 where it was dipped (from the rim down to a wavy drip line about %.2f m up with a "
             "few longer drips, and inside the rim), 0 the raw clay of its foot: the variant's glaze (palette "
             "variants.glaze) is how glossy the glazed part is. The soil's tile: crumbs (lighter clods). The leaf's "
             "tile: its veins (a darker tone of the leaf). The petal's tile: fine streaks from its base" % S.GLAZE_LINE,
        "G": "the pot: the cheeks, two soft ellipses %.3f x %.3f m at x = +-%.3f, z = %.3f (front), the blush, "
             "palette slot cheek, scaled by ctrl_fx.x. The soil's: damp patches (darker, more so as ctrl_fx.z). The "
             "leaf's: its pale margin. The petal's: its base, a deeper tone" % (S.CHEEK_W, S.CHEEK_H, S.CHEEK_X,
                                                                                  S.CHEEK_Z),
        "B": "the pot: the painted band under the rim's neck (z %.3f to %.3f) and a hairline under it, palette slot "
             "band. The soil's: little grits (pale). The feet's tile: the soles (a lighter tone of the limbs)"
             % S.BAND_Z,
        "A": "the pot: hairline cracks (a few fine crazing lines on its back and sides, off the face): a darker tone "
             "of the pot",
        "base": "where R, B and A are 0: the raw clay (palette slot pot); the arms, hands, legs and feet the limb "
                "colour, the stem and the sepals the stem colour, the leaves the leaf colour, the petals the petal "
                "colour, the soil the soil colour",
    },
    "tiles": {k: list(v) for k, v in G.TILES.items()},
    "uv0": "an atlas (tiles in Blender UV, V 0 at the bottom row): the pot in the lower half, U = ((theta - "
           "90deg) mod 360)/360 with theta the angle round +Z from +X (the seam down its back), V = the arc length "
           "along its profile (0 the middle of its bottom, up its belly, over the rim, 1 under the soil) / 2; the "
           "soil (a top view: u, v = x, y over its disc), the leaves (u across, v base to tip), the stem (u round, "
           "v along: 0..0.6 the stem, 0.62..1 the petioles), the petals (u across, v base to tip), arms, hands, "
           "legs and feet in their tiles",
    "uv1": "TEXCOORD_1 of sprig_body = front planar projection in meters, origin at the mouth: (x, z - %.3f)"
           % S.MOUTH_Z,
    "color_0_body": {"R": "AO (16 BVH rays, 0.15 m)", "G": "convexity, 0.5 flat, 1 a ridge, 0 a crease",
                     "B": "the rim: 1 on the rolled rim and inside it, 0 below it (a soft edge)",
                     "A": "face: 1 over the face round the eyes, cheeks and mouth"},
    "color_0_parts": "(AO, thickness or side, part id, along): part id 0.125 the arms, 0.25 the hands, 0.375 the legs "
                     "and feet, 0.5 the soil (along: 0 its middle to 1 its edge), 0.625 the stem and petioles (along "
                     "its UV v), 0.75 the leaves (G 1 the top face, 0 the underside; along 0 at the blade's base to 1 "
                     "its tip), 0.875 the petals (G 1 the outer face, 0 the inner; along 0 base to 1 tip), the hands' "
                     "finger (0 the palm, 0.25 thumb, 0.5 index, 0.75 middle, 1 pinky)",
    "color_0_bud": "(AO, 1, part, 1): part 0 the calyx and sepals (the stem colour), 1 the flower's heart (palette "
                   "slot heart, dusted with fixed.pollen as ctrl_bloom.y)",
    "color_0_other": "eyes (1, thickness, 0, 1)",
}
