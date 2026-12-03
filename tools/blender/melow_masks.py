"""Melow's COLOR_0 vertex data and melow_masks.png: one atlas for the rind, the stem, the leaf, the brows and
the limbs (melow_geo.TILES).

The body's channels: R the stripes (a watermelon's dark wavy bands from the stem to the blossom end; the
sutures of the others, their colour the variant's), G the blush (the cheeks), B the netting (a cantaloupe's
raised net), A the speckles (tiny pale flecks). Every variant has every channel painted: its colours decide
what shows (a stripe or a net the colour of the rind is not there). The leaf's tile: R its veins; the feet's:
B the soles.
"""

import math

import numpy as np

import melow_geo as G
import melow_spec as S
from jelly_masks import _set_color, smoothstep, vertex_ao, vertex_thickness

MASK_W, MASK_H = 1024, 1024
PART_ID = {"melow_arms": 0.125, "melow_hands": 0.25, "melow_legs": 0.375, "melow_stem": 0.625, "melow_leaf": 0.75,
           "melow_brows": 0.875}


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
    return np.clip(0.5 + h / 0.002, 0.0, 1.0)


def build_vertex_colors(parts):
    rng = np.random.default_rng(7)
    body = parts["melow_body"]
    # not the eye lenses nor the glasses: a shade baked from them would stay on the rind when they move
    occluders = [parts[n] for n in ("melow_body", "melow_stem", "melow_leaf", "melow_arms", "melow_hands",
                                    "melow_legs")]
    bvh_all = G.bvh_of(occluders)
    ao = vertex_ao(body, bvh_all, rng)
    conv = _convexity(body)
    p = G.ANALYTIC["melow_body"]["p"]
    height = np.clip((p[:, 2] - S.BODY_BOTTOM) / (S.HEAD_TOP - S.BODY_BOTTOM), 0.0, 1.0)
    _set_color(body, np.stack([ao, conv, height, S.face_weight(p)], axis=1))
    stats = {"melow_body": {"ao_min": float(ao.min()), "ao_mean": float(ao.mean()),
                            "convexity_min": float(conv.min()), "convexity_max": float(conv.max())}}
    for name in ("melow_eye_L", "melow_eye_R"):
        ob = parts[name]
        n = len(ob.data.vertices)
        t = vertex_thickness(ob, G.bvh_of([ob]))
        _set_color(ob, np.stack([np.ones(n), t, np.zeros(n), np.ones(n)], axis=1))
    for name in ("melow_arms", "melow_hands", "melow_legs", "melow_stem", "melow_leaf", "melow_brows"):
        ob = parts[name]
        n = len(ob.data.vertices)
        t = vertex_thickness(ob, G.bvh_of([ob])) if name != "melow_leaf" else np.full(n, 0.1)
        a = vertex_ao(ob, bvh_all, rng, rays=12, max_d=0.06)
        along = np.zeros(n)
        if name == "melow_stem":
            along = G.ANALYTIC["melow_stem"]["info"][:, 0]
        elif name == "melow_leaf":
            along = G.ANALYTIC["melow_leaf"]["info"][:, 0]
        elif name == "melow_hands":
            along = G.ANALYTIC["melow_hands"]["info"][:, 1] / 4.0
        _set_color(ob, np.stack([a, t, np.full(n, PART_ID[name]), along], axis=1))
        stats[name] = {"ao_min": float(a.min()), "ao_mean": float(a.mean())}
    fr = parts["melow_glasses_frame"]
    n = len(fr.data.vertices)
    _set_color(fr, np.stack([np.ones(n), np.ones(n), G.ANALYTIC["melow_glasses_frame"]["part"], np.ones(n)], axis=1))
    ln = parts["melow_glasses_lens"]
    n = len(ln.data.vertices)
    _set_color(ln, np.ones((n, 4)))
    jb = parts["melow_juice"]
    co = np.array([tuple(v.co) for v in jb.data.vertices])
    n = len(co)
    nb = G.ANALYTIC["melow_juice"]["n_box"]
    straw = (np.arange(n) >= nb).astype(float)
    zrel = (co[:, 2] - S.JUICE_REST[2]) / S.JUICE_SIZE[2]
    label = ((np.abs(zrel) < 0.18) * (1.0 - straw)).astype(float)
    shade = 0.78 + 0.22 * np.clip(zrel + 0.5, 0.0, 1.0)
    _set_color(jb, np.stack([shade, straw, label, np.ones(n)], axis=1))
    return stats


