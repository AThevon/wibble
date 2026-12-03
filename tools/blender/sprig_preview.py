"""Sprig's EEVEE stand-in, contact sheets and render-based checks.

The stand-in is not the real look (the Metal shaders own it): it shows proportions, silhouette, the masks (the
glaze, the band, the cracks, the soil), the face, the bloom and clip timing. Faces are painted per frame from the
ctrl data bones with the jelly's painter in Sprig's colours, its mouth with its own (a small sweet smile).
"""

import math
import os
import shutil

import bpy
import numpy as np
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector
from mathutils.bvhtree import BVHTree

import jelly_preview as JP
import sprig_spec as S
import sprig_validate as VA
from creature_sheet import BG_DARK, BG_LIGHT, load_png, over_bg, save_png, sheet, strip_frames, upscale

EYE_W, EYE_H = JP.EYE_W, JP.EYE_H
MOUTH_PX, MOUTH_M = JP.MOUTH_PX, JP.MOUTH_M
CAM_AIM_Z = 0.43
CAM_SCALE = 1.20


def srgb(h):
    return np.array(S.hex_to_srgb(h))


def face_colors(variant=S.DEFAULT_VARIANT):
    v = dict(zip(S.VARIANT_SLOTS, S.VARIANTS[variant][2]))
    pot = srgb(v["pot"])
    lum = float(np.dot(pot, (0.299, 0.587, 0.114)))
    line = srgb(v["limb"]) * 0.45 if lum > 0.3 else np.array((0.95, 0.90, 0.82))
    return {"lid": pot * 0.95, "ink": srgb(S.FIXED_COLORS["pupil"]),
            "cream": srgb(S.FIXED_COLORS["sclera"]), "iris_L": srgb(v["iris"]), "iris_R": srgb(v["iris"]),
            "plum": srgb(S.FIXED_COLORS["mouth_interior"]), "tongue": srgb(v["cheek"]) * 0.9,
            "mouth_w": S.MOUTH_W, "line": line}


def paint_mouth(ctrl, frame, colors):
    """Sprig's mouth decal: its smile (0) a small sweet curve; the other shapes the jelly's, in its line colour."""
    shape, op, wz = ctrl["mouth"]
    shape = int(round(shape))
    if shape != 0:
        cc = dict(colors)
        cc["ink"] = colors["line"]
        return JP.paint_mouth(ctrl, frame, cc)
    m = (np.arange(MOUTH_PX) + 0.5) / MOUTH_PX * MOUTH_M - MOUTH_M / 2
    X, Y = np.meshgrid(m, m)
    aa = MOUTH_M / MOUTH_PX * 1.2
    sw = 0.0030
    ink = colors["line"]
    col = np.zeros((MOUTH_PX, MOUTH_PX, 3))
    alpha = np.zeros((MOUTH_PX, MOUTH_PX))

    def over(c, cov):
        nonlocal col, alpha
        cov = np.clip(cov, 0, 1)
        col = col * (1 - cov[..., None]) + np.asarray(c) * cov[..., None]
        alpha = np.maximum(alpha, cov)

    hw = 0.5 * colors["mouth_w"] * (1 + 0.35 * wz) * 0.78
    depth = 0.007 + 0.009 * max(-1.0, min(1.0, wz))
    xs = np.linspace(-hw, hw, 30)
    pts = [(x, -depth * (1 - (x / hw) ** 2)) for x in xs]
    over(ink, JP.sstep(sw + aa, sw - aa, JP._seg_dist(X, Y, pts)))
    return np.concatenate([col, alpha[..., None]], axis=-1)


def _img(name, w, h):
    if name in bpy.data.images:
        bpy.data.images.remove(bpy.data.images[name])
    im = bpy.data.images.new(name, w, h, alpha=True)
    im.colorspace_settings.name = "sRGB"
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


