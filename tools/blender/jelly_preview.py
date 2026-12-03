"""EEVEE stand-in previews and render-based validation (docs/creature.md).

The stand-in is not the real look: the Metal shaders own it. It exists so proportions,
silhouette, face readability, weights and clip timing can be judged from PNGs.
Faces are painted per frame in numpy from the ctrl data bones (a small software copy of 3.6 and 3.7).
"""

import math
import os
import shutil

import bpy
import numpy as np
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

import jelly_spec as S
import jelly_validate as VA
from creature_sheet import (BG_DARK, BG_LIGHT, load_png, over_bg, render_sequences, save_png, sheet,  # noqa: F401
                            strip_frames, upscale)

EYE_W, EYE_H = 160, 200
MOUTH_PX, MOUTH_M = 256, 0.12
FLASH = {"eat_berry": "#FF5C8A", "recolor_wash": "#9CCB8A", "surprised_pop": "#FFFFFF"}


def srgb(h):
    return np.array(S.hex_to_srgb(h))


def sstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3 - 2 * t)


# ================================================================ face painting
def _seg_dist(px, py, pts):
    d = np.full(px.shape, 1e9)
    for (x0, y0), (x1, y1) in zip(pts[:-1], pts[1:]):
        vx, vy = x1 - x0, y1 - y0
        L2 = vx * vx + vy * vy + 1e-12
        t = np.clip(((px - x0) * vx + (py - y0) * vy) / L2, 0, 1)
        d = np.minimum(d, np.hypot(px - (x0 + t * vx), py - (y0 + t * vy)))
    return d


# Eye units (written to meta.json for the Metal shader): every radius and centre is in lens space,
# UV 0..1 mapped to -1..1 on each axis, so 1.0 = half the lens width horizontally and half the lens
# height vertically (circles follow the lens oval).
EYE_UNITS = {
    "space": "lens half-width, UV 0..1 -> -1..1 on each axis (1 = half the lens width / height)",
    "iris_radius": 0.80, "limbal_ring_width": 0.08,
    "pupil_radius": 0.42, "pupil_range": [0.26, 0.62], "pupil_wide": 0.26,
    "gaze_offset": "iris and pupil centre = 0.4 * (gaze x, gaze y)",
    "highlight_big": {"center": [-0.30, 0.32], "radius": 0.30},
    "highlight_small": {"center": [0.24, -0.22], "radius": 0.12},
    "highlight_wide_extra": {"center": [0.36, 0.34], "radius": 0.09},
    "sparkle_star": {"center": [-0.30, 0.32], "outer_radius": 0.34, "inner_radius": 0.12, "points": 4},
    "wet_dots": {"count": 3, "radius": 0.07, "x": [-0.32, 0.0, 0.32], "height_above_lower_lid": 0.14,
                 "driven_by": "ctrl_gaze z (0..1)"},
    "lid_line_width": 0.04,
}


def _star(X, Y, cx, cy, ro, ri, aa):
    """Coverage of a 4-point star with straight edges (outer points up, down, left, right)."""
    hx, hy = X - cx, Y - cy
    th = np.mod(np.arctan2(hy, hx), math.pi / 2)        # fold into one quarter
    th = np.where(th > math.pi / 4, math.pi / 2 - th, th)  # 0 at an outer point, pi/4 at an inner corner
    # edge from (ro, 0) to (ri cos 45, ri sin 45): radius of the edge along the ray at angle th
    px, py = ro, 0.0
    qx, qy = ri * math.cos(math.pi / 4), ri * math.sin(math.pi / 4)
    ex, ey = qx - px, qy - py
    c, s_ = np.cos(th), np.sin(th)
    t = (px * ey - py * ex) / (c * ey - s_ * ex)
    rr = np.hypot(hx, hy)
    return sstep(t + aa, t - aa, rr)


def jelly_face_colors():
    return {"lid": srgb(S.PALETTE["body"][1]), "ink": srgb(S.FIXED_COLORS["pupil"]),
            "cream": srgb(S.FIXED_COLORS["sclera"]), "iris_L": srgb(S.PALETTE["iris_left"][1]),
            "iris_R": srgb(S.PALETTE["iris_right"][1]), "plum": srgb(S.FIXED_COLORS["mouth_interior"]),
            "tongue": srgb(S.PALETTE["cheek"][1]) * 0.9, "mouth_w": S.MOUTH_W}


