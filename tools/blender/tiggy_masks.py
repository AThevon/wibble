"""Tiggy's COLOR_0 vertex data and tiggy_masks.png: one atlas for every furry part (tiggy_geo.TILES).

Channels, the same meaning on every tile: R the stripes, G the blush (the body's cheeks only), B the cream
(muzzle, chin, bib and belly, cheek ruffs, brow spots, the paws' undersides, the ear spots), A the skin
(the inner ears, the paw and foot pads). The rest is the fur's base colour.
"""

import math

import numpy as np

import tiggy_geo as G
import tiggy_spec as S
from jelly_masks import _set_color, smoothstep, vertex_ao, vertex_thickness

MASK_W, MASK_H = 1024, 1024
PART_ID = {"tiggy_arms": 0.125, "tiggy_legs": 0.375, "tiggy_tail": 0.625, "tiggy_ears": 0.875}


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
    return np.clip(0.5 + h / 0.004, 0.0, 1.0)


def face_region(p):
    """1 on the face plate (round the eyes and over the muzzle), 0 off it; soft edged."""
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    e = np.sqrt((x / 0.25) ** 2 + ((z - 0.555) / 0.165) ** 2)
    return (1.0 - smoothstep(0.75, 1.0, e)) * smoothstep(-0.05, -0.15, y)


def build_vertex_colors(parts):
    rng = np.random.default_rng(7)
    body = parts["tiggy_body"]
    # not the eye lenses: they sit flush in the fur, and a shut lid must not wear a dark ring of baked shadow
    occluders = [parts[n] for n in ("tiggy_body", "tiggy_ears", "tiggy_arms", "tiggy_legs", "tiggy_tail",
                                    "tiggy_nose")]
    bvh_all = G.bvh_of(occluders)
    ao = vertex_ao(body, bvh_all, rng)
    conv = _convexity(body)
    p = G.ANALYTIC["tiggy_body"]["p"]
    height = np.clip((p[:, 2] - S.BODY_BOTTOM) / (S.HEAD_TOP - S.BODY_BOTTOM), 0.0, 1.0)
    _set_color(body, np.stack([ao, conv, height, face_region(p)], axis=1))
    stats = {"tiggy_body": {"ao_min": float(ao.min()), "ao_mean": float(ao.mean()),
                            "convexity_min": float(conv.min()), "convexity_max": float(conv.max())}}
    for name in ("tiggy_eye_L", "tiggy_eye_R", "tiggy_nose", "tiggy_whiskers"):
        ob = parts[name]
        n = len(ob.data.vertices)
        t = vertex_thickness(ob, G.bvh_of([ob])) if name.startswith("tiggy_eye") else np.ones(n)
        _set_color(ob, np.stack([np.ones(n), t, np.zeros(n), np.ones(n)], axis=1))
    for name in ("tiggy_ears", "tiggy_arms", "tiggy_legs", "tiggy_tail"):
        ob = parts[name]
        n = len(ob.data.vertices)
        t = vertex_thickness(ob, G.bvh_of([ob]))
        a = vertex_ao(ob, bvh_all, rng, rays=12, max_d=0.06)
        along = np.zeros(n)
        if name == "tiggy_tail":
            along = G.ANALYTIC["tiggy_tail"]["info"][:, 0]
        elif name == "tiggy_ears":
            along = np.clip(0.5 * (G.ANALYTIC["tiggy_ears"]["info"][:, 3] + 1.0), 0.0, 1.0)
        _set_color(ob, np.stack([a, t, np.full(n, PART_ID[name]), along], axis=1))
        stats[name] = {"ao_min": float(a.min()), "ao_mean": float(a.mean())}
    pb = parts["tiggy_pebble"]
    z = np.array([v.co.z for v in pb.data.vertices])
    lo = 0.72 + 0.28 * np.clip((z - z.min()) / max(1e-6, z.max() - z.min()), 0.0, 1.0)
    n = len(lo)
    _set_color(pb, np.stack([lo, np.full(n, 0.5), np.zeros(n), np.ones(n)], axis=1))
    return stats


