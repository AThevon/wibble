"""Caillou's COLOR_0 vertex data and caillou_masks.png (the regions the shader tells apart)."""

import numpy as np

import caillou_geo as G
import caillou_spec as S
from jelly_masks import _set_color, smoothstep, vertex_ao, vertex_thickness

MASK_W, MASK_H = 1024, 512


def _convexity(ob):
    """How much each vertex stands out of its ring of neighbours (0.5 flat, 1 a ridge, 0 a crease)."""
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


def shell_normals(points):
    """The plain shell's outward normal (Blender space) under each of `points` (n, 3), from the analytic
    surface along the direction from the shell's centre."""
    d = points - np.array([0.0, 0.0, S.ZC])
    d /= np.linalg.norm(d, axis=1)[:, None]
    up = np.where(np.abs(d[:, 2:3]) < 0.9, np.array([[0.0, 0.0, 1.0]]), np.array([[1.0, 0.0, 0.0]]))
    t1 = np.cross(d, up)
    t1 /= np.linalg.norm(t1, axis=1)[:, None]
    t2 = np.cross(d, t1)

    def at(v):
        return G.surface_eval(v / np.linalg.norm(v, axis=1)[:, None])[0]

    e = 1e-3
    p0 = at(d)
    n = np.cross(at(d + e * t1) - p0, at(d + e * t2) - p0)
    n /= np.linalg.norm(n, axis=1)[:, None]
    return np.where((n * d).sum(axis=1)[:, None] < 0.0, -n, n)


def build_vertex_colors(parts):
    rng = np.random.default_rng(7)
    body = parts["caillou_body"]
    occluders = [parts[n] for n in ("caillou_body", "caillou_crystals", "caillou_arms", "caillou_legs",
                                    "caillou_eye_L", "caillou_eye_R")]
    bvh_all = G.bvh_of(occluders)
    # the shell's own AO leaves the eye lenses out: no dark ring round a shut eye (the eye shader seats an
    # open one with its own rim)
    ao = vertex_ao(body, G.bvh_of([parts[n] for n in ("caillou_body", "caillou_crystals", "caillou_arms",
                                                      "caillou_legs")]), rng)
    conv = _convexity(body)
    a = G.ANALYTIC["caillou_body"]
    height = np.clip((a["z"] - 0.115) / (0.675 - 0.115), 0.0, 1.0)
    near = 1.0 - smoothstep(1.0, 2.2, a["k"])
    _set_color(body, np.stack([ao, conv, height, near], axis=1))
    stats = {"caillou_body": {"ao_min": float(ao.min()), "ao_mean": float(ao.mean()),
                              "convexity_min": float(conv.min()), "convexity_max": float(conv.max())}}
    cr = parts["caillou_crystals"]
    info = G.ANALYTIC["caillou_crystals"]["info"]
    count = len(S.CRYSTAL_GEOM)
    assert len(info) == len(cr.data.vertices), "crystal vertex data out of step"
    _set_color(cr, np.stack([info[:, 2], (info[:, 0] + 0.5) / count, info[:, 1], np.ones(len(info))], axis=1))
    for name in ("caillou_eye_L", "caillou_eye_R", "caillou_arms", "caillou_legs"):
        ob = parts[name]
        n = len(ob.data.vertices)
        t = vertex_thickness(ob, G.bvh_of([ob]))
        ao_part = vertex_ao(ob, bvh_all, rng, max_d=0.06) if name in ("caillou_arms", "caillou_legs") \
            else np.ones(n)
        b, a = np.zeros(n), np.ones(n)
        if name.startswith("caillou_eye_"):
            # the shell's normal under each lens vertex, glTF x and y (Blender x and z) as 0.5 + 0.5 n: the
            # lids lie flush with the stone, lit as it is across the lens (shaders/creature.metal)
            mw = ob.matrix_world
            under = shell_normals(np.array([tuple(mw @ v.co) for v in ob.data.vertices]))
            b, a = 0.5 + 0.5 * under[:, 0], 0.5 + 0.5 * under[:, 2]
        _set_color(ob, np.stack([ao_part, t, b, a], axis=1))
    # the pebble rests inside the shell: its own occlusion only, a little darker underneath
    pb = parts["caillou_pebble"]
    z = np.array([v.co.z for v in pb.data.vertices])
    lo = 0.72 + 0.28 * np.clip((z - z.min()) / max(1e-6, z.max() - z.min()), 0.0, 1.0)
    n = len(lo)
    _set_color(pb, np.stack([lo, np.full(n, 0.5), np.zeros(n), np.ones(n)], axis=1))
    return stats


# ---------------------------------------------------------------- mask texture
def speckle_layout():
    """(x, y, z, diameter, strength) of each speckle on the shell, seeded, off the face and the geode."""
    rng = np.random.default_rng(5)
    out = []
    tries = 0
    while len(out) < S.SPECKLE_COUNT:
        tries += 1
        assert tries < 20000, "speckle layout does not converge"
        d = rng.normal(size=3)
        d /= np.linalg.norm(d)
        p, _, k = G.surface_eval(d[None, :])
        x, y, z = p[0]
        if k[0] < 1.3:
            continue
        if y < -0.10 and abs(x) < 0.27 and 0.30 < z < 0.54:
            continue   # the face: eyes, mouth and cheeks stay clean
        if z < 0.13:
            continue
        diam = rng.uniform(*S.SPECKLE_D)
        strength = rng.uniform(0.45, 1.0)
        if any((x - o[0]) ** 2 + (y - o[1]) ** 2 + (z - o[2]) ** 2 < (0.6 * (diam + o[3])) ** 2 for o in out):
            continue
        out.append((x, y, z, diam, strength))
    return out