def paint_eye(ctrl, side, frame, colors=None):
    """One eye lens as the shader draws it; colors (lid, ink, cream, iris_L, iris_R) default to the jelly's."""
    colors = colors or jelly_face_colors()
    gx, gy, wet = ctrl["gaze"]
    pupil_scale = ctrl["pupil"]
    up, low, shape = ctrl["lid_" + side]
    tilt = ctrl["tilt_" + side]
    shape = int(round(shape))
    xs = (np.arange(EYE_W) + 0.5) / EYE_W * 2 - 1
    ys = (np.arange(EYE_H) + 0.5) / EYE_H * 2 - 1
    X, Y = np.meshgrid(xs, ys)  # row 0 = bottom (Blender pixel order)
    aa = 2.0 / EYE_W * 1.2
    body = colors["lid"]
    ink = colors["ink"]
    cream = colors["cream"]
    iris_c = colors["iris_" + side]
    img = np.ones((EYE_H, EYE_W, 3)) * cream

    def over(color, cov):
        nonlocal img
        cov = np.clip(cov, 0, 1)[..., None]
        img = img * (1 - cov) + np.asarray(color) * cov

    E = EYE_UNITS
    if shape in (0, 4, 5):
        # lens space [-1, 1] on each axis for every radius and centre (EYE_UNITS)
        cx, cy = 0.4 * gx, 0.4 * gy
        d = np.hypot(X - cx, Y - cy)
        r_iris = E["iris_radius"]
        rel = np.clip(d / r_iris, 0, 1)
        col = iris_c[None, None, :] * (1 - 0.30 * rel[..., None] ** 2)
        lower = sstep(0.1, -0.5, Y - cy)[..., None]
        col = col * (1 - 0.25 * lower) + 0.25 * lower * np.minimum(1, iris_c * 1.25)
        cov = sstep(r_iris + aa, r_iris - aa, d)
        img = img * (1 - cov[..., None]) + col * cov[..., None]
        ring = sstep(r_iris - E["limbal_ring_width"] - aa, r_iris - E["limbal_ring_width"] + aa, d) * cov
        over(iris_c * 0.92 * 0.7, ring * 0.6)
        lo, hi = E["pupil_range"]
        rp = E["pupil_wide"] if shape == 4 else float(np.clip(E["pupil_radius"] * pupil_scale, lo, hi))
        over(ink, sstep(rp + aa, rp - aa, d))
        # highlights fixed in view space
        (bx, by), br = E["highlight_big"]["center"], E["highlight_big"]["radius"]
        if shape == 5:
            st = E["sparkle_star"]
            over(cream, _star(X, Y, st["center"][0], st["center"][1], st["outer_radius"], st["inner_radius"], aa))
        else:
            over(cream, sstep(br + aa, br - aa, np.hypot(X - bx, Y - by)))
        (sx_, sy_), sr = E["highlight_small"]["center"], E["highlight_small"]["radius"]
        over(cream, sstep(sr + aa, sr - aa, np.hypot(X - sx_, Y - sy_)))
        if shape == 4:
            (wx, wy), wr = E["highlight_wide_extra"]["center"], E["highlight_wide_extra"]["radius"]
            over(cream, sstep(wr + aa, wr - aa, np.hypot(X - wx, Y - wy)))
    elif shape == 3:
        th = np.arctan2(Y, X)
        r = np.hypot(X, Y)
        best = np.full(X.shape, 1e9)
        for k in range(4):
            rk = 0.06 + 0.13 * ((th + math.pi) / (2 * math.pi) + k)
            best = np.minimum(best, np.abs(r - rk))
        over(ink, sstep(0.05 + aa, 0.05 - aa, best) * (r < 0.62))
    # lids
    lid = body * 0.92
    if shape in (1, 2):
        img[:] = lid
        if shape == 1:
            xs_ = np.linspace(-0.6, 0.6, 40)
            pts = [(x, 0.30 - 0.85 * x * x) for x in xs_]
        else:
            xs_ = np.linspace(-0.62, 0.62, 40)
            pts = [(x, -0.02 - 0.32 * (1 - (x / 0.62) ** 2)) for x in xs_]
        over(ink, sstep(0.04 + aa, 0.04 - aa, _seg_dist(X, Y, pts)))
    else:
        ct, st = math.cos(tilt), math.sin(tilt)
        Yr = -st * X + ct * Y
        yu = 1 - 2 * up
        yl = -1 + 2 * low
        over(img * 0.92, sstep(yu - 0.25, yu, Yr) * (up > 0.01))   # soft shadow under the lid
        over(lid, sstep(yu - aa, yu + aa, Yr))
        over(lid, sstep(yl + aa, yl - aa, Yr))
        if up > 0.02:
            over(body * 0.55, sstep(0.02 + aa, 0.02 - aa, np.abs(Yr - yu)))
        if low > 0.02:
            over(body * 0.55, sstep(0.02 + aa, 0.02 - aa, np.abs(Yr - yl)))
        if wet > 0.02 and shape in (0, 4, 5):
            # wet look (docs/creature.md): a second highlight row of three dots along the lower lid
            wd = E["wet_dots"]
            yd = yl + wd["height_above_lower_lid"]
            for xd in wd["x"]:
                over(cream, sstep(wd["radius"] + aa, wd["radius"] - aa, np.hypot(X - xd, Yr - yd)) * min(1.0, wet))
    return np.concatenate([img, np.ones((EYE_H, EYE_W, 1))], axis=-1)


MOUTH_CURVE = ("shape 0 arc sag in meters, signed (+ smile, - frown): depth = 0.008 + 0.010 * z for z >= 0, "
               "0.008 + 0.024 * z for z < 0, clamped to -0.012..0.014; flat at z = -0.33. The arc is "
               "y(x) = -depth * (1 - (x / hw)^2) + 0.4 * depth, hw = half width = 0.5 * MOUTH_W * (1 + 0.35 * z)")


def mouth_curve(wz):
    d = 0.008 + (0.010 if wz >= 0 else 0.024) * wz
    return float(np.clip(d, -0.012, 0.014))