# ---------------------------------------------------------------- painting helpers
def _fuzz(p, amp=0.0035):
    """A fur edge: a little high-frequency wobble added to a region's distance (meters)."""
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    return amp * (np.sin(97.0 * x + 1.3 * np.sin(61.0 * z)) * np.sin(83.0 * z + 0.7)
                  + 0.6 * np.sin(131.0 * y + 41.0 * x) * np.sin(117.0 * z + 2.1))


def _band(dist, half, aa):
    """Coverage of a band of half-width `half` at distance `dist` from its centreline (aa soft edge)."""
    return smoothstep(half + aa, half - aa, dist) * (half > 1e-5)


def _sdf_muzzle(p):
    m = np.minimum(S._sph(p, S.PADS[0], S.PADS[1]), S._sph(p, S._mirror(S.PADS[0]), S.PADS[1]))
    return np.minimum(m, S._sph(p, *S.CHIN))


def _sdf_tufts(p):
    d = np.full(p.shape[:-1], 1e9)
    for c, r in S.TUFTS:
        for cc in (c, S._mirror(c)):
            d = np.minimum(d, S._sph(p, cc, r))
    for c in (S.RUFF[0], S._mirror(S.RUFF[0])):
        d = np.minimum(d, S._ell(p, (c[0] + np.sign(c[0]) * 0.03, c[1] - 0.01, c[2] - 0.035),
                                (0.07, 0.07, 0.04)))
    return d


# stripes round the body and the back of the head: (height at the back, half thickness, how far round toward the
# front they reach in degrees from the front, tilt down toward the front m/rad, wave amplitude)
BODY_STRIPES = [(0.150, 0.018, 62.0, 0.020, 0.006), (0.218, 0.022, 52.0, 0.026, 0.008),
                (0.292, 0.023, 56.0, 0.030, 0.007), (0.362, 0.019, 66.0, 0.024, 0.006),
                (0.612, 0.016, 104.0, -0.010, 0.005), (0.676, 0.018, 96.0, -0.018, 0.006),
                (0.736, 0.014, 112.0, -0.016, 0.004)]


def _body_stripes(p):
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    a = np.arctan2(np.abs(x), -y)                         # 0 at the front, pi at the back
    r = np.hypot(x, y)
    out = np.zeros(x.shape)
    for k, (h, half, reach, tilt, wav) in enumerate(BODY_STRIPES):
        a0 = math.radians(reach)
        t = np.clip((a - a0) / (math.pi - a0), 0.0, 1.0)  # 0 at its tip, 1 at the spine
        centre = h + tilt * (math.pi - a) + wav * np.sin(5.0 * a + 1.7 * k) + 0.004 * np.sign(x) * np.sin(3.0 * a)
        thick = half * np.sqrt(t) * (0.82 + 0.18 * np.sin(7.0 * a + k))
        # a fork near the spine on the larger stripes: a thin gap in the middle of the band
        out = np.maximum(out, _band(np.abs(z - centre), thick, 0.0025) * (a > a0) * (r > 0.03))
    return out


def _forehead(p):
    """Three short strokes down the forehead and a stroke back from each eye's outer corner."""
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    front = smoothstep(-0.02, -0.10, y)
    out = np.zeros(x.shape)
    for cx, z0, half in ((0.0, 0.690, 0.011), (0.058, 0.712, 0.009), (-0.058, 0.712, 0.009)):
        t = np.clip((z - z0) / (0.80 - z0), 0.0, 1.0)
        w = half * np.sqrt(t) * (z < 0.80)
        cxx = cx + 0.012 * np.sign(cx) * (1 - t)
        out = np.maximum(out, _band(np.abs(x - cxx), w, 0.0022) * (z > z0) * front)
    # beside the eyes: a stroke from the temple toward the outer corner, tapering forward
    ax = np.abs(x)
    for zc, slope, x0, x1, half in ((0.655, 0.25, 0.185, 0.30, 0.011), (0.612, 0.10, 0.215, 0.31, 0.009)):
        t = np.clip((ax - x0) / (x1 - x0), 0.0, 1.0)
        centre = zc + slope * (ax - x0)
        out = np.maximum(out, _band(np.abs(z - centre), half * np.sqrt(t), 0.0022) * (ax > x0)
                         * smoothstep(0.06, -0.04, y))
    return out