def paint_masks():
    cols = (np.arange(MASK_W) + 0.5) / MASK_W
    rows = (np.arange(MASK_H) + 0.5) / MASK_H
    U, V = np.meshgrid(cols, rows)        # (H, W); row 0 = V near 0 (Blender bottom row)
    d = G.uv_to_dirs(U, V)
    p, _, k = G.surface_eval(d)
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    p2, _, _ = G.surface_eval(G.uv_to_dirs(U + 1.0 / MASK_W, V))
    p3, _, _ = G.surface_eval(G.uv_to_dirs(U, V + 1.0 / MASK_H))
    texel = np.maximum(np.linalg.norm(p2 - p, axis=-1), np.linalg.norm(p3 - p, axis=-1))
    beta = k * S.GEODE_ALPHA_DEG
    lo, hi = S.RIM_BAND_DEG
    R = smoothstep(lo, lo + 1.5, beta) * smoothstep(hi, hi - 1.5, beta)
    A = 1.0 - smoothstep(lo - 1.5, lo + 1.0, beta)
    front = y < 0.0
    Gc = np.zeros_like(x)
    for sx in (1.0, -1.0):
        e = np.sqrt(((x - sx * S.CHEEK_X) / (S.CHEEK_W / 2)) ** 2 + ((z - S.CHEEK_Z) / (S.CHEEK_H / 2)) ** 2)
        Gc = np.maximum(Gc, 1.0 - smoothstep(0.55, 1.0, e))
    Gc *= front
    B = np.zeros_like(x)
    w = 1.5 * texel
    for sxp, syp, szp, diam, strength in speckle_layout():
        dist = np.sqrt((x - sxp) ** 2 + (y - syp) ** 2 + (z - szp) ** 2)
        cov = np.clip((diam / 2 - dist) / w + 0.5, 0.0, 1.0) * strength
        B = np.maximum(B, cov)
    return np.stack([R, Gc, B, A], axis=-1).astype(np.float32)


def save_mask_image(img, path):
    import os

    import bpy
    name = "caillou_masks"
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
    "file": "caillou_masks.png",
    "size": [MASK_W, MASK_H],
    "format": "RGBA 8-bit, non-colour, sampled with TEXCOORD_0 of caillou_body (linear filtering)",
    "channels": {
        "R": "rim: the agate band round the geode's cut, from %.1f to %.1f degrees off the geode axis (the "
             "inner wall and the lip), palette slot rim" % S.RIM_BAND_DEG,
        "G": "cheeks: two soft ellipses %.3f x %.3f m at x = +-%.3f, z = %.3f (front), the blush, palette slot "
             "cheek, scaled by ctrl_fx.x" % (S.CHEEK_W, S.CHEEK_H, S.CHEEK_X, S.CHEEK_Z),
        "B": "speckles: %d faint dots (6 to 14 mm, strength 0.45 to 1 baked into the value), none on the face "
             "or in the geode, palette slot speckle" % S.SPECKLE_COUNT,
        "A": "cavity: the geode's bowl, 1 deep inside, 0 from the agate band out, palette slot cavity; "
             "ctrl_fx.z lights it from within",
    },
    "uv0": "U = ((theta - 270deg) mod 360)/360 with theta the angle round +X (0 at +Y, 90 at +Z, 270 at -Z: "
           "the seam under the belly); V = phi/180, phi the angle from +X (V 0 at the creature's left pole, "
           "1 at its right pole, both under the arms)",
    "uv1": "TEXCOORD_1 = front planar projection in meters, origin at the mouth: (x, z - %.3f)" % S.MOUTH_Z,
    "color_0_body": {"R": "AO (16 BVH rays, 0.15 m)", "G": "convexity, 0.5 flat, 1 a ridge (the lip), 0 a crease",
                     "B": "height over the shell, 0 at its bottom (z 0.115), 1 at its top (z 0.675)",
                     "A": "geode proximity: 1 inside the opening, falling to 0 at 2.2 times its half angle "
                          "(where the crystals' light spills on the stone)"},
    "color_0_crystals": {"R": "facet shade, a fixed random 0..1 per facet (sparkle)",
                         "G": "crystal id: (i + 0.5) / %d, i in caillou_spec.CRYSTALS order" % len(S.CRYSTALS),
                         "B": "along the crystal: 0 at its foot, 1 at its point", "A": "1"},
    "color_0_parts": "(AO, thickness, 0, 1): AO 1 on the eyes; the arms and legs darken where they meet the "
                     "shell (0.06 m rays); on the eyes B and A carry the shell's normal under each vertex, glTF x "
                     "and y as 0.5 + 0.5 n (its lids lie flush with the stone)",
}