# ---------------------------------------------------------------- painting helpers
def _band(dist, half, aa):
    """Coverage of a band of half-width `half` at distance `dist` from its centreline (aa soft edge)."""
    return smoothstep(half + aa, half - aa, dist) * (half > 1e-5)


def _hash3(i, j, k):
    """A stable pseudo-random 0..1 per integer cell."""
    h = np.sin(i * 127.1 + j * 311.7 + k * 74.7) * 43758.5453
    return h - np.floor(h)


def _cells(p, scale):
    """Distance to the nearest and second nearest jittered cell point (a 3D Voronoi) at `scale` cells a meter."""
    q = p * scale
    base = np.floor(q)
    d1 = np.full(q.shape[:-1], 9.0)
    d2 = np.full(q.shape[:-1], 9.0)
    for di in (-1, 0, 1):
        for dj in (-1, 0, 1):
            for dk in (-1, 0, 1):
                c = base + np.array([di, dj, dk])
                jit = np.stack([_hash3(c[..., 0], c[..., 1], c[..., 2]),
                                _hash3(c[..., 1] + 17.0, c[..., 2], c[..., 0]),
                                _hash3(c[..., 2] + 31.0, c[..., 0], c[..., 1])], axis=-1)
                d = np.linalg.norm(q - (c + 0.15 + 0.7 * jit), axis=-1)
                d2 = np.where(d < d1, d1, np.minimum(d2, d))
                d1 = np.minimum(d1, d)
    return d1 / scale, d2 / scale


STRIPES = 16                 # a watermelon's bands round it


def _stripes(p):
    """A watermelon's dark wavy bands, stem to blossom end: wider round the middle, ragged edged, joined near
    the poles."""
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    a = np.arctan2(y, x)
    zn = np.clip((z - S.BODY_C[2]) / S.BODY_R[2], -1.0, 1.0)
    lat = np.arcsin(zn)
    wav = 0.10 * np.sin(5.0 * lat + 1.3) + 0.05 * np.sin(13.0 * lat + 0.4 * np.cos(3.0 * a))
    t = (a + wav) * STRIPES / (2.0 * math.pi)
    dd = np.abs(t - np.round(t))                          # 0 on a band's centre, 0.5 between two
    rag = 0.05 * np.sin(61.0 * z + 9.0 * a) * np.sin(43.0 * x - 37.0 * y)
    half = 0.25 + 0.06 * np.cos(lat) + rag
    bands = _band(dd, half, 0.035)
    polar = smoothstep(0.86, 0.97, np.abs(zn))           # the dark cap round the stem and the blossom ends
    return np.clip(np.maximum(bands, polar * 0.85), 0.0, 1.0)


def _netting(p):
    """A cantaloupe's net: raised pale ridges between small cells, finer and denser near the poles."""
    d1, d2 = _cells(p, 70.0)
    edge = d2 - d1
    ridge = 1.0 - smoothstep(0.0016, 0.0042, edge)
    d1b, d2b = _cells(p + 0.37, 140.0)
    fine = (1.0 - smoothstep(0.0006, 0.0018, d2b - d1b)) * 0.55
    return np.clip(np.maximum(ridge, fine), 0.0, 1.0)


def _speckles(p):
    """Tiny pale flecks, sparse."""
    d1, _ = _cells(p + 1.7, 95.0)
    q = np.floor((p + 1.7) * 95.0)
    keep = _hash3(q[..., 0] + 5.0, q[..., 1], q[..., 2]) > 0.55
    r = 0.0016 + 0.0010 * _hash3(q[..., 2], q[..., 0] + 3.0, q[..., 1])
    return (1.0 - smoothstep(r * 0.6, r, d1)) * keep