def _cheek_stripes(p):
    """Two strokes across each cheek ruff, from its outer edge inward."""
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    ax = np.abs(x)
    out = np.zeros(x.shape)
    for zc, x0, half in ((0.506, 0.235, 0.010), (0.468, 0.250, 0.009)):
        t = np.clip((ax - x0) / 0.09, 0.0, 1.0)
        centre = zc + 0.10 * (ax - x0)
        out = np.maximum(out, _band(np.abs(z - centre), half * np.sqrt(t), 0.0022) * (ax > x0)
                         * smoothstep(0.04, -0.06, y))
    return out


def paint_body(U, V):
    d = S.uv_to_dirs(U, V)
    p, _ = S.march(d)
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    fz = _fuzz(p)
    # cream: the muzzle and chin, the cheek ruffs' fluff, the bib and the belly, two brow spots
    muzzle = 1.0 - smoothstep(0.004, 0.012, _sdf_muzzle(p) + fz * 0.6)
    ruff = (1.0 - smoothstep(0.000, 0.010, _sdf_tufts(p) + fz)) * smoothstep(0.505, 0.470, z + fz * 3.0)
    w = 0.172 - 0.07 * smoothstep(0.30, 0.46, z)
    e = np.sqrt((x / w) ** 2 + ((z - 0.300) / 0.205) ** 2)
    bib = (1.0 - smoothstep(0.92, 1.0, e + fz * 12.0)) * smoothstep(-0.08, -0.16, y)
    throat = (1.0 - smoothstep(0.85, 1.0, np.sqrt((x / 0.10) ** 2 + ((z - 0.43) / 0.06) ** 2) + fz * 10.0)) \
        * smoothstep(-0.10, -0.18, y)
    brows = np.zeros(x.shape)
    for sx in (1.0, -1.0):
        eb = np.sqrt(((x - sx * 0.098) / 0.026) ** 2 + ((z - 0.684) / 0.015) ** 2)
        brows = np.maximum(brows, 1.0 - smoothstep(0.75, 1.0, eb))
    brows *= smoothstep(-0.10, -0.18, y)
    B = np.clip(np.maximum.reduce([muzzle, ruff, bib, throat, brows]), 0.0, 1.0)
    # stripes, kept off the cream and the face's middle
    face = face_region(p)
    R = np.maximum.reduce([_body_stripes(p) * (1.0 - face), _forehead(p), _cheek_stripes(p)])
    R = R * (1.0 - smoothstep(0.3, 0.8, B))
    # blush
    Gc = np.zeros(x.shape)
    for sx in (1.0, -1.0):
        eg = np.sqrt(((x - sx * S.CHEEK_X) / (S.CHEEK_W / 2)) ** 2 + ((z - S.CHEEK_Z) / (S.CHEEK_H / 2)) ** 2)
        Gc = np.maximum(Gc, 1.0 - smoothstep(0.5, 1.0, eg))
    Gc *= (y < -0.05)
    A = np.zeros(x.shape)
    return np.stack([R, Gc, B, A], axis=-1)


def _sphere_dir(u, v):
    a = 2.0 * math.pi * u
    zn = 2.0 * v - 1.0
    r = np.sqrt(np.clip(1.0 - zn * zn, 0.0, 1.0))
    return np.stack([r * np.cos(a), r * np.sin(a), zn], axis=-1)


def _spot(d, centre, radius, aa=0.06):
    c = np.asarray(centre, dtype=float)
    c = c / np.linalg.norm(c)
    ang = np.arccos(np.clip(d @ c, -1.0, 1.0))
    return smoothstep(radius + aa, radius - aa, ang)


def paint_tail(u, v):
    """Rings round the tail (a chevron toward its top), the tip dark."""
    out = np.zeros(u.shape + (4,))
    R = np.zeros(u.shape)
    for k, (s, half) in enumerate(((0.30, 0.030), (0.44, 0.032), (0.565, 0.033), (0.675, 0.032), (0.775, 0.030))):
        centre = s + 0.025 * np.cos(2.0 * math.pi * u) + 0.006 * np.sin(4.0 * math.pi * u + k)
        thick = half * (0.75 + 0.25 * np.cos(2.0 * math.pi * u))
        R = np.maximum(R, _band(np.abs(v - centre), thick, 0.006))
    R = np.maximum(R, smoothstep(0.855, 0.875, v + 0.01 * np.cos(2.0 * math.pi * u)))
    out[..., 0] = R
    return out