def paint_mouth(ctrl, frame, colors=None):
    colors = colors or jelly_face_colors()
    shape, op, wz = ctrl["mouth"]
    shape = int(round(shape))
    if shape == 5:
        shape = 0 if (frame // 2.5) % 2 == 0 else 1
        op = max(op, 0.3)
    m = (np.arange(MOUTH_PX) + 0.5) / MOUTH_PX * MOUTH_M - MOUTH_M / 2
    X, Y = np.meshgrid(m, m)
    aa = MOUTH_M / MOUTH_PX * 1.2
    sw = 0.003  # half of the 0.006 m stroke
    w = colors["mouth_w"] * (1 + 0.35 * wz)
    ink = colors["ink"]
    plum = colors["plum"]
    tongue = colors["tongue"]
    col = np.zeros((MOUTH_PX, MOUTH_PX, 3))
    alpha = np.zeros((MOUTH_PX, MOUTH_PX))

    def over(c, cov):
        nonlocal col, alpha
        cov = np.clip(cov, 0, 1)
        col = col * (1 - cov[..., None]) + np.asarray(c) * cov[..., None]
        alpha = np.maximum(alpha, cov)

    def stroke(pts):
        over(ink, sstep(sw + aa, sw - aa, _seg_dist(X, Y, pts)))

    def filled_ellipse(rx, ry, cy=0.0):
        e = np.sqrt((X / rx) ** 2 + ((Y - cy) / ry) ** 2)
        inside = sstep(1 + aa / min(rx, ry), 1 - aa / min(rx, ry), e)
        over(plum, inside)
        over(tongue, inside * sstep(-0.2, -0.6, (Y - cy) / ry))
        ring = np.abs(e - 1) * min(rx, ry)
        over(ink, sstep(sw + aa, sw - aa, ring))

    hw = w / 2
    if shape == 0:
        depth = mouth_curve(wz)   # signed: > 0 smile, < 0 frown
        xs = np.linspace(-hw, hw, 30)
        stroke([(x, -depth * (1 - (x / hw) ** 2) + depth * 0.4) for x in xs])
    elif shape == 1:
        filled_ellipse(0.008 + 0.008 * op, 0.009 + 0.014 * op)
    elif shape == 2:
        xs = np.linspace(-hw * 0.8, hw * 0.8, 40)
        stroke([(x, 0.0025 * math.sin(x / (hw * 0.8) * 3 * math.pi) + 0.006 * wz * (1 - (x / hw) ** 2))
                for x in xs])
    elif shape in (3, 4):
        if shape == 4:
            o = max(op, 0.15)
            filled_ellipse(0.035 * (0.5 + 0.5 * o), 0.045 * o, cy=-0.045 * o * 0.6)
        else:
            depth = 0.008 + 0.018 * op
            top = 0.003
            inside_x = np.abs(X) < hw
            yb = top - depth * np.sqrt(np.clip(1 - (X / hw) ** 2, 0, 1))
            inside = (Y < top) & (Y > yb) & inside_x
            over(plum, inside.astype(float))
            over(tongue, (inside & (Y < top - depth * 0.55)).astype(float))
            xs = np.linspace(-hw, hw, 40)
            stroke([(x, top - depth * math.sqrt(max(0.0, 1 - (x / hw) ** 2))) for x in xs])
            stroke([(-hw, top), (hw, top)])
    elif shape == 6:
        stroke([(-hw * 0.8, 0.0), (hw * 0.8, 0.0)])
    elif shape == 7:
        xs = np.linspace(-0.011, 0.011, 20)
        stroke([(x, -0.003 + 0.007 * (1 - (x / 0.011) ** 2)) for x in xs])
    return np.concatenate([col, alpha[..., None]], axis=-1)


# ================================================================ stage
def _img(name, w, h, colorspace="sRGB", alpha=True):
    if name in bpy.data.images:
        bpy.data.images.remove(bpy.data.images[name])
    im = bpy.data.images.new(name, w, h, alpha=alpha)
    im.colorspace_settings.name = colorspace
    return im


def _principled(m):
    m.use_nodes = True
    nt = m.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return nt, bsdf


def _rgba(h, a=1.0):
    return S.hex_lin(h, a)


class Stage:
    def __init__(self, parts, rig, sockets, clips, clip_data):
        self.parts, self.rig, self.sockets = parts, rig, sockets
        self.clips = {c.name: c for c in clips}
        self.clip_list = clips
        self.data = clip_data
        self.scene = bpy.context.scene
        self.values = {}
        self._materials()
        self._camera_and_lights()

    # ------------------------------------------------------------ materials
    def _materials(self):
        P = S.PALETTE
        masks = bpy.data.images["jelly_masks"]
        self.eye_img = {s: _img("jelly_eye_%s_preview" % s, EYE_W, EYE_H) for s in ("L", "R")}
        self.mouth_img = _img("jelly_mouth_preview", MOUTH_PX, MOUTH_PX)

        def value(nt, name, v):
            n = nt.nodes.new("ShaderNodeValue")
            n.outputs[0].default_value = v
            self.values[name] = n
            return n.outputs[0]

        def mix(nt, a, b, fac):
            n = nt.nodes.new("ShaderNodeMix")
            n.data_type = "RGBA"
            nt.links.new(fac, n.inputs[0]) if not isinstance(fac, float) else None
            if isinstance(fac, float):
                n.inputs[0].default_value = fac
            for idx, src in ((6, a), (7, b)):
                if isinstance(src, tuple):
                    n.inputs[idx].default_value = src
                else:
                    nt.links.new(src, n.inputs[idx])
            return n.outputs[2]

        def math_(nt, op, a, b=None):
            n = nt.nodes.new("ShaderNodeMath")
            n.operation = op
            for idx, src in ((0, a), (1, b)):
                if src is None:
                    continue
                if isinstance(src, (int, float)):
                    n.inputs[idx].default_value = src
                else:
                    nt.links.new(src, n.inputs[idx])
            return n.outputs[0]

        # body
        m = bpy.data.materials["M_body"]
        nt, bsdf = _principled(m)
        uv0 = nt.nodes.new("ShaderNodeUVMap")
        uv0.uv_map = "UV0"
        tex = nt.nodes.new("ShaderNodeTexImage")
        tex.image = masks
        tex.interpolation = "Linear"
        nt.links.new(uv0.outputs[0], tex.inputs[0])
        sep = nt.nodes.new("ShaderNodeSeparateColor")
        nt.links.new(tex.outputs["Color"], sep.inputs[0])
        R, Gc, B = sep.outputs[0], sep.outputs[1], sep.outputs[2]
        A = tex.outputs["Alpha"]
        c = mix(nt, _rgba(P["body"][1]), _rgba(P["lining"][1]), R)
        c = mix(nt, c, _rgba(P["freckle"][1]), B)
        blush = value(nt, "blush", 0.0)
        c = mix(nt, c, _rgba(P["cheek"][1]), math_(nt, "MULTIPLY", math_(nt, "MULTIPLY", Gc, blush), 0.7))
        uv1 = nt.nodes.new("ShaderNodeUVMap")
        uv1.uv_map = "UV1"
        mp = nt.nodes.new("ShaderNodeMapping")
        mp.inputs["Location"].default_value = (0.5, 0.5, 0.0)
        mp.inputs["Scale"].default_value = (1.0 / MOUTH_M, 1.0 / MOUTH_M, 1.0)
        nt.links.new(uv1.outputs[0], mp.inputs[0])
        mt = nt.nodes.new("ShaderNodeTexImage")
        mt.image = self.mouth_img
        mt.extension = "CLIP"
        nt.links.new(mp.outputs[0], mt.inputs[0])
        # only the front face shows the decal
        geo = nt.nodes.new("ShaderNodeNewGeometry")
        sepn = nt.nodes.new("ShaderNodeSeparateXYZ")
        nt.links.new(geo.outputs["True Normal"], sepn.inputs[0])
        front = math_(nt, "LESS_THAN", sepn.outputs[1], -0.3)
        c = mix(nt, c, mt.outputs["Color"], math_(nt, "MULTIPLY", mt.outputs["Alpha"], front))
        nt.links.new(c, bsdf.inputs["Base Color"])
        # freckle glow: uniform level below 1, chase (head + 4-freckle tail) at 1 and above
        lvl = value(nt, "freckle", 0.0)
        fid = math_(nt, "SUBTRACT", math_(nt, "MULTIPLY", A, 13.0), 1.0)
        head = math_(nt, "MULTIPLY", math_(nt, "FRACT", lvl), 12.0)
        d = math_(nt, "FLOORED_MODULO", math_(nt, "SUBTRACT", head, fid), 12.0)
        chase = math_(nt, "MAXIMUM", math_(nt, "SUBTRACT", 1.0, math_(nt, "DIVIDE", d, 4.0)), 0.0)
        is_chase = math_(nt, "GREATER_THAN", lvl, 0.999)
        uni = math_(nt, "MINIMUM", lvl, 1.0)
        level = math_(nt, "ADD", math_(nt, "MULTIPLY", chase, is_chase),
                      math_(nt, "MULTIPLY", uni, math_(nt, "SUBTRACT", 1.0, is_chase)))
        bsdf.inputs["Emission Color"].default_value = _rgba(S.FIXED_COLORS["freckle_glow"])
        nt.links.new(math_(nt, "MULTIPLY", math_(nt, "MULTIPLY", level, B), 1.6),
                     bsdf.inputs["Emission Strength"])
        bsdf.inputs["Roughness"].default_value = 0.5
        bsdf.inputs["Subsurface Weight"].default_value = 0.35
        # the documented radius (0.10, 0.05, 0.08) glows maroon on the thin nubs; bias toward the orchid sss tint
        bsdf.inputs["Subsurface Radius"].default_value = (0.07, 0.04, 0.10)
        bsdf.inputs["Subsurface Scale"].default_value = 0.05
        bsdf.inputs["Coat Weight"].default_value = 0.6
        bsdf.inputs["Coat Roughness"].default_value = 0.15
        bsdf.inputs["Sheen Weight"].default_value = 0.2
        # eyes
        for side in ("L", "R"):
            m = bpy.data.materials["M_eye_" + side]
            nt, bsdf = _principled(m)
            uv = nt.nodes.new("ShaderNodeUVMap")
            uv.uv_map = "UV0"
            t = nt.nodes.new("ShaderNodeTexImage")
            t.image = self.eye_img[side]
            nt.links.new(uv.outputs[0], t.inputs[0])
            nt.links.new(t.outputs["Color"], bsdf.inputs["Base Color"])
            bsdf.inputs["Roughness"].default_value = 0.3
            bsdf.inputs["Coat Weight"].default_value = 0.8
            bsdf.inputs["Coat Roughness"].default_value = 0.08
        # feet and nub tips
        m = bpy.data.materials["M_feet"]
        nt, bsdf = _principled(m)
        bsdf.inputs["Base Color"].default_value = _rgba(P["feet"][1])
        bsdf.inputs["Roughness"].default_value = 0.45
        bsdf.inputs["Coat Weight"].default_value = 0.5
        bsdf.inputs["Coat Roughness"].default_value = 0.2
        # antenna stem
        m = bpy.data.materials["M_antenna_stem"]
        nt, bsdf = _principled(m)
        bsdf.inputs["Base Color"].default_value = _rgba(P["body"][1])
        bsdf.inputs["Subsurface Weight"].default_value = 0.5
        bsdf.inputs["Subsurface Radius"].default_value = (0.07, 0.04, 0.10)
        bsdf.inputs["Subsurface Scale"].default_value = 0.05
        bsdf.inputs["Coat Weight"].default_value = 0.6
        bsdf.inputs["Coat Roughness"].default_value = 0.15
        # antenna loop
        m = bpy.data.materials["M_antenna_loop"]
        nt, bsdf = _principled(m)
        bsdf.inputs["Base Color"].default_value = _rgba(P["loop"][1])
        bsdf.inputs["Subsurface Weight"].default_value = 0.6
        bsdf.inputs["Subsurface Radius"].default_value = (0.10, 0.08, 0.05)
        bsdf.inputs["Subsurface Scale"].default_value = 0.05
        bsdf.inputs["Coat Weight"].default_value = 0.8
        bsdf.inputs["Coat Roughness"].default_value = 0.1
        bsdf.inputs["Emission Color"].default_value = _rgba(P["loop"][1])
        bsdf.inputs["Emission Strength"].default_value = 0.12
        # film
        m = bpy.data.materials["M_film"]
        nt, bsdf = _principled(m)
        try:
            m.surface_render_method = "BLENDED"
        except Exception:
            pass
        uv = nt.nodes.new("ShaderNodeUVMap")
        uv.uv_map = "UV0"
        sepf = nt.nodes.new("ShaderNodeSeparateXYZ")
        nt.links.new(uv.outputs[0], sepf.inputs[0])
        dx = math_(nt, "SUBTRACT", sepf.outputs[0], 0.5)
        dy = math_(nt, "SUBTRACT", sepf.outputs[1], 0.5)
        r = math_(nt, "MULTIPLY", math_(nt, "SQRT", math_(nt, "ADD", math_(nt, "MULTIPLY", dx, dx),
                                                        math_(nt, "MULTIPLY", dy, dy))), 2.0)
        cov = value(nt, "film_cov", 0.0)
        vis = math_(nt, "GREATER_THAN", r, math_(nt, "SUBTRACT", 1.0, cov))
        # the documented alpha: mix(0.06, 0.45, (1 - N.V)^2); stand-in 0.08 facing, 0.45 at grazing
        lw = nt.nodes.new("ShaderNodeLayerWeight")
        lw.inputs["Blend"].default_value = 0.5
        fac = math_(nt, "POWER", lw.outputs["Facing"], 2.0)
        alpha = math_(nt, "ADD", 0.08, math_(nt, "MULTIPLY", fac, 0.37))
        nt.links.new(math_(nt, "MULTIPLY", vis, alpha), bsdf.inputs["Alpha"])
        tint = value(nt, "film_tint", 0.0)
        fl = nt.nodes.new("ShaderNodeRGB")
        fl.outputs[0].default_value = _rgba("#FFFFFF")
        self.flash_rgb = fl
        nt.links.new(mix(nt, _rgba(S.FIXED_COLORS["film_base"]), fl.outputs[0], tint), bsdf.inputs["Base Color"])
        # docs/creature.md: transmission 1.0; EEVEE renders a transmissive blended disc as an opaque grey plate
        # over a transparent film, so the stand-in keeps only the reflective thin film
        bsdf.inputs["Transmission Weight"].default_value = 0.0
        bsdf.inputs["IOR"].default_value = 1.33
        bsdf.inputs["Roughness"].default_value = 0.08
        bsdf.inputs["Coat Weight"].default_value = 1.0
        bsdf.inputs["Coat Roughness"].default_value = 0.03
        bsdf.inputs["Thin Film Thickness"].default_value = 400.0
        bsdf.inputs["Thin Film IOR"].default_value = 1.33

    # ------------------------------------------------------------ camera, lights, world
    def _camera_and_lights(self):
        sc = self.scene
        cam = bpy.data.cameras.new("jelly_cam")
        cam.type = "ORTHO"
        cam.ortho_scale = 1.15
        cam.clip_end = 20.0
        co = bpy.data.objects.new("jelly_cam", cam)
        sc.collection.objects.link(co)
        pitch = math.radians(6.0)
        # aimed at (0, 0, 0.5) from 5 m, pitched 6 deg down
        co.location = (0.0, -5.0 * math.cos(pitch), 0.5 + 5.0 * math.sin(pitch))
        co.rotation_euler = (math.radians(90.0) - pitch, 0.0, 0.0)
        sc.camera = co
        self.cam = co
        for name, hexc, strength, d in (("key", "#FFF1DE", 3.2, (-0.45, -0.55, 0.70)),
                                        ("back", "#FFE2B8", 2.6, (0.55, 0.65, 0.50))):
            L = bpy.data.lights.new("jelly_" + name, "SUN")
            L.color = S.hex_lin(hexc)[:3]
            L.energy = strength
            L.angle = math.radians(8.0)
            ob = bpy.data.objects.new("jelly_" + name, L)
            sc.collection.objects.link(ob)
            ob.rotation_euler = Vector((0, 0, 1)).rotation_difference(Vector(d).normalized()).to_euler()
        world = bpy.data.worlds.new("jelly_world")
        sc.world = world
        world.use_nodes = True
        nt = world.node_tree
        bg = nt.nodes["Background"]
        tc = nt.nodes.new("ShaderNodeTexCoord")
        sep = nt.nodes.new("ShaderNodeSeparateXYZ")
        nt.links.new(tc.outputs["Generated"], sep.inputs[0])
        mr = nt.nodes.new("ShaderNodeMapRange")
        mr.inputs[1].default_value = -1.0
        mr.inputs[2].default_value = 1.0
        nt.links.new(sep.outputs[2], mr.inputs[0])
        mx = nt.nodes.new("ShaderNodeMix")
        mx.data_type = "RGBA"
        sky = np.array(S.hex_lin("#CFE0FF")[:3]) * 0.55
        ground = np.array(S.hex_lin("#F2D6C4")[:3]) * 0.25
        mx.inputs[6].default_value = tuple(ground) + (1.0,)
        mx.inputs[7].default_value = tuple(sky) + (1.0,)
        nt.links.new(mr.outputs[0], mx.inputs[0])
        nt.links.new(mx.outputs[2], bg.inputs["Color"])
        bg.inputs["Strength"].default_value = 1.0
        sc.render.film_transparent = True
        items = [i.identifier for i in bpy.types.View3DShading.bl_rna.properties["light"].enum_items]
        self.engine = [i.identifier for i in bpy.types.RenderSettings.bl_rna.properties["engine"].enum_items
                       if "EEVEE" in i.identifier][0]
        try:
            sc.view_settings.view_transform = "Khronos PBR Neutral"
        except TypeError:
            sc.view_settings.view_transform = "Standard"
        sc.view_settings.look = "None"
        sc.render.image_settings.file_format = "PNG"
        sc.render.image_settings.color_mode = "RGBA"
        try:
            sc.eevee.taa_render_samples = 32
        except AttributeError:
            pass

    # ------------------------------------------------------------ pose and face
    def ctrl_at(self, clip, f):
        if clip is None:
            z = (0.0, 0.0, 0.0)
            return {"gaze": z, "pupil": 1.0, "lid_L": z, "lid_R": z, "tilt_L": 0.0, "tilt_R": 0.0,
                    "mouth": z, "fx": z, "film": z}
        d = self.data[clip]

        def g(b):
            return tuple(d[b]["loc"][f])

        return {"gaze": g("ctrl_gaze"), "pupil": d["ctrl_gaze"]["scale"][f].x,
                "lid_L": g("ctrl_lid_L"), "lid_R": g("ctrl_lid_R"),
                "tilt_L": d["ctrl_lid_L"]["quat"][f].to_euler("XYZ").z,
                "tilt_R": d["ctrl_lid_R"]["quat"][f].to_euler("XYZ").z,
                "mouth": g("ctrl_mouth"), "fx": g("ctrl_fx"), "film": g("ctrl_film")}

    def pose(self, clip, f):
        ad = self.rig.animation_data
        if clip is None:
            ad.action = None
            for pb in self.rig.pose.bones:
                pb.location = (0, 0, 0)
                pb.rotation_euler = (0, 0, 0)
                pb.scale = (1, 1, 1)
        else:
            act = bpy.data.actions[clip]
            ad.action = act
            if ad.action_slot is None and len(act.slots):
                ad.action_slot = act.slots[0]
        self.scene.frame_set(int(f))
        ctrl = self.ctrl_at(clip, int(f))
        for side in ("L", "R"):
            self.eye_img[side].pixels.foreach_set(paint_eye(ctrl, side, f).astype(np.float32).reshape(-1))
            self.eye_img[side].update()
        self.mouth_img.pixels.foreach_set(paint_mouth(ctrl, f).astype(np.float32).reshape(-1))
        self.mouth_img.update()
        self.values["blush"].outputs[0].default_value = float(ctrl["fx"][0])
        self.values["freckle"].outputs[0].default_value = float(ctrl["fx"][1])
        cov = float(np.clip(ctrl["film"][0], 0, 1))
        self.values["film_cov"].outputs[0].default_value = cov
        mode = int(round(ctrl["film"][2]))
        self.values["film_tint"].outputs[0].default_value = 0.55 if mode in (3, 5) else 0.0
        self.flash_rgb.outputs[0].default_value = _rgba("#9A9AA0") if mode == 3 else _rgba(FLASH.get(clip, "#FFFFFF"))
        self.parts["jelly_film"].hide_render = cov < 0.02
        return ctrl

    def set_yaw(self, deg):
        self.rig.rotation_euler = (0.0, 0.0, math.radians(deg))
        bpy.context.view_layer.update()

    # ------------------------------------------------------------ rendering
    def render(self, path, res, mode="standin"):
        sc = self.scene
        sc.render.resolution_x = sc.render.resolution_y = res
        sc.render.resolution_percentage = 100
        if mode == "standin":
            sc.render.engine = self.engine
        else:
            sc.render.engine = "BLENDER_WORKBENCH"
            sh = sc.display.shading
            sh.light = "FLAT"
            sh.color_type = "SINGLE"
            sh.single_color = (0.0, 0.0, 0.0)
            sh.show_shadows = False
            sh.show_cavity = False
            sh.show_object_outline = False
        film = self.parts["jelly_film"]
        hidden = film.hide_render
        if mode != "standin":
            film.hide_render = True
        sc.render.filepath = path
        with bpy.context.temp_override(scene=sc):
            bpy.ops.render.render(write_still=True)
        film.hide_render = hidden
        return path

    def project(self, p, res):
        v = world_to_camera_view(self.scene, self.cam, Vector(p))
        return v.x * res, v.y * res

    def hole_bbox(self, res, yaw):
        M = Matrix.Rotation(math.radians(yaw), 4, "Z")
        xs, ys = [], []
        for k in range(48):
            t = 2 * math.pi * k / 48
            p = M @ Vector((S.R_IN * math.cos(t), 0.0, S.C[2] + S.R_IN * math.sin(t)))
            x, y = self.project(p, res)
            xs.append(x)
            ys.append(y)
        return int(math.floor(min(xs))), int(math.floor(min(ys))), int(math.ceil(max(xs))), int(math.ceil(max(ys)))


# ================================================================ previews
def render_previews(stage, pdir, all_clips=False, anim=False, only=None):
    os.makedirs(pdir, exist_ok=True)
    tmp = os.path.join(pdir, "_tmp")
    os.makedirs(tmp, exist_ok=True)
    stage.pose(None, 0)
    if only:
        # just these clips: their strips and, with anim, their sequences
        clist = [c for c in stage.clip_list if c.name in only]
        for part in range(0, len(clist), 8):
            chunk = clist[part:part + 8]
            cells, labels = [], []
            for c in chunk:
                frames = strip_frames(c)
                for f in frames:
                    stage.pose(c.name, f)
                    p = stage.render(os.path.join(tmp, "%s_%03d.png" % (c.name, f)), 170)
                    cells.append(over_bg(load_png(p), BG_LIGHT))
                labels.append("%s\n%d f %s\nframes %s" % (c.name, c.N, "loop" if c.loop else "once",
                                                           " ".join(str(x) for x in frames)))
            img = sheet(cells, 6, 170, BG_LIGHT, labels=labels, label_w=300,
                        title="jelly clips (%d)" % (part // 8 + 1))
            save_png(img, os.path.join(pdir, "clips_only_%d.png" % (part // 8 + 1)))
        if anim:
            render_sequences(stage, os.path.join(pdir, "anim"), clist)
        stage.pose(None, 0)
        shutil.rmtree(tmp, ignore_errors=True)
        return
    # rest contact sheet: 300 px and 64 px, front and 3/4, light and dark backgrounds
    rows = []
    for bg in (BG_LIGHT, BG_DARK):
        row = []
        for yaw in (0, 30):
            stage.set_yaw(yaw)
            p = stage.render(os.path.join(tmp, "rest_%d_300.png" % yaw), 300)
            row.append(over_bg(load_png(p), bg))
        smalls = []
        for yaw in (0, 30):
            stage.set_yaw(yaw)
            p = stage.render(os.path.join(tmp, "rest_%d_64.png" % yaw), 64)
            smalls.append(over_bg(load_png(p), bg))
        block = np.ones((300, 300, 4))
        block[..., :3] = bg
        block[8:72, 8:72] = smalls[0]
        block[8:72, 80:144] = smalls[1]
        block[100:292, 8:200] = upscale(smalls[0], 3)
        row.append(block)
        rows.append(row)
    stage.set_yaw(0)
    cells = rows[0] + rows[1]
    img = sheet(cells, 3, 300, (0.8, 0.8, 0.82), title="jelly rest: front, 3/4 (30 deg), 64 px (1x and 3x)")
    save_png(img, os.path.join(pdir, "rest_sheet.png"))
    # yaw sweep: stand-in and silhouette
    yaws = (-30, -15, 0, 15, 30, 90)
    cells = []
    for mode in ("standin", "silhouette"):
        for yaw in yaws:
            stage.set_yaw(yaw)
            p = stage.render(os.path.join(tmp, "yaw_%s_%d.png" % (mode, yaw)), 200, mode=mode)
            cells.append(over_bg(load_png(p), BG_LIGHT))
    stage.set_yaw(0)
    img = sheet(cells, 6, 200, BG_LIGHT, title="yaw -30 -15 0 15 30 90: stand-in and silhouette")
    save_png(img, os.path.join(pdir, "yaw_sweep.png"))
    # clip strips
    groups = [("p1", [c for c in stage.clip_list if c.priority == 1])]
    if all_clips:
        groups.append(("p2", [c for c in stage.clip_list if c.priority == 2]))
    for gname, clist in groups:
        for part in range(0, len(clist), 8):
            chunk = clist[part:part + 8]
            cells, labels = [], []
            for c in chunk:
                frames = strip_frames(c)
                for f in frames:
                    stage.pose(c.name, f)
                    p = stage.render(os.path.join(tmp, "%s_%03d.png" % (c.name, f)), 170)
                    cells.append(over_bg(load_png(p), BG_LIGHT))
                labels.append("%s\n%d f %s\nframes %s" % (c.name, c.N, "loop" if c.loop else "once",
                                                           " ".join(str(x) for x in frames)))
            img = sheet(cells, 6, 170, BG_LIGHT, labels=labels, label_w=300,
                        title="jelly clips %s (%d)" % (gname, part // 8 + 1))
            save_png(img, os.path.join(pdir, "clips_%s_%d.png" % (gname, part // 8 + 1)))
    if anim:
        render_sequences(stage, os.path.join(pdir, "anim"),
                         [c for c in stage.clip_list if c.priority == 1 or all_clips])
    stage.pose(None, 0)
    shutil.rmtree(tmp, ignore_errors=True)


# ================================================================ validation
def squash_test(stage):
    import creature_anim as AN
    import jelly_clips as CL
    rig, body = stage.rig, stage.parts["jelly_body"]
    info = AN.RigInfo(rig)
    stage.pose(None, 0)
    dg = bpy.context.evaluated_depsgraph_get()

    def ring(ob):
        me = ob.evaluated_get(dg).to_mesh()
        co = np.array([tuple(v.co) for v in me.vertices])
        polys = [tuple(p.vertices) for p in me.polygons]
        ob.evaluated_get(dg).to_mesh_clear()
        return co, polys

    rest, polys = ring(body)
    j = S.NV // 4
    idx = np.arange(S.NU) * S.NV + j
    rw = np.ptp(rest[idx, 0])
    rh = np.ptp(rest[idx, 2])
    out = {}
    for label, sx, sz in (("squash_0.55", 1.35, 0.55), ("reverse", 0.55, 1.35), ("stretch_1.35", 1 / math.sqrt(1.35), 1.35)):
        stage.pose(None, 0)
        pb = rig.pose.bones["cog"]
        sy = sx
        _, _, sc = AN.to_local(info, "cog", (0, 0, 0), (0, 0, 0), (sx, sy, sz), (1, 1, 1), (0, 0, 0))
        pb.scale = sc
        hx, hz = CL.counter_scale(sx, sz, CL.HOLE_COUNTER)
        _, _, hs = AN.to_local(info, "hole", (0, 0, 0), (0, 0, 0), (hx, 1.0, hz), (1, 1, 1), (0, 0, 0))
        rig.pose.bones["hole"].scale = hs
        ex, ez = CL.counter_scale(sx, sz, CL.EYE_COUNTER)
        for e in ("eye_L", "eye_R"):
            _, _, es = AN.to_local(info, e, (0, 0, 0), (0, 0, 0), (ex, ex, ez), (1, 1, 1), (0, 0, 0))
            rig.pose.bones[e].scale = es
        bpy.context.view_layer.update()
        dg = bpy.context.evaluated_depsgraph_get()
        co, _ = ring(body)
        ap = min(np.ptp(co[idx, 0]) / rw, np.ptp(co[idx, 2]) / rh)
        bvh = BVHTree.FromPolygons([Vector(v) for v in co], polys)
        pairs = bvh.overlap(bvh)
        sets = [set(p) for p in polys]
        bad = [(a, b) for a, b in pairs if a != b and not (sets[a] & sets[b])]
        out[label] = {"aperture_ratio": round(float(ap), 3), "self_intersections": len(bad)}
        VA.check(ap >= 0.6, "squash test %s: aperture %.3f < 0.6 of rest" % (label, ap))
        VA.check(len(bad) == 0, "squash test %s: %d self-intersecting face pairs" % (label, len(bad)))
    stage.pose(None, 0)
    return out


def ctrl_probe(stage, work):
    import jelly_export as EX
    import jelly_rig as RG
    rig = stage.rig
    ad = rig.animation_data
    act = bpy.data.actions.new("ctrl_probe")
    ad.action = act
    vals = VA.ctrl_probe_values()
    for f, scale in ((0, 0.0), (10, 1.0)):
        for bone, v in vals.items():
            RG.set_ctrl(rig, bone, v[0] * scale, v[1] * scale, v[2] * scale, frame=f)
    path = os.path.join(work, "probe.glb")
    objs = [rig]
    EX.export_glb(path, objs, active=rig)
    ad.action = None
    bpy.data.actions.remove(act)
    for b in vals:
        rig.pose.bones[b].location = (0, 0, 0)
    return VA.validate_probe(path, "ctrl_probe", 10)


def readability(stage, work):
    rep = {}
    stage.pose(None, 0)
    res_list = [(300, 0, 1800), (300, 30, 400), (300, -30, 400), (64, 0, 20)]
    for res, yaw, need in res_list:
        stage.set_yaw(yaw)
        p = stage.render(os.path.join(work, "sil_%d_%d.png" % (res, yaw)), res, mode="silhouette")
        a = load_png(p)[..., 3]
        bbox = stage.hole_bbox(res, yaw)
        n = VA.count_hole_pixels(a, bbox)
        rep["hole_px_%d_yaw%+d" % (res, yaw)] = n
        VA.check(n >= need, "readability: %d transparent hole pixels at %d px yaw %d (need %d)" % (n, res, yaw, need))
    stage.set_yaw(0)
    # eye-to-body luminance contrast on the stand-in render
    p = stage.render(os.path.join(work, "standin_300.png"), 300)
    img = load_png(p)
    import jelly_geo as G
    bvh = G.body_bvh(stage.parts["jelly_body"])
    lum = VA.luminance(img[..., :3])

    def sample(world, r=1):
        x, y = stage.project(world, 300)
        xi, yi = int(x), int(y)
        return float(np.mean(lum[yi - r:yi + r + 1, xi - r:xi + r + 1]))

    pup = []
    for side in ("L", "R"):
        import jelly_geo as G
        c = G.ANALYTIC["jelly_eye_" + side]["center"]
        n = G.ANALYTIC["jelly_eye_" + side]["normal"]
        pup.append(sample(c + n * (S.EYE_D / 2), 1))
    body = []
    for x, z in ((0.0, 0.70), (0.20, 0.62), (-0.20, 0.62), (0.0, 0.58)):
        hit, _, _, _ = bvh.ray_cast(Vector((x, -1, z)), Vector((0, 1, 0)))
        body.append(sample(hit, 2))
    lp, lb = float(np.mean(pup)), float(np.median(body))
    con = VA.contrast(lp, lb)
    rep["pupil_luminance"] = round(lp, 4)
    rep["body_luminance"] = round(lb, 4)
    rep["eye_body_contrast"] = round(con, 2)
    VA.check(con >= 3.0, "eye-to-body contrast %.2f < 3:1" % con)
    return rep


def reimport_check(glb, clip_names):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    with bpy.context.temp_override(scene=bpy.context.scene):
        bpy.ops.import_scene.gltf(filepath=glb)
    arms = [o for o in bpy.data.objects if o.type == "ARMATURE"]
    VA.check(len(arms) == 1, "re-import: %d armatures" % len(arms))
    names = sorted(b.name for b in arms[0].data.bones)
    VA.check(names == sorted(S.BONE_NAMES), "re-import: bone names differ")
    socks = sorted(o.name for o in bpy.data.objects if o.name.startswith("socket_"))
    VA.check(socks == sorted(s[0] for s in S.SOCKETS), "re-import: sockets %s" % socks)
    for o in bpy.data.objects:
        if o.name.startswith("socket_"):
            spec = [s for s in S.SOCKETS if s[0] == o.name][0]
            VA.check(o.parent_type == "BONE" and o.parent_bone == spec[1],
                     "re-import: %s parent %s/%s" % (o.name, o.parent_type, o.parent_bone))
    acts = sorted(a.name for a in bpy.data.actions)
    found = [n for n in clip_names if any(a == n or a.startswith(n + "_") for a in acts)]
    VA.check(len(found) == len(clip_names), "re-import: %d of %d clips found (%s)" % (len(found), len(clip_names),
                                                                                    acts[:5]))
    mats = sorted(m.name for m in bpy.data.materials)
    VA.check(set(S.MATERIALS) <= set(mats), "re-import: materials %s" % mats)
    return {"bones": len(names), "sockets": len(socks), "actions": len(acts), "materials": len(mats)}


AIRBORNE = {"roll_loop", "grabbed_kick", "grabbed_dangle", "fall_tumble", "cling_wall_loop", "wall_hop_down",
            "hang_top_loop", "hang_snap_drop", "hide_burrow", "hide_dive",
            "peek_side_loop"}


LOOP_FACING_MIN = 0.90
LOOP_FACING_MIN_CLIP = {"think_loop": 0.94}
NUB_TIP_DEPTH_MAX = 0.002     # a nub tip vertex may graze the body by 2 mm, not sink into it
SKATE_MAX = 0.005             # planted feet drift at most 5 mm outside the walk
NO_SKATE_CHECK = AIRBORNE | {"walk_waddle"}


def _mesh_co(ob, dg):
    ev = ob.evaluated_get(dg)
    me = ev.to_mesh()
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    ev.to_mesh_clear()
    return co.reshape(-1, 3)


def motion_check(stage, mesh_step=2):
    """Per clip and frame: the antenna loop faces the viewer, nub tips stay out of the body,
    planted feet do not skate, and grounded clips never sink under the floor."""
    rig = stage.rig
    feet, body, nubs = stage.parts["jelly_feet"], stage.parts["jelly_body"], stage.parts["jelly_nubs"]
    polys = [tuple(p.vertices) for p in body.data.polygons]
    tip_idx = sorted({v for p in nubs.data.polygons if p.material_index == 1 for v in p.vertices})
    fco = np.array([tuple(v.co) for v in feet.data.vertices])
    foot_idx = {"L": np.where(fco[:, 0] > 0)[0], "R": np.where(fco[:, 0] < 0)[0]}
    lp = rig.pose.bones["antenna_loop"]
    a_loc = lp.bone.matrix_local.to_3x3().inverted() @ Vector((0, 1, 0))
    rep = {"loop_facing_min": {}, "nub_tip_depth_max_m": {}, "planted_foot_skate_max_m": {}, "lowest_point_m": {}}
    fails = []
    for c in stage.clip_list:
        stage.pose(c.name, 0)
        facing, depth, low, worst = 1.0, 0.0, 1.0, None
        contact = {"L": [], "R": []}
        for f in range(c.N + 1):
            bpy.context.scene.frame_set(f)
            dg = bpy.context.evaluated_depsgraph_get()
            M = rig.matrix_world
            ax = ((M @ lp.matrix).to_3x3().normalized() @ a_loc).normalized()
            facing = min(facing, abs(ax.y))
            fv = _mesh_co(feet, dg)
            for sd in ("L", "R"):
                zmin = float(fv[foot_idx[sd], 2].min())
                head = M @ rig.pose.bones["foot_" + sd].head
                contact[sd].append((zmin <= S.FOOT_SOLE_Z + 0.003, head.x, head.y))
            low = min(low, float(fv[:, 2].min()))
            if f % mesh_step == 0 or f == c.N:
                bc = _mesh_co(body, dg)
                low = min(low, float(bc[:, 2].min()))
                bvh = BVHTree.FromPolygons([Vector(v) for v in bc], polys)
                nv = _mesh_co(nubs, dg)
                for i in tip_idx:
                    p = Vector(nv[i])
                    loc, n, _, _ = bvh.find_nearest(p)
                    if loc is not None:
                        dd = -(p - loc).dot(n)
                        if dd > depth:
                            depth, worst = dd, (f, "L" if nv[i][0] > 0 else "R")
        # skating: longest drift of the ankle while the sole stays on the floor
        skate, skate_at = 0.0, None
        for sd in ("L", "R"):
            run = None
            for f, (on, x, y) in enumerate(contact[sd]):
                if not on:
                    run = None
                    continue
                if run is None:
                    run = (x, y)
                d = math.hypot(x - run[0], y - run[1])
                if d > skate:
                    skate, skate_at = d, (f, sd)
        need = LOOP_FACING_MIN_CLIP.get(c.name, LOOP_FACING_MIN)
        rep["loop_facing_min"][c.name] = round(facing, 3)
        rep["nub_tip_depth_max_m"][c.name] = round(depth, 4)
        if facing < need:
            fails.append("%s: antenna loop turns edge-on (facing %.3f < %.2f)" % (c.name, facing, need))
        if depth > NUB_TIP_DEPTH_MAX:
            fails.append("%s: a nub tip sinks %.4f m into the body (frame %d, side %s)" % (c.name, depth, *worst))
        if c.name not in NO_SKATE_CHECK:
            rep["planted_foot_skate_max_m"][c.name] = round(skate, 4)
            if skate > SKATE_MAX:
                fails.append("%s: a planted foot skates %.4f m (frame %d, side %s)" % (c.name, skate, *skate_at))
        if c.name not in AIRBORNE:
            rep["lowest_point_m"][c.name] = round(low, 4)
            if low < -0.001:
                fails.append("%s: the creature sinks %.4f m under the floor" % (c.name, low))
    stage.pose(None, 0)
    VA.check(not fails, "motion check:\n  " + "\n  ".join(fails))
    rep["summary"] = {
        "loop_facing_min": min(rep["loop_facing_min"].values()),
        "nub_tip_depth_max_m": max(rep["nub_tip_depth_max_m"].values()),
        "planted_foot_skate_max_m": max(rep["planted_foot_skate_max_m"].values()),
        "lowest_point_m": min(rep["lowest_point_m"].values()),
        "limits": {"loop_facing": LOOP_FACING_MIN, "loop_facing_per_clip": LOOP_FACING_MIN_CLIP,
                   "nub_tip_depth": NUB_TIP_DEPTH_MAX, "skate": SKATE_MAX, "floor": -0.001},
    }
    return rep


def run_validation(stage, glb, clip_frames, work):
    rep = {}
    info = {c.name: (c.N, c.loop, c.hold_last) for c in stage.clip_list}
    for c in stage.clip_list:
        for ev, f in c.events.items():
            VA.check(0 <= f <= c.N, "%s: event %s at frame %d outside the clip" % (c.name, ev, f))
    rep["glb"] = VA.validate_glb(glb, clip_frames, info)
    rep["ctrl_round_trip"] = ctrl_probe(stage, work)
    rep["readability"] = readability(stage, work)
    rep["squash"] = squash_test(stage)
    rep["motion"] = motion_check(stage)
    rep["reimport"] = reimport_check(glb, list(clip_frames))
    return rep