class Stage:
    def __init__(self, parts, rig, sockets, clips, clip_data):
        self.parts, self.rig, self.sockets = parts, rig, sockets
        self.clips = {c.name: c for c in clips}
        self.clip_list = clips
        self.data = clip_data
        self.scene = bpy.context.scene
        self.values = {}
        self.colors = {}
        self.variant = S.DEFAULT_VARIANT
        self._materials()
        self._camera_and_lights()
        self._crumbs()
        self._toys()

    # ------------------------------------------------------------ materials
    def _materials(self):
        masks = bpy.data.images["sprig_masks"]
        self.eye_img = {s: _img("sprig_eye_%s_preview" % s, EYE_W, EYE_H) for s in ("L", "R")}
        self.mouth_img = _img("sprig_mouth_preview", MOUTH_PX, MOUTH_PX)

        def value(nt, name, v):
            n = nt.nodes.new("ShaderNodeValue")
            n.outputs[0].default_value = v
            self.values.setdefault(name, []).append(n)
            return n.outputs[0]

        def rgb(nt, name, h, k=1.0):
            n = nt.nodes.new("ShaderNodeRGB")
            col = S.hex_lin(h)
            n.outputs[0].default_value = tuple(c * k for c in col[:3]) + (1.0,)
            self.colors.setdefault(name, []).append((n, k))
            return n.outputs[0]

        def mix(nt, a, b, fac):
            n = nt.nodes.new("ShaderNodeMix")
            n.data_type = "RGBA"
            if isinstance(fac, float):
                n.inputs[0].default_value = fac
            else:
                nt.links.new(fac, n.inputs[0])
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

        def vmul(nt, col, fac):
            n = nt.nodes.new("ShaderNodeVectorMath")
            n.operation = "SCALE"
            nt.links.new(col, n.inputs[0])
            if isinstance(fac, (int, float)):
                n.inputs["Scale"].default_value = fac
            else:
                nt.links.new(fac, n.inputs["Scale"])
            return n.outputs[0]

        def masks_of(nt):
            uv0 = nt.nodes.new("ShaderNodeUVMap")
            uv0.uv_map = "UV0"
            tex = nt.nodes.new("ShaderNodeTexImage")
            tex.image = masks
            tex.interpolation = "Linear"
            nt.links.new(uv0.outputs[0], tex.inputs[0])
            sep = nt.nodes.new("ShaderNodeSeparateColor")
            nt.links.new(tex.outputs["Color"], sep.inputs[0])
            return sep.outputs[0], sep.outputs[1], sep.outputs[2], tex.outputs["Alpha"]

        def vcol(nt):
            vc = nt.nodes.new("ShaderNodeVertexColor")
            vc.layer_name = "COLOR_0"
            vsep = nt.nodes.new("ShaderNodeSeparateColor")
            nt.links.new(vc.outputs["Color"], vsep.inputs[0])
            vals = list(vsep.outputs)
            vals.append(vc.outputs["Alpha"])
            return vals

        P = S.PALETTE

        # the pot: raw clay, the glaze (glossier), the band, the cracks, the cheeks, the mouth decal
        m = bpy.data.materials["M_body"]
        nt, bsdf = _principled(m)
        R, Gc, B, A = masks_of(nt)
        vc = vcol(nt)
        ao = vc[0]
        c = rgb(nt, "pot", P["pot"], 0.86)
        c = mix(nt, c, rgb(nt, "pot", P["pot"]), R)
        c = mix(nt, c, rgb(nt, "band", P["band"]), B)
        c = mix(nt, c, rgb(nt, "pot", P["pot"], 0.55), math_(nt, "MULTIPLY", A, 0.8))
        blush = value(nt, "blush", 0.0)
        c = mix(nt, c, rgb(nt, "cheek", P["cheek"]), math_(nt, "MULTIPLY", math_(nt, "MULTIPLY", Gc, blush), 0.8))
        c = vmul(nt, c, math_(nt, "ADD", 0.55, math_(nt, "MULTIPLY", ao, 0.45)))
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
        geo = nt.nodes.new("ShaderNodeNewGeometry")
        sepn = nt.nodes.new("ShaderNodeSeparateXYZ")
        nt.links.new(geo.outputs["True Normal"], sepn.inputs[0])
        front = math_(nt, "LESS_THAN", sepn.outputs[1], -0.3)
        c = mix(nt, c, mt.outputs["Color"], math_(nt, "MULTIPLY", mt.outputs["Alpha"], front))
        nt.links.new(c, bsdf.inputs["Base Color"])
        glaze = value(nt, "glaze", S.VARIANTS[S.DEFAULT_VARIANT][3])
        gl = math_(nt, "MULTIPLY", R, glaze)
        nt.links.new(math_(nt, "SUBTRACT", 0.72, math_(nt, "MULTIPLY", gl, 0.6)), bsdf.inputs["Roughness"])
        nt.links.new(math_(nt, "MULTIPLY", gl, 0.9), bsdf.inputs["Coat Weight"])
        bsdf.inputs["Coat Roughness"].default_value = 0.12

        # the soil
        m = bpy.data.materials["M_soil"]
        nt, bsdf = _principled(m)
        R, Gc, B, A = masks_of(nt)
        ao = vcol(nt)[0]
        wet = value(nt, "wet", 0.0)
        c = rgb(nt, "soil", P["soil"])
        c = mix(nt, c, rgb(nt, "soil", P["soil"], 1.7), R)
        c = mix(nt, c, rgb(nt, "soil", P["soil"], 0.6), Gc)
        c = mix(nt, c, (0.55, 0.5, 0.42, 1.0), B)
        c = vmul(nt, c, math_(nt, "SUBTRACT", math_(nt, "ADD", 0.5, math_(nt, "MULTIPLY", ao, 0.5)),
                              math_(nt, "MULTIPLY", wet, 0.35)))
        nt.links.new(c, bsdf.inputs["Base Color"])
        nt.links.new(math_(nt, "SUBTRACT", 0.95, math_(nt, "MULTIPLY", wet, 0.6)), bsdf.inputs["Roughness"])

        # the limbs
        m = bpy.data.materials["M_feet"]
        nt, bsdf = _principled(m)
        R, Gc, B, A = masks_of(nt)
        ao = vcol(nt)[0]
        c = rgb(nt, "limb", P["limb"])
        c = mix(nt, c, rgb(nt, "limb", P["limb"], 1.4), B)
        c = vmul(nt, c, math_(nt, "ADD", 0.6, math_(nt, "MULTIPLY", ao, 0.4)))
        nt.links.new(c, bsdf.inputs["Base Color"])
        bsdf.inputs["Roughness"].default_value = 0.65

        m = bpy.data.materials["M_stem"]
        nt, bsdf = _principled(m)
        nt.links.new(rgb(nt, "stem", P["stem"]), bsdf.inputs["Base Color"])
        bsdf.inputs["Roughness"].default_value = 0.6

        m = bpy.data.materials["M_leaf"]
        nt, bsdf = _principled(m)
        R, Gc, B, A = masks_of(nt)
        vc = vcol(nt)
        glow = value(nt, "glow", 0.0)
        c = mix(nt, rgb(nt, "leaf", P["leaf"], 0.78), rgb(nt, "leaf", P["leaf"]), vc[1])
        c = mix(nt, c, rgb(nt, "leaf", P["leaf"], 0.62), math_(nt, "MULTIPLY", R, 0.85))
        c = mix(nt, c, rgb(nt, "leaf", P["leaf"], 1.25), math_(nt, "MULTIPLY", Gc, 0.5))
        c = vmul(nt, c, math_(nt, "ADD", 1.0, math_(nt, "MULTIPLY", glow, 0.35)))
        nt.links.new(c, bsdf.inputs["Base Color"])
        bsdf.inputs["Roughness"].default_value = 0.45
        bsdf.inputs["Coat Weight"].default_value = 0.2
        m.use_backface_culling = False

        m = bpy.data.materials["M_bud"]
        nt, bsdf = _principled(m)
        vc = vcol(nt)
        pollen = value(nt, "pollen", 0.0)
        heart = mix(nt, rgb(nt, "heart", P["heart"]), S.hex_lin(S.FIXED_COLORS["pollen"]),
                    math_(nt, "MULTIPLY", pollen, 0.6))
        c = mix(nt, rgb(nt, "stem", P["stem"], 1.05), heart, vc[2])
        nt.links.new(c, bsdf.inputs["Base Color"])
        bsdf.inputs["Roughness"].default_value = 0.6
        m.use_backface_culling = False

        m = bpy.data.materials["M_petal"]
        nt, bsdf = _principled(m)
        R, Gc, B, A = masks_of(nt)
        vc = vcol(nt)
        c = rgb(nt, "petal", P["petal"])
        c = mix(nt, c, rgb(nt, "petal", P["petal"], 0.82), math_(nt, "MULTIPLY", Gc, 0.6))
        c = mix(nt, c, rgb(nt, "petal", P["petal"], 0.9), math_(nt, "MULTIPLY", R, 0.4))
        nt.links.new(c, bsdf.inputs["Base Color"])
        bsdf.inputs["Roughness"].default_value = 0.5
        m.use_backface_culling = False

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

    def set_variant(self, variant):
        self.variant = variant
        v = dict(zip(S.VARIANT_SLOTS, S.VARIANTS[variant][2]))
        for slot, nodes in self.colors.items():
            for n, k in nodes:
                col = S.hex_lin(v[slot])
                n.outputs[0].default_value = tuple(c * k for c in col[:3]) + (1.0,)
        self.set_value("glaze", S.VARIANTS[variant][3])

    def set_value(self, name, v):
        for n in self.values.get(name, []):
            n.outputs[0].default_value = float(v)

    # ------------------------------------------------------------ crumbs, droplets and pollen (stand-ins)
    def _crumbs(self):
        import bmesh

        def mat(name, hexc):
            m = bpy.data.materials.new(name)
            nt, bsdf = _principled(m)
            bsdf.inputs["Base Color"].default_value = S.hex_lin(hexc)
            bsdf.inputs["Roughness"].default_value = 0.8
            return m

        self.bits = {}
        for kind, hexc, n in (("crumb", S.FIXED_COLORS["crumb"], 6), ("water", S.FIXED_COLORS["water"], 8),
                              ("pollen", S.FIXED_COLORS["pollen"], 10), ("dust", S.FIXED_COLORS["dust"], 8)):
            m = mat("preview_" + kind, hexc)
            obs = []
            for k in range(n):
                me = bpy.data.meshes.new("preview_%s_%d" % (kind, k))
                bm = bmesh.new()
                bmesh.ops.create_icosphere(bm, subdivisions=1 if kind == "crumb" else 2, radius=1.0)
                bm.to_mesh(me)
                bm.free()
                me.materials.append(m)
                ob = bpy.data.objects.new("preview_%s_%d" % (kind, k), me)
                self.scene.collection.objects.link(ob)
                ob.hide_render = True
                obs.append(ob)
            self.bits[kind] = obs

    def _bits_at(self, clip, f):
        for obs in self.bits.values():
            for ob in obs:
                ob.hide_render = True
        if clip is None:
            return
        c = self.clips[clip]
        M = self.rig.matrix_world
        for name, ef in c.events.items():
            t = f - ef
            if t < 0 or t > 14:
                continue
            u = t / 14.0
            if name.startswith("crumbs") or name.startswith("dust_puff"):
                kind = "crumb" if name.startswith("crumbs") else "dust"
                src = self.rig.pose.bones["crown"].matrix @ Vector((0.0, 0.0, 0.21)) if kind == "crumb" else \
                    Vector((0.0, -0.05, 0.02))
                for k, ob in enumerate(self.bits[kind]):
                    a = 2 * math.pi * k / len(self.bits[kind]) + 0.4
                    vx, vz = 0.9 * math.cos(a), 1.6 + 0.4 * (k % 3)
                    T = t / 30.0
                    p = Vector((src.x + vx * T * (1 if kind == "crumb" else 0.6), src.y - 0.06,
                                src.z + vz * T - 8.0 * T * T))
                    p.z = max(p.z, 0.008)
                    r = 0.008 if kind == "crumb" else 0.02 + 0.02 * u
                    ob.location = M @ p
                    ob.scale = (r, r, r)
                    ob.hide_render = False
            elif name.startswith("pollen") or name.startswith("bloom_pop") or name == "sneeze":
                b = self.rig.pose.bones["bud"]
                src = b.matrix @ Vector((0.0, 0.02, 0.0))
                for k, ob in enumerate(self.bits["pollen"]):
                    a = 2 * math.pi * k / len(self.bits["pollen"])
                    p = Vector((src.x + 0.10 * u * math.cos(a), src.y - 0.05 * u, src.z + 0.10 * u * math.sin(a)
                                + 0.04 * u))
                    ob.location = M @ p
                    r = 0.006 * (1.0 - u) + 0.002
                    ob.scale = (r, r, r)
                    ob.hide_render = False
            elif name.startswith("drops") or name.startswith("shake"):
                src = self.rig.pose.bones["crown"].matrix @ Vector((0.0, 0.0, 0.32))
                for k, ob in enumerate(self.bits["water"]):
                    a = 2 * math.pi * k / len(self.bits["water"])
                    T = t / 30.0
                    p = Vector((src.x + 0.9 * math.cos(a) * T, src.y - 0.08, src.z + (0.6 + 0.6 * math.sin(a)) * T
                                - 8.0 * T * T))
                    ob.location = M @ p
                    r = 0.007
                    ob.scale = (r, r, r * 1.3)
                    ob.hide_render = False

    def _toys(self):
        """Stand-ins of the toys its own play draws at socket_toy (the engine draws the real ones): a dandelion
        puff, a watering can and its saucer, hidden but in those clips."""
        import bmesh
        import sprig_clips_toys as TY

        def mat(name, hexc, alpha=1.0):
            m = bpy.data.materials.new(name)
            _, bsdf = _principled(m)
            bsdf.inputs["Base Color"].default_value = S.hex_lin(hexc)
            bsdf.inputs["Roughness"].default_value = 0.5
            return m

        def obj(name, bm, m):
            me = bpy.data.meshes.new(name)
            bm.to_mesh(me)
            bm.free()
            for p in me.polygons:
                p.use_smooth = True
            me.materials.append(m)
            ob = bpy.data.objects.new(name, me)
            self.scene.collection.objects.link(ob)
            ob.hide_render = True
            return ob

        bm = bmesh.new()
        bmesh.ops.create_icosphere(bm, subdivisions=3, radius=TY.PUFF_R)
        self.toy_puff = obj("preview_puff", bm, mat("preview_puff", "#F6F4EC"))
        # the real can as the engine draws it in the mitten: built upright, its spout toward +X, CAN_HELD times
        import sprig_props as PR
        me = PR.can_mesh("preview_can")
        me.transform(__import__("mathutils").Matrix.Scale(S.CAN_HELD, 4))
        bm = bmesh.new()
        bm.from_mesh(me)
        bpy.data.meshes.remove(me)
        self.toy_can = obj("preview_can", bm, mat("preview_can", "#6FB7D9"))
        bm = bmesh.new()
        bmesh.ops.create_cone(bm, cap_ends=True, segments=32, radius1=TY.SAUCER_R, radius2=TY.SAUCER_R * 0.92,
                              depth=0.021)
        bmesh.ops.translate(bm, vec=(0.0, 0.0, 0.0105), verts=bm.verts)
        self.toy_saucer = obj("preview_saucer", bm, mat("preview_saucer", "#C9774A"))

    def _toys_at(self, clip, f):
        for ob in (self.toy_puff, self.toy_can, self.toy_saucer):
            ob.hide_render = True
        c = self.clips.get(clip) if clip else None
        if c is None or c.toy is None:
            return
        p = self.rig.matrix_world @ self.rig.pose.bones["toy"].head
        if c.toy["kind"] == "puff":
            self.toy_puff.location = p
            self.toy_puff.hide_render = False
            return
        stand = c.toy["stand"]
        self.toy_saucer.location = self.rig.matrix_world @ Vector((stand, 0.0, 0.0))
        self.toy_saucer.hide_render = False
        cues = sorted(c.toy["cues"], key=lambda q: q["frame"])
        shown = True
        for q in cues:
            if q["frame"] <= f and q.get("eat"):
                shown = False
            if q["frame"] <= f and q.get("hold"):
                shown = True
        tb = self.rig.pose.bones["toy"]
        self.toy_can.matrix_world = self.rig.matrix_world @ tb.matrix @ \
            self.rig.data.bones["toy"].matrix_local.inverted() @ \
            __import__("mathutils").Matrix.Translation(Vector((0.0, 0.0, 0.0)))
        self.toy_can.location = p
        self.toy_can.hide_render = not shown

    # ------------------------------------------------------------ camera, lights, world
    def _camera_and_lights(self):
        sc = self.scene
        cam = bpy.data.cameras.new("sprig_cam")
        cam.type = "ORTHO"
        cam.ortho_scale = CAM_SCALE
        cam.clip_end = 20.0
        co = bpy.data.objects.new("sprig_cam", cam)
        sc.collection.objects.link(co)
        pitch = math.radians(6.0)
        co.location = (0.0, -5.0 * math.cos(pitch), CAM_AIM_Z + 5.0 * math.sin(pitch))
        co.rotation_euler = (math.radians(90.0) - pitch, 0.0, 0.0)
        sc.camera = co
        self.cam = co
        for name, hexc, strength, d in (("key", "#FFF4E2", 3.2, (-0.45, -0.55, 0.70)),
                                        ("back", "#E8F4FF", 2.2, (0.55, 0.65, 0.50))):
            L = bpy.data.lights.new("sprig_" + name, "SUN")
            L.color = S.hex_lin(hexc)[:3]
            L.energy = strength
            L.angle = math.radians(8.0)
            ob = bpy.data.objects.new("sprig_" + name, L)
            sc.collection.objects.link(ob)
            ob.rotation_euler = Vector((0, 0, 1)).rotation_difference(Vector(d).normalized()).to_euler()
        world = bpy.data.worlds.new("sprig_world")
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
        sky = np.array(S.hex_lin("#CFE6FF")[:3]) * 0.55
        ground = np.array(S.hex_lin("#F2E6C4")[:3]) * 0.25
        mx.inputs[6].default_value = tuple(ground) + (1.0,)
        mx.inputs[7].default_value = tuple(sky) + (1.0,)
        nt.links.new(mr.outputs[0], mx.inputs[0])
        nt.links.new(mx.outputs[2], bg.inputs["Color"])
        bg.inputs["Strength"].default_value = 1.0
        sc.render.film_transparent = True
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
            sc.eevee.taa_render_samples = 24
        except AttributeError:
            pass

    # ------------------------------------------------------------ pose and face
    def ctrl_at(self, clip, f):
        if clip is None:
            z = (0.0, 0.0, 0.0)
            return {"gaze": z, "pupil": 1.0, "lid_L": z, "lid_R": z, "tilt_L": 0.0, "tilt_R": 0.0,
                    "mouth": z, "fx": z, "bloom": z, "light": z}
        d = self.data[clip]

        def g(b):
            return tuple(d[b]["loc"][f])

        return {"gaze": g("ctrl_gaze"), "pupil": d["ctrl_gaze"]["scale"][f].x,
                "lid_L": g("ctrl_lid_L"), "lid_R": g("ctrl_lid_R"),
                "tilt_L": d["ctrl_lid_L"]["quat"][f].to_euler("XYZ").z,
                "tilt_R": d["ctrl_lid_R"]["quat"][f].to_euler("XYZ").z,
                "mouth": g("ctrl_mouth"), "fx": g("ctrl_fx"), "bloom": g("ctrl_bloom"), "light": g("ctrl_light")}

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
        fc = face_colors(self.variant)
        for side in ("L", "R"):
            self.eye_img[side].pixels.foreach_set(JP.paint_eye(ctrl, side, f, fc).astype(np.float32).reshape(-1))
            self.eye_img[side].update()
        self.mouth_img.pixels.foreach_set(paint_mouth(ctrl, f, fc).astype(np.float32).reshape(-1))
        self.mouth_img.update()
        blush, glow, wet = ctrl["fx"]
        self.set_value("blush", blush)
        self.set_value("glow", glow)
        self.set_value("wet", wet)
        self.set_value("pollen", ctrl["bloom"][1])
        self._bits_at(clip, f)
        self._toys_at(clip, f)
        return ctrl

    def set_yaw(self, deg):
        self.rig.rotation_euler = (0.0, 0.0, math.radians(deg))
        bpy.context.view_layer.update()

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
        sc.render.filepath = path
        with bpy.context.temp_override(scene=sc):
            bpy.ops.render.render(write_still=True)
        return path

    def project(self, p, res):
        v = world_to_camera_view(self.scene, self.cam, Vector(p))
        return v.x * res, v.y * res