def paint_arm(u, v):
    out = np.zeros(u.shape + (4,))
    back = smoothstep(0.15, 0.30, np.abs(u - 0.5) * -1.0 + 0.5)    # away from the front (u = 0)
    R = np.zeros(u.shape)
    for s, half in ((0.40, 0.035), (0.58, 0.032)):
        R = np.maximum(R, _band(np.abs(v - s - 0.03 * np.cos(2 * math.pi * u)), half, 0.01))
    out[..., 0] = R * back
    return out


# paw pads in the paw's normalized frame (x toward the viewer, y across, z along the arm to its tip)
PAW_PADS = [((0.62, 0.0, 0.78), 0.40)] + [((0.22, yy, 0.97), 0.15) for yy in (-0.42, -0.14, 0.14, 0.42)]


def paint_paw(u, v):
    d = _sphere_dir(u, v)
    out = np.zeros(u.shape + (4,))
    A = np.zeros(u.shape)
    for c, r in PAW_PADS:
        A = np.maximum(A, _spot(d, c, r, aa=0.05))
    # cream under the paw and round its toes, the pads on it
    B = smoothstep(0.15, 0.45, d[..., 2] * 0.7 + d[..., 0] * 0.5)
    out[..., 2] = np.clip(B * 0.9, 0.0, 1.0)
    out[..., 3] = A
    return out


def paint_leg(u, v):
    out = np.zeros(u.shape + (4,))
    back = smoothstep(0.15, 0.30, 0.5 - np.abs(u - 0.5))
    out[..., 0] = _band(np.abs(v - 0.30 - 0.04 * np.cos(2 * math.pi * u)), 0.05, 0.012) * back
    return out


# foot pads in the foot's normalized frame (front is -y, the sole -z)
FOOT_PADS = [((0.0, 0.18, -1.0), 0.36)] + [((xx, -0.62, -0.62), 0.17) for xx in (-0.52, -0.18, 0.18, 0.52)]


def paint_foot(u, v):
    d = _sphere_dir(u, v)
    out = np.zeros(u.shape + (4,))
    A = np.zeros(u.shape)
    for c, r in FOOT_PADS:
        A = np.maximum(A, _spot(d, c, r, aa=0.05))
    out[..., 2] = 0.85 * smoothstep(-0.2, -0.55, d[..., 2]) + 0.55 * smoothstep(-0.2, -0.8, d[..., 1]) \
        * (1 - smoothstep(-0.2, -0.55, d[..., 2]))
    out[..., 3] = A
    return out


def paint_ear(u, v):
    """The front: the inner ear (skin), a cream fringe round it; the back: dark with a cream spot."""
    d = _sphere_dir(u, v)
    out = np.zeros(u.shape + (4,))
    front = d[..., 1] < 0.0
    rr = np.sqrt((d[..., 0] / 0.78) ** 2 + ((d[..., 2] + 0.05) / 0.80) ** 2)
    inner = (1.0 - smoothstep(0.62, 0.72, rr)) * front * (d[..., 2] > -0.55)
    fringe = (1.0 - smoothstep(0.80, 0.90, rr)) * front * (1.0 - inner) * (d[..., 2] > -0.55)
    back = (d[..., 1] > 0.0) * smoothstep(-0.55, -0.25, d[..., 2])
    spot = (1.0 - smoothstep(0.30, 0.40, np.sqrt((d[..., 0] / 0.9) ** 2 + ((d[..., 2] - 0.05) / 0.75) ** 2))) \
        * (d[..., 1] > 0.0)
    out[..., 0] = back * (1.0 - spot) * 0.95
    out[..., 2] = np.maximum(fringe, spot)
    out[..., 3] = inner
    return out


PAINTERS = {"tail": paint_tail, "arm": paint_arm, "paw": paint_paw, "leg": paint_leg, "foot": paint_foot,
            "ear": paint_ear}