def paint_body(U, V):
    d = S.uv_to_dirs(U, V)
    p, _ = S.march(d)
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    face = S.face_weight(p)
    # R: stripes, joined to the sutures (a watermelon's bands; the others' faint ribs)
    R = _stripes(p) * (1.0 - 0.35 * face)
    # B: the netting, thinned over the face by a long soft gradient (a faint net stays under it: no patch with
    # an edge), and out of the dimples
    zn = (z - S.BODY_C[2]) / S.BODY_R[2]
    e = np.sqrt((x / 0.235) ** 2 + ((z - 0.500) / 0.150) ** 2)
    front = np.clip((-y - 0.04) / 0.20, 0.0, 1.0)
    thin = (1.0 - smoothstep(0.35, 1.45, e)) * front
    B = _netting(p) * (1.0 - 0.6 * thin) * (1.0 - smoothstep(0.93, 0.99, np.abs(zn)))
    # A: speckles, off the face
    A = _speckles(p) * (1.0 - face)
    # G: the cheeks
    Gc = np.zeros(x.shape)
    for sx in (1.0, -1.0):
        eg = np.sqrt(((x - sx * S.CHEEK_X) / (S.CHEEK_W / 2)) ** 2 + ((z - S.CHEEK_Z) / (S.CHEEK_H / 2)) ** 2)
        Gc = np.maximum(Gc, 1.0 - smoothstep(0.45, 1.0, eg))
    Gc *= (y < -0.05)
    return np.stack([R, Gc, B, A], axis=-1)


def paint_leaf(u, v):
    """The veins: a midrib and side veins sweeping toward the tip."""
    out = np.zeros(u.shape + (4,))
    w = 2.0 * u - 1.0                      # across, -1..1
    s = v                                  # base to tip
    mid = _band(np.abs(w), 0.06 * (1.0 - 0.6 * s), 0.03)
    side = np.zeros(u.shape)
    for k in range(5):
        s0 = 0.12 + 0.16 * k
        centre = s0 + 0.32 * np.abs(w)     # each vein runs out and toward the tip
        side = np.maximum(side, _band(np.abs(s - centre), 0.012, 0.01) * (np.abs(w) < 0.9) * (np.abs(w) > 0.05))
    out[..., 0] = np.clip(np.maximum(mid, side * 0.8), 0.0, 1.0)
    return out


def paint_foot(u, v):
    """The soles (B), a lighter band round the bottom of each little shoe."""
    out = np.zeros(u.shape + (4,))
    zn = 2.0 * v - 1.0
    out[..., 2] = smoothstep(-0.35, -0.55, zn)
    return out


PAINTERS = {"leaf": paint_leaf, "foot": paint_foot}


def paint_masks():
    img = np.zeros((MASK_H, MASK_W, 4), dtype=np.float32)
    cols = (np.arange(MASK_W) + 0.5) / MASK_W
    rows = (np.arange(MASK_H) + 0.5) / MASK_H
    for tile, (u0, v0, u1, v1) in G.TILES.items():
        c0, c1 = int(round(u0 * MASK_W)), int(round(u1 * MASK_W))
        r0, r1 = int(round(v0 * MASK_H)), int(round(v1 * MASK_H))
        U, V = np.meshgrid((cols[c0:c1] - u0) / (u1 - u0), (rows[r0:r1] - v0) / (v1 - v0))
        if tile == "body":
            # in bands of rows: the cell noise is memory hungry
            for a in range(0, r1 - r0, 64):
                img[r0 + a:r0 + a + 64, c0:c1] = paint_body(U[a:a + 64], V[a:a + 64])
        elif tile in PAINTERS:
            img[r0:r1, c0:c1] = PAINTERS[tile](U, V)
    return np.clip(img, 0.0, 1.0)