# ================================================================ previews
OWN = set()


def _strip_sheet(stage, clist, tmp, title, path, n=6, cell=170):
    cells, labels = [], []
    for c in clist:
        frames = strip_frames(c, n)
        for f in frames:
            stage.pose(c.name, f)
            p = stage.render(os.path.join(tmp, "%s_%03d.png" % (c.name, f)), cell)
            cells.append(over_bg(load_png(p), BG_LIGHT))
        own = "  (sprig)" if c.name in OWN else ""
        labels.append("%s%s\n%d f %s\nframes %s" % (c.name, own, c.N, "loop" if c.loop else "once",
                                                     " ".join(str(x) for x in frames)))
    img = sheet(cells, n, cell, BG_LIGHT, labels=labels, label_w=300, title=title)
    save_png(img, path)


def render_previews(stage, pdir, anim=False, only=None, own=(), rest=True):
    OWN.clear()
    OWN.update(own)
    os.makedirs(pdir, exist_ok=True)
    tmp = os.path.join(pdir, "_tmp")
    os.makedirs(tmp, exist_ok=True)
    stage.pose(None, 0)
    clist = [c for c in stage.clip_list if not only or c.name in only]
    if rest and not only:
        rest_sheets(stage, pdir, tmp)
    for part in range(0, len(clist), 8):
        chunk = clist[part:part + 8]
        name = "clips_only_%d.png" % (part // 8 + 1) if only else "clips_%d.png" % (part // 8 + 1)
        _strip_sheet(stage, chunk, tmp, "sprig clips (%d)" % (part // 8 + 1), os.path.join(pdir, name))
    if anim:
        render_sequences(stage, os.path.join(pdir, "anim"), clist)
    stage.pose(None, 0)
    shutil.rmtree(tmp, ignore_errors=True)


def _bloom(stage, amount):
    """Poses the petals open by `amount` (as the clips' bloom() keys them), the bud tipped to the viewer."""
    import creature_anim as CA
    import sprig_clips as CL
    info = CA.RigInfo(stage.rig)
    for k in range(S.PETALS):
        lr, ls = CL.petal_rot(k, amount)
        loc, q, sc = CA.to_local(info, "petal_%d" % (k + 1), (0, 0, 0), (0, 0, 0), (1, 1, 1), ls, lr)
        pb = stage.rig.pose.bones["petal_%d" % (k + 1)]
        pb.rotation_euler = q.to_euler("XYZ")
        pb.scale = sc
    loc, q, _ = CA.to_local(info, "bud", (0, 0, 0), (CL.BLOOM_FACE * amount, 0, 0), (1, 1, 1), (1, 1, 1), (0, 0, 0))
    stage.rig.pose.bones["bud"].rotation_euler = q.to_euler("XYZ")
    bpy.context.view_layer.update()


def face_closeup(stage, pdir, tmp):
    """The face and the flower close up: the bud closed, half open and open; front and 3/4."""
    cam = stage.cam.data
    old = (cam.ortho_scale, stage.cam.location.copy())
    cam.ortho_scale = 0.75
    stage.cam.location.z += 0.12
    cells = []
    for yaw in (0, 30):
        for amount in (0.0, 0.5, 1.0):
            stage.pose(None, 0)
            stage.set_yaw(yaw)
            _bloom(stage, amount)
            stage.set_value("pollen", amount)
            p = stage.render(os.path.join(tmp, "face_%d_%d.png" % (yaw, int(amount * 10))), 300)
            cells.append(over_bg(load_png(p), BG_LIGHT))
    stage.pose(None, 0)
    stage.set_yaw(0)
    cam.ortho_scale, stage.cam.location = old[0], old[1]
    img = sheet(cells, 3, 300, (0.8, 0.8, 0.82), title="face: the bud closed, half open, open; front, 3/4")
    save_png(img, os.path.join(pdir, "face_closeup.png"))


def rest_sheets(stage, pdir, tmp):
    face_closeup(stage, pdir, tmp)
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
    img = sheet(rows[0] + rows[1], 3, 300, (0.8, 0.8, 0.82),
                title="sprig rest: front, 3/4 (30 deg), 64 px (1x and 3x)")
    save_png(img, os.path.join(pdir, "rest_sheet.png"))
    yaws = (-30, -15, 0, 15, 30, 90, 150, 180)
    cells = []
    for mode in ("standin", "silhouette"):
        for yaw in yaws:
            stage.set_yaw(yaw)
            p = stage.render(os.path.join(tmp, "yaw_%s_%d.png" % (mode, yaw)), 200, mode=mode)
            cells.append(over_bg(load_png(p), BG_LIGHT))
    stage.set_yaw(0)
    img = sheet(cells, len(yaws), 200, BG_LIGHT, title="yaw -30 -15 0 15 30 90 150 180: stand-in and silhouette")
    save_png(img, os.path.join(pdir, "yaw_sweep.png"))
    cells = []
    for lit in (False, True):
        for vid in S.VARIANTS:
            stage.set_variant(vid)
            for yaw in (0, 35):
                stage.set_yaw(yaw)
                stage.pose(None, 0)
                if lit:
                    stage.set_value("blush", 1.0)
                    stage.set_value("glow", 1.0)
                    _bloom(stage, 1.0)
                    stage.set_value("pollen", 1.0)
                p = stage.render(os.path.join(tmp, "var_%s_%d.png" % (vid, yaw)), 220)
                cells.append(over_bg(load_png(p), BG_LIGHT if yaw == 0 else BG_DARK))
    stage.set_variant(S.DEFAULT_VARIANT)
    stage.set_yaw(0)
    stage.pose(None, 0)
    img = sheet(cells, 8, 220, (0.8, 0.8, 0.82),
                title="variants " + " ".join(S.VARIANTS) + "; lower row: blush, sunlit glow, in bloom")
    save_png(img, os.path.join(pdir, "variants.png"))


def _ffmpeg():
    return os.environ.get("WIBBLE_FFMPEG") or shutil.which("ffmpeg")


def render_sequences(stage, adir, clips, res=200):
    """Every frame of each clip (PNG, and an MP4 with ffmpeg), plus a contact sheet of every other frame."""
    import subprocess
    os.makedirs(adir, exist_ok=True)
    ff = _ffmpeg()
    for c in clips:
        cdir = os.path.join(adir, c.name)
        os.makedirs(cdir, exist_ok=True)
        frames = []
        for f in range(c.N + (0 if c.loop else 1)):
            stage.pose(c.name, f)
            p = stage.render(os.path.join(cdir, "raw.png"), res)
            img = over_bg(load_png(p), BG_LIGHT)
            save_png(img, os.path.join(cdir, "%04d.png" % f))
            frames.append(img)
        os.remove(os.path.join(cdir, "raw.png"))
        step = 2 if c.N <= 72 else 3
        pick = list(range(0, len(frames), step))
        cell = 120
        idx = np.minimum((np.arange(cell) + 0.5) * res / cell, res - 1).astype(int)
        small = [np.ascontiguousarray(0.5 * (fr[idx][:, idx] + fr[np.minimum(idx + 1, res - 1)][:, np.minimum(idx + 1,
                                                                                                         res - 1)]))
                 for fr in (frames[i] for i in pick)]
        img = sheet(small, 12, cell, BG_LIGHT, title="%s, every %d frames (%d f)" % (c.name, step, c.N), pad=3)
        from jelly_font import draw_text
        for k, i in enumerate(pick):
            r, q = divmod(k, 12)
            draw_text(img, str(i), 3 + q * (cell + 3) + 3, 26 + 3 + r * (cell + 3) + 2, (0.4, 0.4, 0.45), scale=1)
        save_png(img, os.path.join(adir, c.name + "_sheet.png"))
        if ff:
            subprocess.run([ff, "-y", "-loglevel", "error", "-framerate", "30", "-i", os.path.join(cdir, "%04d.png"),
                            "-pix_fmt", "yuv420p", "-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2",
                            os.path.join(adir, c.name + ".mp4")], check=False)


# ================================================================ validation
def ctrl_probe(stage, work):
    import creature_export as EX
    import sprig_rig as RG
    rig = stage.rig
    ad = rig.animation_data
    act = bpy.data.actions.new("ctrl_probe")
    ad.action = act
    vals = VA.ctrl_probe_values()
    for f, scale in ((0, 0.0), (10, 1.0)):
        for bone, v in vals.items():
            RG.set_ctrl(rig, bone, v[0] * scale, v[1] * scale, v[2] * scale, frame=f)
    path = os.path.join(work, "probe.glb")
    EX.export_glb(path, [rig], active=rig)
    ad.action = None
    bpy.data.actions.remove(act)
    for b in vals:
        rig.pose.bones[b].location = (0, 0, 0)
    return VA.validate_probe(path, "ctrl_probe", 10)


def readability(stage, work):
    """The leaves stand out of the pot, the plant reads over the pot and the arms beside it at 64 px."""
    rep = {}
    stage.pose(None, 0)
    stage.set_yaw(0)
    p = stage.render(os.path.join(work, "standin_300.png"), 300)
    img = load_png(p)
    lum = VA.luminance(img[..., :3])

    def sample(world, r=1):
        x, y = stage.project(world, 300)
        xi, yi = int(x), int(y)
        return float(np.mean(lum[yi - r:yi + r + 1, xi - r:xi + r + 1]))

    import sprig_geo as G
    leaf = [sample(G.leaf_frame(nm, 0.55)[0] + G.leaf_frame(nm, 0.55)[1] * 0.004, 1) for nm in ("L", "R")]
    pot = [sample(Vector(S.front_point(x, z)), 2) for x, z in ((0.0, 0.18), (0.20, 0.30), (-0.20, 0.30))]
    ll, lp = float(np.mean(leaf)), float(np.median(pot))
    rep["leaf_luminance"] = round(ll, 4)
    rep["pot_luminance"] = round(lp, 4)
    rep["leaf_pot_contrast"] = round(VA.contrast(ll, lp), 2)
    VA.check(VA.contrast(ll, lp) >= 1.15, "leaf-to-pot contrast %.2f < 1.15:1" % VA.contrast(ll, lp))
    p = stage.render(os.path.join(work, "sil_64.png"), 64, mode="silhouette")
    a = load_png(p)[..., 3]
    _, top = stage.project(Vector((0.0, -0.1, S.BODY_TOP)), 64)
    rows = int(math.ceil(top)) + 1
    n = int(np.sum(a[rows:, :] > 0.5))
    rep["plant_px_over_pot_64"] = n
    VA.check(n >= 30, "readability: only %d plant pixels over the pot at 64 px" % n)
    x_arm, _ = stage.project(Vector((S.BELLY_R + 0.012, 0.0, 0.25)), 64)
    cols = int(math.ceil(x_arm))
    _, ztop = stage.project(Vector((0.0, 0.0, 0.30)), 64)
    _, zbot = stage.project(Vector((0.0, 0.0, 0.14)), 64)
    n = int(np.sum(a[int(zbot):int(ztop), cols:] > 0.5))
    rep["arm_px_beside_body_64"] = n
    VA.check(n >= 4, "readability: only %d arm pixels beside the pot at 64 px" % n)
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
    VA.check(len(found) == len(clip_names), "re-import: %d of %d clips found" % (len(found), len(clip_names)))
    mats = sorted(m.name for m in bpy.data.materials)
    VA.check(set(S.MATERIALS) <= set(mats), "re-import: materials %s" % mats)
    return {"bones": len(names), "sockets": len(socks), "actions": len(acts), "materials": len(mats)}


SKATE_MAX = 0.005
FLOOR_MIN = -0.004             # a sole may press 4 mm into the floor (under the contact shadow), no more
HAND_DEPTH_MAX = 0.028         # a hand may press on the pot (a pat, a hug of its rim), not sink in
HAND_HIDDEN = 0.070            # deeper than this the hand is behind the pot out of sight: fine
HAND_TOUCH = {}                # clips where a hand goes into the pot on purpose: depth allowed
# Its window is 1.2 m wide round its origin (src/creature/footprint.rs): no part may reach farther sideways than
# this, with the body turned the runtime's way (25 degrees into a gait's travel and the look's 10, else the look's)
REACH_MAX = 0.56
REACH_GAITS = {"walk_waddle", "walk_start", "jog", "walk_stop", "walk_turn"}
REACH_FREE = {"peek_side_loop", "cling_wall_loop", "hang_top_loop", "hang_snap_drop"}   # at a screen edge on purpose
LEAF_DEPTH_MAX = 0.002         # a leaf's or the bud's vertex may graze the pot this far (its blade is 2.6 mm thick)
LEAF_TOUCH = {}                # clips where a leaf rests on the rim or the soil on purpose: depth allowed


def _mesh_co(ob, dg):
    ev = ob.evaluated_get(dg)
    me = ev.to_mesh()
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    ev.to_mesh_clear()
    return co.reshape(-1, 3)


def pot_depth(rig, pts):
    """How deep points of the posed rig (armature space, (n, 3)) are in the pot's solid (S.pot_depth)."""
    def deform(b):
        pb = rig.pose.bones[b]
        return np.array(pb.matrix @ pb.bone.matrix_local.inverted())

    return S.pot_depth(pts, deform("cog"), deform("crown"))


def leaf_parts(stage):
    """The vertex sets the leaf check watches: each leaf's blade and the bud (its calyx, sepals and petals)."""
    import sprig_geo as G
    li = G.ANALYTIC["sprig_leaves"]["info"][:, 0]
    out = {"leaf_%s" % nm: ("sprig_leaves", np.where(li == k)[0]) for k, nm in enumerate(S.LEAF_NAMES)}
    out["bud"] = ("sprig_bud", None)
    out["petals"] = ("sprig_petals", None)
    return out


def leaf_depths(stage, dg):
    """Per part (leaf_L, leaf_R, leaf_B, bud), the deepest vertex in the pot: (depth, region)."""
    cache = {}
    res = {}
    for part, (obn, idx) in leaf_parts(stage).items():
        if obn not in cache:
            cache[obn] = _mesh_co(stage.parts[obn], dg)
        co = cache[obn] if idx is None else cache[obn][idx]
        d, reg = pot_depth(stage.rig, co)
        k = int(np.argmax(d))
        key = "bud" if part == "petals" else part
        if key not in res or d[k] > res[key][0]:
            res[key] = (float(d[k]), int(reg[k]))
    return res


# the engine's lean toward the light over its clips (src/motion/light.rs), simulated at its extremes on the rest pose
# and on idle_breathe's frames: light (dx across, dy up) scaled by 1 - 0.6 x droop, droop 0.6 at night, 0.8 alone
LIGHT_DX = (-1.0, -0.5, 0.0, 0.5, 1.0)
LIGHT_DY = (0.15, 0.35, 0.7, 1.0)     # its upward part: never under SUN_LIFT, SKY (0.35, 0.45), a little overshoot
LIGHT_DROOP = (0.0, 0.6, 0.8)
LIGHT_BOW = (("stem_02", 0.07), ("stem_03", 0.12), ("bud", 0.3))     # light.rs BOW: radians at a whole droop
LIGHT_FRAMES_STEP = 3


def light_turns(dx, dy, droop, across=None, up=None):
    """Per bone, the turn the engine's light layer puts on it (a rotation in creature axes about the bone's head, as
    light.rs applies it: across, then up, then the droop pose and the bud's bow), Blender axes."""
    import sprig_clips as CL
    from mathutils import Matrix
    across = CL.LIGHT_ACROSS if across is None else across
    up = CL.LIGHT_UP if up is None else up
    k = 1.0 - 0.6 * droop
    ax, ay = dx * k, dy * k
    turns = {}

    def turn(bone, m):
        turns[bone] = m @ turns.get(bone, Matrix.Identity(3))

    for b, deg in across.items():
        # its top toward +X: about glTF -Z, Blender +Y
        turn(b, Matrix.Rotation(math.radians(deg * ax), 3, "Y"))
    for b, deg in up.items():
        nm = b.split("_")[1]
        turn(b, Matrix.Rotation(math.radians(deg * ay), 3, CL.LEAF_AXES[nm][1]))
    if droop > 1e-4:
        for nm in S.LEAF_NAMES:
            l, sw, r = CL.LEAF_POSES["droop"][nm]
            for b, share in (("leaf_%s_01" % nm, CL.LEAF_SHARE[0]), ("leaf_%s_02" % nm, CL.LEAF_SHARE[1])):
                turn(b, CL.leaf_matrix(nm, l * share[0] * droop, sw * share[1] * droop, r * share[2] * droop))
        for b, a in LIGHT_BOW:
            turn(b, Matrix.Rotation(a * droop, 3, "X"))
    return turns


def light_check(stage, across=None, up=None, fail=True):
    """The engine's light lean and droop over the rest pose and idle_breathe never put a leaf or the bud into the
    pot: every (dx, dy, droop) of the grid above, on each sampled frame. Returns the report (and fails past
    LEAF_DEPTH_MAX)."""
    from mathutils import Matrix
    rig = stage.rig
    ad = rig.animation_data
    frames = [(None, 0)]
    if "idle_breathe" in stage.clips:
        c = stage.clips["idle_breathe"]
        frames += [("idle_breathe", f) for f in range(0, c.N, LIGHT_FRAMES_STEP)]
    worst, worst_at = 0.0, None
    per = {}
    for clip, f in frames:
        stage.pose(clip, f)
        base = {pb.name: pb.matrix_basis.copy() for pb in rig.pose.bones}
        act, slot = ad.action, ad.action_slot
        ad.action = None
        for droop in LIGHT_DROOP:
            for dx in LIGHT_DX:
                for dy in LIGHT_DY:
                    for b, m in light_turns(dx, dy, droop, across, up).items():
                        pb = rig.pose.bones[b]
                        B = pb.bone.matrix_local.to_3x3()
                        loc, rot, sc = base[b].decompose()
                        r = (B.inverted() @ m @ B) @ rot.to_matrix()
                        pb.matrix_basis = Matrix.LocRotScale(loc, r.to_quaternion(), sc)
                    bpy.context.view_layer.update()
                    dg = bpy.context.evaluated_depsgraph_get()
                    for part, (d, reg) in leaf_depths(stage, dg).items():
                        key = "dx %+.1f dy %+.0f droop %.1f" % (dx, dy, droop)
                        per[key] = max(per.get(key, 0.0), d)
                        if d > worst:
                            worst, worst_at = d, (clip or "rest", f, dx, dy, droop, part)
        for pb in rig.pose.bones:
            pb.matrix_basis = base[pb.name]
        ad.action = act
        if act is not None and slot is not None:
            ad.action_slot = slot
    stage.pose(None, 0)
    rep = {"leaf_depth_max_m": round(worst, 4), "frames": len(frames),
           "grid": {"dx": list(LIGHT_DX), "dy": list(LIGHT_DY), "droop": list(LIGHT_DROOP)},
           "worst": None if worst_at is None else {"clip": worst_at[0], "frame": worst_at[1], "dx": worst_at[2],
                                                    "dy": worst_at[3], "droop": worst_at[4], "part": worst_at[5]},
           "depth_by_light": {k: round(v, 4) for k, v in per.items() if v > 0.0}}
    if fail:
        VA.check(worst <= LEAF_DEPTH_MAX, "the light's lean: a leaf goes %.4f m into the pot (%s frame %d, dx %.1f, "
                 "dy %.1f, droop %.1f, %s)" % ((worst,) + tuple(worst_at or ("", 0, 0, 0, 0, ""))))
    return rep


def motion_check(stage, airborne, no_skate, only=None):
    """Per clip and frame: the pot squashes within the limits, planted feet do not skate, grounded clips never
    sink under the floor, the hands never sink into the pot, no leaf and not the bud goes into it (its wall, its
    rim or its soil), nothing reaches out of the window."""
    rig = stage.rig
    legs, body = stage.parts["sprig_legs"], stage.parts["sprig_body"]
    polys = [tuple(p.vertices) for p in body.data.polygons]
    lco = np.array([tuple(v.co) for v in legs.data.vertices])
    foot_idx = {"L": np.where((lco[:, 0] > 0) & (lco[:, 2] < 0.075))[0],
                "R": np.where((lco[:, 0] < 0) & (lco[:, 2] < 0.075))[0]}
    lo_s, hi_s = S.SQUASH_LIMITS
    rep = {"cog_scale_range": {}, "planted_foot_skate_max_m": {}, "lowest_point_m": {}, "hand_depth_max_m": {},
           "leaf_depth_max_m": {}, "reach_m": {}}
    wide = [o for o in stage.parts.values() if o.type == "MESH"]
    fails = []
    for c in stage.clip_list:
        if only and c.name not in only:
            continue
        d = stage.data[c.name]["cog"]["scale"]
        lo = min(min(s) for s in d)
        hi = max(max(s) for s in d)
        rep["cog_scale_range"][c.name] = [round(lo, 4), round(hi, 4)]
        if lo < lo_s - 1e-6 or hi > hi_s + 1e-6:
            fails.append("%s: the pot scales %.3f..%.3f (limits %.2f..%.2f)" % (c.name, lo, hi, lo_s, hi_s))
        stage.pose(c.name, 0)
        low, depth = 1.0, 0.0
        low_at, depth_at = None, None
        yaw = math.radians(35.0 if c.name in REACH_GAITS else 10.0)
        reach, reach_at = 0.0, None
        leaf_d, leaf_at = 0.0, None
        contact = {"L": [], "R": []}
        for f in range(c.N + 1):
            bpy.context.scene.frame_set(f)
            dg = bpy.context.evaluated_depsgraph_get()
            M = rig.matrix_world
            lv = _mesh_co(legs, dg)
            for sd in ("L", "R"):
                zmin = float(lv[foot_idx[sd], 2].min())
                head = M @ rig.pose.bones["foot_" + sd].head
                contact[sd].append((zmin <= S.FOOT_SOLE_Z + 0.003, head.x, head.y))
            if float(lv[:, 2].min()) < low:
                low, low_at = float(lv[:, 2].min()), (f, "legs")
            for part, (dd_, reg) in leaf_depths(stage, dg).items():
                if dd_ > leaf_d:
                    leaf_d, leaf_at = dd_, (f, part, ("", "wall", "soil")[reg])
            if f % 2 == 0 or f == c.N:
                for ob in wide:
                    co = _mesh_co(ob, dg) @ np.array(ob.matrix_world)[:3, :3].T + np.array(ob.matrix_world)[:3, 3]
                    for a in (-yaw, yaw):
                        r = float(np.abs(co[:, 0] * math.cos(a) - co[:, 1] * math.sin(a)).max())
                        if r > reach:
                            reach, reach_at = r, (f, ob.name)
                bc = _mesh_co(body, dg)
                if float(bc[:, 2].min()) < low:
                    low, low_at = float(bc[:, 2].min()), (f, "body")
                bvh = BVHTree.FromPolygons([Vector(v) for v in bc], polys)
                for sd in ("L", "R"):
                    hc = M @ rig.pose.bones["hand_" + sd].head
                    tip = M @ rig.pose.bones["hand_" + sd].tail
                    centre = hc + (tip - hc) * (S.HAND_C / (S.HAND_C + S.PALM_R[2]))
                    loc, n, _, _ = bvh.find_nearest(centre)
                    if loc is not None:
                        inside = -(centre - loc).dot(n)
                        dd = inside + S.PALM_R[0]
                        if dd < HAND_HIDDEN and dd > depth:
                            depth, depth_at = dd, (f, sd)
        skate, skate_at = 0.0, None
        for sd in ("L", "R"):
            run = None
            for f, (on, x, y) in enumerate(contact[sd]):
                if not on:
                    run = None
                    continue
                if run is None:
                    run = (x, y)
                d_ = math.hypot(x - run[0], y - run[1])
                if d_ > skate:
                    skate, skate_at = d_, (f, sd)
        rep["reach_m"][c.name] = round(reach, 4)
        if reach > REACH_MAX and c.name not in REACH_FREE:
            fails.append("%s: reaches %.3f m sideways, out of its window (frame %d, %s)" % (c.name, reach, *reach_at))
        rep["hand_depth_max_m"][c.name] = round(depth, 4)
        if depth > HAND_TOUCH.get(c.name, HAND_DEPTH_MAX):
            fails.append("%s: a hand sinks %.4f m into the pot (frame %d, side %s)" % (c.name, depth, *depth_at))
        rep["leaf_depth_max_m"][c.name] = round(leaf_d, 4)
        if leaf_d > LEAF_TOUCH.get(c.name, LEAF_DEPTH_MAX):
            fails.append("%s: a leaf goes %.4f m into the pot (frame %d, %s, %s)" % (c.name, leaf_d, *leaf_at))
        if c.name not in no_skate:
            rep["planted_foot_skate_max_m"][c.name] = round(skate, 4)
            if skate > SKATE_MAX:
                fails.append("%s: a planted foot skates %.4f m (frame %d, side %s)" % (c.name, skate, *skate_at))
        if c.name not in airborne:
            rep["lowest_point_m"][c.name] = round(low, 4)
            if low < FLOOR_MIN:
                fails.append("%s: Sprig sinks %.4f m under the floor (frame %d, %s)" % (c.name, low, *low_at))
    stage.pose(None, 0)
    VA.check(not fails, "motion check:\n  " + "\n  ".join(fails))
    rep["summary"] = {
        "cog_scale": [min(v[0] for v in rep["cog_scale_range"].values()),
                      max(v[1] for v in rep["cog_scale_range"].values())],
        "planted_foot_skate_max_m": max(rep["planted_foot_skate_max_m"].values() or [0.0]),
        "lowest_point_m": min(rep["lowest_point_m"].values() or [0.0]),
        "hand_depth_max_m": max(rep["hand_depth_max_m"].values()),
        "leaf_depth_max_m": max(rep["leaf_depth_max_m"].values()),
        "reach_max_m": max(v for k, v in rep["reach_m"].items() if k not in REACH_FREE),
        "limits": {"cog_scale": list(S.SQUASH_LIMITS), "skate": SKATE_MAX, "floor": FLOOR_MIN,
                   "hand_depth": HAND_DEPTH_MAX, "leaf_depth": LEAF_DEPTH_MAX, "reach": REACH_MAX},
    }
    return rep


def run_validation(stage, glb, clip_frames, work, airborne, no_skate, only=None):
    rep = {}
    info = {c.name: (c.N, c.loop, c.hold_last) for c in stage.clip_list}
    for c in stage.clip_list:
        for ev, f in c.events.items():
            VA.check(0 <= f <= c.N, "%s: event %s at frame %d outside the clip" % (c.name, ev, f))
    rep["glb"] = VA.validate_glb(glb, clip_frames, info)
    rep["ctrl_round_trip"] = ctrl_probe(stage, work)
    rep["readability"] = readability(stage, work)
    rep["motion"] = motion_check(stage, airborne, no_skate, only)
    rep["light"] = light_check(stage)
    rep["reimport"] = reimport_check(glb, list(clip_frames))
    return rep