def paint_masks():
    img = np.zeros((MASK_H, MASK_W, 4), dtype=np.float32)
    cols = (np.arange(MASK_W) + 0.5) / MASK_W
    rows = (np.arange(MASK_H) + 0.5) / MASK_H
    for tile, (u0, v0, u1, v1) in G.TILES.items():
        c0, c1 = int(round(u0 * MASK_W)), int(round(u1 * MASK_W))
        r0, r1 = int(round(v0 * MASK_H)), int(round(v1 * MASK_H))
        U, V = np.meshgrid((cols[c0:c1] - u0) / (u1 - u0), (rows[r0:r1] - v0) / (v1 - v0))
        if tile == "body":
            img[r0:r1, c0:c1] = paint_body(U, V)
        elif tile in PAINTERS:
            img[r0:r1, c0:c1] = PAINTERS[tile](U, V)
    return np.clip(img, 0.0, 1.0)


def save_mask_image(img, path):
    import os

    import bpy
    name = "tiggy_masks"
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
    "file": "tiggy_masks.png",
    "size": [MASK_W, MASK_H],
    "format": "RGBA 8-bit, non-colour, an atlas sampled with TEXCOORD_0 of every furry part (tiggy_body with "
              "M_body; tiggy_ears, tiggy_arms, tiggy_legs, tiggy_tail with M_feet), linear filtering",
    "channels": {
        "R": "stripes, palette slot stripe: bands round the back and flanks tapering toward the front, round "
             "the back of the head, three strokes down the forehead, a stroke from each temple, two across each "
             "cheek ruff; rings round the tail and its dark tip; two bands on each arm's back, one on each "
             "leg's; the backs of the ears",
        "G": "cheeks: two soft ellipses %.3f x %.3f m at x = +-%.3f, z = %.3f (front), the blush, palette slot "
             "cheek, scaled by ctrl_fx.x (the body only)" % (S.CHEEK_W, S.CHEEK_H, S.CHEEK_X, S.CHEEK_Z),
        "B": "cream, palette slot cream: the muzzle and chin, the cheek ruffs' fluff, the throat, bib and belly, "
             "two brow spots over the eyes; the paws' undersides, the feet (soles 0.85, toes 0.55), a fringe "
             "round each inner ear and the spot on the back of each ear",
        "A": "skin, palette slot skin: the inner ears, the paw pads (a palm pad and four toe beans) and the foot "
             "pads (a heel pad and four toe beans)",
        "base": "where R, B and A are 0: the fur colour (palette slot fur); a mask's edge has a little fur "
                "wobble painted in",
    },
    "tiles": {k: list(v) for k, v in G.TILES.items()},
    "uv0": "an atlas (tiles in Blender UV, V 0 at the bottom row): the body in the lower half, U = ((theta - "
           "270deg) mod 360)/360 with theta the angle round +X (0 at +Y, 90 at +Z, 270 at -Z: the seam under the "
           "belly) from (0, 0, %.2f), V = phi/180 / 2 with phi the angle from +X; the tail, arms, paws, legs, "
           "feet and ears in their tiles (tubes: u round, v along; the round parts: u the angle, v the "
           "latitude)" % S.CENTER[2],
    "uv1": "TEXCOORD_1 of tiggy_body = front planar projection in meters, origin at the mouth: (x, z - %.3f)"
           % S.MOUTH_Z,
    "color_0_body": {"R": "AO (16 BVH rays, 0.15 m)", "G": "convexity, 0.5 flat, 1 a ridge, 0 a crease",
                     "B": "height over the body, 0 at its bottom (z %.3f), 1 at its top (z %.3f)" % (
                         S.BODY_BOTTOM, S.HEAD_TOP),
                     "A": "face: 1 on the face plate round the eyes and over the muzzle (fur kept smooth there)"},
    "color_0_parts": "(AO, thickness, part id, along): part id 0.125 the arms, 0.375 the legs, 0.625 the tail, "
                     "0.875 the ears; along 0 at the tail's root to 1 at its tip (the puff of ctrl_tail.y grows "
                     "toward the tip), 0 at the ear's base to 1 at its tip (where light shows through it)",
    "color_0_other": "eyes (1, thickness, 0, 1); nose and whiskers (1, 1, 0, 1); the pebble (shade, 0.5, 0, 1)",
}