def save_mask_image(img, path):
    import os

    import bpy
    name = "melow_masks"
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
    "file": "melow_masks.png",
    "size": [MASK_W, MASK_H],
    "format": "RGBA 8-bit, non-colour, an atlas sampled with TEXCOORD_0 (melow_body with M_body; melow_arms, "
              "melow_hands, melow_legs with M_feet; melow_stem with M_stem, melow_leaf with M_leaf, melow_brows with "
              "M_brow), linear filtering",
    "channels": {
        "R": "the body: stripes, palette slot stripe: %d dark wavy bands from the stem to the blossom end with "
             "ragged edges and a dark cap round each end (a watermelon's); on a variant whose stripe is close to "
             "its rind they are a faint mottling. The leaf's tile: its veins (a darker tone of the leaf)" % STRIPES,
        "G": "the body: cheeks, two soft ellipses %.3f x %.3f m at x = +-%.3f, z = %.3f (front), the blush, palette "
             "slot cheek, scaled by ctrl_fx.x" % (S.CHEEK_W, S.CHEEK_H, S.CHEEK_X, S.CHEEK_Z),
        "B": "the body: netting, palette slot net: a cantaloupe's raised net of small cells, faded over the face "
             "and in the dimples (the shader may lift it a little: a ridge); where net equals rind it is not seen. "
             "The feet's tile: the soles (a lighter tone of the limbs)",
        "A": "the body: speckles, tiny pale flecks off the face: the rind mixed %.2f toward fixed.speckle"
             % S.SPECKLE_MIX,
        "base": "where R, B and A are 0: the rind (palette slot rind); the arms, hands, legs and feet the limb "
                "colour, the stem and the brows the stem colour, the leaf the leaf colour",
    },
    "tiles": {k: list(v) for k, v in G.TILES.items()},
    "uv0": "an atlas (tiles in Blender UV, V 0 at the bottom row): the body in the lower half, U = ((theta - "
           "90deg) mod 360)/360 with theta the angle round +Z from +X (the seam down its back), V = (latitude from "
           "the bottom pole)/180 / 2, from (0, 0, %.2f); the leaf (u across, v base to tip), stem, arms, hands, "
           "legs, feet and brows in their tiles (tubes: u round, v along; the round parts: u the angle, v the "
           "latitude)" % S.CENTER[2],
    "uv1": "TEXCOORD_1 of melow_body = front planar projection in meters, origin at the mouth: (x, z - %.3f); of "
           "melow_glasses_lens = (x, z - %.3f) meters across both lenses at rest (a sweep of light runs along x)"
           % (S.MOUTH_Z, S.GL_Z),
    "color_0_body": {"R": "AO (16 BVH rays, 0.15 m)", "G": "convexity, 0.5 flat, 1 a ridge, 0 a crease (the ribs)",
                     "B": "height over the body, 0 at its bottom (z %.3f), 1 at its top (z %.3f)" % (
                         S.BODY_BOTTOM, S.HEAD_TOP),
                     "A": "face: 1 over the face round the glasses, cheeks and mouth (the rind kept smooth there)"},
    "color_0_parts": "(AO, thickness, part id, along): part id 0.125 the arms, 0.25 the hands, 0.375 the legs and "
                     "feet, 0.625 the stem, 0.75 the leaf, 0.875 the brows; along 0 at the stem's root to 1 at its "
                     "tip, 0 at the leaf's base to 1 at its tip, the hands' finger (0 the palm, 0.25 thumb, 0.5 "
                     "index, 0.75 middle, 1 pinky)",
    "color_0_glasses": "the frame (1, 1, part, 1): part 0 the rims, 0.5 the bridge, 1 the hinges and the temples; the "
                       "lenses (1, 1, 1, 1)",
    "color_0_other": "eyes (1, thickness, 0, 1); the juice box (shade, straw, label, 1): G 1 on the straw, B 1 on "
                     "the label band round the box",
}
