"""Melow's EEVEE stand-in, contact sheets and render-based checks.

The stand-in is not the real look (the Metal shaders own it): it shows proportions, silhouette, the masks
(stripes, netting, speckles), the glasses, the face and clip timing. Faces are painted per frame from the ctrl
data bones with the jelly's painter in Melow's colours, its mouth with its own (a small relaxed smile).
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
import melow_spec as S
import melow_validate as VA
from creature_sheet import BG_DARK, BG_LIGHT, load_png, over_bg, save_png, sheet, strip_frames, upscale

EYE_W, EYE_H = JP.EYE_W, JP.EYE_H
MOUTH_PX, MOUTH_M = JP.MOUTH_PX, JP.MOUTH_M
CAM_AIM_Z = 0.43
CAM_SCALE = 1.20


def srgb(h):
    return np.array(S.hex_to_srgb(h))


def face_colors(variant=S.DEFAULT_VARIANT):
    v = dict(zip(S.VARIANT_SLOTS, S.VARIANTS[variant][2]))
    rind = srgb(v["rind"])
    return {"lid": rind * 0.96, "ink": srgb(S.FIXED_COLORS["pupil"]),
            "cream": srgb(S.FIXED_COLORS["sclera"]), "iris_L": srgb(v["iris"]), "iris_R": srgb(v["iris"]),
            "plum": srgb(S.FIXED_COLORS["mouth_interior"]), "tongue": srgb(v["cheek"]) * 0.9,
            "mouth_w": S.MOUTH_W, "line": srgb(v["stem"]) * 0.75}


def paint_mouth(ctrl, frame, colors):
    """Melow's mouth decal: its smile (0) is small and relaxed, a touch higher at its left corner (screen
    right); the other shapes are the jelly's, in its line colour."""
    shape, op, wz = ctrl["mouth"]
    shape = int(round(shape))
    if shape != 0:
        cc = dict(colors)
        cc["ink"] = colors["line"]
        return JP.paint_mouth(ctrl, frame, cc)
    m = (np.arange(MOUTH_PX) + 0.5) / MOUTH_PX * MOUTH_M - MOUTH_M / 2
    X, Y = np.meshgrid(m, m)
    aa = MOUTH_M / MOUTH_PX * 1.2
    sw = 0.0029
    ink = colors["line"]
    col = np.zeros((MOUTH_PX, MOUTH_PX, 3))
    alpha = np.zeros((MOUTH_PX, MOUTH_PX))

    def over(c, cov):
        nonlocal col, alpha
        cov = np.clip(cov, 0, 1)
        col = col * (1 - cov[..., None]) + np.asarray(c) * cov[..., None]
        alpha = np.maximum(alpha, cov)

    hw = 0.5 * colors["mouth_w"] * (1 + 0.35 * wz) * 0.82
    depth = 0.006 + 0.008 * max(-1.0, min(1.0, wz))
    xs = np.linspace(-hw, hw, 30)
    pts = [(x, -depth * (1 - (x / hw) ** 2) + 0.0045 * (x / hw + 1.0) * 0.5 * (x > 0)) for x in xs]
    over(ink, JP.sstep(sw + aa, sw - aa, JP._seg_dist(X, Y, pts)))
    # a little dimple at its raised corner
    over(ink, JP.sstep(sw * 0.8 + aa, sw * 0.8 - aa, JP._seg_dist(X, Y, [(hw, 0.0045), (hw + 0.004, 0.0075)])))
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
        self._dust()
        self._toys()

    # ------------------------------------------------------------ materials
    def _materials(self):
        masks = bpy.data.images["melow_masks"]
        self.eye_img = {s: _img("melow_eye_%s_preview" % s, EYE_W, EYE_H) for s in ("L", "R")}
        self.mouth_img = _img("melow_mouth_preview", MOUTH_PX, MOUTH_PX)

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
            return vsep.outputs

        P = S.PALETTE

        # the rind
        m = bpy.data.materials["M_body"]
        nt, bsdf = _principled(m)
        R, Gc, B, A = masks_of(nt)
        ao = vcol(nt)[0]
        c = rgb(nt, "rind", P["rind"])
        c = mix(nt, c, rgb(nt, "stripe", P["stripe"]), R)
        c = mix(nt, c, rgb(nt, "net", P["net"]), B)
        c = mix(nt, c, mix(nt, rgb(nt, "rind", P["rind"]), (1.0, 1.0, 1.0, 1.0), S.SPECKLE_MIX), A)
        blush = value(nt, "blush", 0.0)
        c = mix(nt, c, rgb(nt, "cheek", P["cheek"]), math_(nt, "MULTIPLY", math_(nt, "MULTIPLY", Gc, blush), 0.75))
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
        sheen = value(nt, "sheen", 0.0)
        bsdf.inputs["Roughness"].default_value = 0.42
        bsdf.inputs["Coat Weight"].default_value = 0.25
        bsdf.inputs["Coat Roughness"].default_value = 0.3
        nt.links.new(math_(nt, "ADD", 0.25, math_(nt, "MULTIPLY", sheen, 0.6)), bsdf.inputs["Coat Weight"])

        # the limbs: arms, hands, legs and feet; the soles lighter
        m = bpy.data.materials["M_feet"]
        nt, bsdf = _principled(m)
        R, Gc, B, A = masks_of(nt)
        ao = vcol(nt)[0]
        c = rgb(nt, "limb", P["limb"])
        c = mix(nt, c, rgb(nt, "limb", P["limb"], 1.6), B)
        c = vmul(nt, c, math_(nt, "ADD", 0.6, math_(nt, "MULTIPLY", ao, 0.4)))
        nt.links.new(c, bsdf.inputs["Base Color"])
        bsdf.inputs["Roughness"].default_value = 0.6

        for name, slot, k, rough in (("M_stem", "stem", 1.0, 0.7), ("M_brow", "stem", 0.7, 0.75)):
            m = bpy.data.materials[name]
            nt, bsdf = _principled(m)
            nt.links.new(rgb(nt, slot, P[slot], k), bsdf.inputs["Base Color"])
            bsdf.inputs["Roughness"].default_value = rough

        m = bpy.data.materials["M_leaf"]
        nt, bsdf = _principled(m)
        R, Gc, B, A = masks_of(nt)
        c = mix(nt, rgb(nt, "leaf", P["leaf"]), rgb(nt, "leaf", P["leaf"], 0.6), R)
        nt.links.new(c, bsdf.inputs["Base Color"])
        bsdf.inputs["Roughness"].default_value = 0.5
        m.use_backface_culling = False

        m = bpy.data.materials["M_glasses_frame"]
        nt, bsdf = _principled(m)
        nt.links.new(rgb(nt, "frame", P["frame"]), bsdf.inputs["Base Color"])
        bsdf.inputs["Roughness"].default_value = 0.22
        bsdf.inputs["Coat Weight"].default_value = 0.7
        bsdf.inputs["Coat Roughness"].default_value = 0.08

        # the lenses: dark and glossy, the sky in their upper half, a glint
        m = bpy.data.materials["M_glasses_lens"]
        nt, bsdf = _principled(m)
        base = nt.nodes.new("ShaderNodeRGB")
        base.outputs[0].default_value = S.hex_lin(S.FIXED_COLORS["lens"])
        nt.links.new(base.outputs[0], bsdf.inputs["Base Color"])
        uv = nt.nodes.new("ShaderNodeUVMap")
        uv.uv_map = "UV0"
        sp = nt.nodes.new("ShaderNodeSeparateXYZ")
        nt.links.new(uv.outputs[0], sp.inputs[0])
        sky_band = math_(nt, "MULTIPLY", math_(nt, "SUBTRACT", sp.outputs[1], 0.45), 1.8)
        sky_band = math_(nt, "MAXIMUM", math_(nt, "MINIMUM", sky_band, 1.0), 0.0)
        streak = math_(nt, "MAXIMUM", math_(nt, "SUBTRACT", 1.0, math_(nt, "ABSOLUTE", math_(
            nt, "MULTIPLY", math_(nt, "SUBTRACT", math_(nt, "ADD", sp.outputs[0], math_(nt, "MULTIPLY", sp.outputs[1],
                                                                                        0.6)), 0.75), 9.0))), 0.0)
        glint = value(nt, "lens_glint", 0.0)
        strength = math_(nt, "ADD", math_(nt, "MULTIPLY", sky_band, 0.55), math_(nt, "MULTIPLY", streak,
                                                                                 math_(nt, "ADD", 0.25, glint)))
        sky = nt.nodes.new("ShaderNodeRGB")
        sky.outputs[0].default_value = S.hex_lin(S.FIXED_COLORS["lens_sky"])
        nt.links.new(sky.outputs[0], bsdf.inputs["Emission Color"])
        nt.links.new(strength, bsdf.inputs["Emission Strength"])
        bsdf.inputs["Roughness"].default_value = 0.05
        bsdf.inputs["Coat Weight"].default_value = 1.0
        bsdf.inputs["Coat Roughness"].default_value = 0.02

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

        m = bpy.data.materials["M_prop"]
        nt, bsdf = _principled(m)
        vc = vcol(nt)
        c = mix(nt, S.hex_lin(S.FIXED_COLORS["juice"]), S.hex_lin(S.FIXED_COLORS["juice_label"]), vc[2])
        c = mix(nt, c, S.hex_lin(S.FIXED_COLORS["straw"]), vc[1])
        nt.links.new(vmul(nt, c, vc[0]), bsdf.inputs["Base Color"])
        bsdf.inputs["Roughness"].default_value = 0.5

    def set_variant(self, variant):
        self.variant = variant
        v = dict(zip(S.VARIANT_SLOTS, S.VARIANTS[variant][2]))
        for slot, nodes in self.colors.items():
            for n, k in nodes:
                col = S.hex_lin(v[slot])
                n.outputs[0].default_value = tuple(c * k for c in col[:3]) + (1.0,)

    def set_value(self, name, v):
        for n in self.values.get(name, []):
            n.outputs[0].default_value = float(v)

    # ------------------------------------------------------------ dust puff (a stand-in for the runtime's particles)
    def _dust(self):
        import bmesh
        m = bpy.data.materials.new("preview_dust")
        nt, bsdf = _principled(m)
        bsdf.inputs["Base Color"].default_value = S.hex_lin(S.FIXED_COLORS["dust"])
        bsdf.inputs["Roughness"].default_value = 1.0
        a = nt.nodes.new("ShaderNodeValue")
        a.outputs[0].default_value = 0.0
        self.dust_alpha = a
        nt.links.new(a.outputs[0], bsdf.inputs["Alpha"])
        try:
            m.surface_render_method = "BLENDED"
        except Exception:
            pass
        self.dust = []
        for k in range(8):
            me = bpy.data.meshes.new("preview_dust_%d" % k)
            bm = bmesh.new()
            bmesh.ops.create_icosphere(bm, subdivisions=2, radius=1.0)
            bm.to_mesh(me)
            bm.free()
            for p in me.polygons:
                p.use_smooth = True
            me.materials.append(m)
            ob = bpy.data.objects.new("preview_dust_%d" % k, me)
            self.scene.collection.objects.link(ob)
            ob.hide_render = True
            side = -1.0 if k % 2 else 1.0
            self.dust.append((ob, side, k // 2))

    def _toys(self):
        """Stand-ins of the toys its own play draws at socket_toy (the engine draws the real ones): a beach ball,
        a juice box and its tray, hidden but in those clips."""
        import bmesh
        import melow_clips_toys as TY

        def mat(name, hexc):
            m = bpy.data.materials.new(name)
            _, bsdf = _principled(m)
            bsdf.inputs["Base Color"].default_value = S.hex_lin(hexc)
            bsdf.inputs["Roughness"].default_value = 0.4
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
        bmesh.ops.create_uvsphere(bm, u_segments=24, v_segments=12, radius=TY.BALL_R)
        self.toy_ball = obj("preview_ball", bm, mat("preview_ball", "#E8443A"))
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1.0)
        bmesh.ops.scale(bm, vec=TY.BOX, verts=bm.verts)
        self.toy_box = obj("preview_box", bm, mat("preview_box", "#FF8A3D"))
        bm = bmesh.new()
        bmesh.ops.create_cone(bm, cap_ends=True, segments=32, radius1=TY.TRAY_R, radius2=TY.TRAY_R * 0.95,
                              depth=0.027)
        bmesh.ops.translate(bm, vec=(0.0, 0.0, 0.0135), verts=bm.verts)
        self.toy_tray = obj("preview_tray", bm, mat("preview_tray", "#C9A46A"))

    def _toys_at(self, clip, f):
        for ob in (self.toy_ball, self.toy_box, self.toy_tray):
            ob.hide_render = True
        c = self.clips.get(clip) if clip else None
        if c is None or c.toy is None:
            return
        p = self.rig.matrix_world @ self.rig.pose.bones["toy"].head
        if c.toy["kind"] == "ball":
            self.toy_ball.location = p
            self.toy_ball.hide_render = False
            return
        stand = c.toy["stand"]
        self.toy_tray.location = self.rig.matrix_world @ Vector((stand, 0.0, 0.0))
        self.toy_tray.hide_render = False
        # the box in its hand from its hold to its eat; on the tray before
        cues = sorted(c.toy["cues"], key=lambda q: q["frame"])
        shown = True
        for q in cues:
            if q["frame"] <= f and q.get("eat"):
                shown = False
            if q["frame"] <= f and q.get("hold"):
                shown = True
        self.toy_box.location = p
        self.toy_box.rotation_euler = self.rig.matrix_world.to_euler()
        self.toy_box.hide_render = not shown

    def _dust_at(self, clip, f):
        for ob, _, _ in self.dust:
            ob.hide_render = True
        if clip is None:
            return
        c = self.clips[clip]
        for name, ef in c.events.items():
            if not name.startswith("dust_puff"):
                continue
            t = f - ef
            if t < 0 or t > 12:
                continue
            u = t / 12.0
            self.dust_alpha.outputs[0].default_value = 0.6 * (1.0 - u) ** 1.3
            for ob, side, ring in self.dust:
                r = 0.018 + 0.026 * u + 0.005 * ring
                x = side * (0.16 + 0.05 * ring + 0.14 * (1 - (1 - u) ** 2))
                ob.location = (x, -0.05 + 0.04 * ring, 0.02 + 0.01 * ring + 0.05 * u)
                ob.scale = (r, r, r * 0.8)
                ob.hide_render = False

    # ------------------------------------------------------------ camera, lights, world
    def _camera_and_lights(self):
        sc = self.scene
        cam = bpy.data.cameras.new("melow_cam")
        cam.type = "ORTHO"
        cam.ortho_scale = CAM_SCALE
        cam.clip_end = 20.0
        co = bpy.data.objects.new("melow_cam", cam)
        sc.collection.objects.link(co)
        pitch = math.radians(6.0)
        co.location = (0.0, -5.0 * math.cos(pitch), CAM_AIM_Z + 5.0 * math.sin(pitch))
        co.rotation_euler = (math.radians(90.0) - pitch, 0.0, 0.0)
        sc.camera = co
        self.cam = co
        for name, hexc, strength, d in (("key", "#FFF4E2", 3.2, (-0.45, -0.55, 0.70)),
                                        ("back", "#E8F4FF", 2.2, (0.55, 0.65, 0.50))):
            L = bpy.data.lights.new("melow_" + name, "SUN")
            L.color = S.hex_lin(hexc)[:3]
            L.energy = strength
            L.angle = math.radians(8.0)
            ob = bpy.data.objects.new("melow_" + name, L)
            sc.collection.objects.link(ob)
            ob.rotation_euler = Vector((0, 0, 1)).rotation_difference(Vector(d).normalized()).to_euler()
        world = bpy.data.worlds.new("melow_world")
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
                    "mouth": z, "fx": z, "glasses": z}
        d = self.data[clip]

        def g(b):
            return tuple(d[b]["loc"][f])

        return {"gaze": g("ctrl_gaze"), "pupil": d["ctrl_gaze"]["scale"][f].x,
                "lid_L": g("ctrl_lid_L"), "lid_R": g("ctrl_lid_R"),
                "tilt_L": d["ctrl_lid_L"]["quat"][f].to_euler("XYZ").z,
                "tilt_R": d["ctrl_lid_R"]["quat"][f].to_euler("XYZ").z,
                "mouth": g("ctrl_mouth"), "fx": g("ctrl_fx"), "glasses": g("ctrl_glasses")}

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
        blush, sheen, _ = ctrl["fx"]
        self.set_value("blush", blush)
        self.set_value("sheen", min(sheen, 1.0) if sheen < 1.0 else 0.7)
        glint = ctrl["glasses"][0]
        self.set_value("lens_glint", glint if glint < 1.0 else 2.5 * math.sin(math.pi * (glint % 1.0)))
        self._dust_at(clip, f)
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
        own = "  (melow)" if c.name in OWN else ""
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
        _strip_sheet(stage, chunk, tmp, "melow clips (%d)" % (part // 8 + 1), os.path.join(pdir, name))
    if anim:
        render_sequences(stage, os.path.join(pdir, "anim"), clist)
    stage.pose(None, 0)
    shutil.rmtree(tmp, ignore_errors=True)


def _glasses_down(stage, down):
    """Poses the glasses bone as glasses(down) keys it (the stand-in's close-up)."""
    import creature_anim as CA
    import melow_clips as CL
    info = CA.RigInfo(stage.rig)
    loc, q, _ = CA.to_local(info, "glasses", tuple(CL.glasses_offset(down)),
                            (S.GLASSES_DOWN_DEG * CL.glasses_down(down), 0, 0),
                            (1, 1, 1), (1, 1, 1), (0, 0, 0))
    pb = stage.rig.pose.bones["glasses"]
    pb.location = loc
    pb.rotation_euler = q.to_euler("XYZ")
    bpy.context.view_layer.update()


def face_closeup(stage, pdir, tmp):
    """The face close up: the glasses on, lowered half and all the way (the eyes over the frame), at 3/4."""
    cam = stage.cam.data
    old = (cam.ortho_scale, stage.cam.location.copy())
    cam.ortho_scale = 0.62
    stage.cam.location.z += 0.17
    cells = []
    for yaw in (0, 30):
        for down in (0.0, 0.5, 1.0):
            stage.pose(None, 0)
            stage.set_yaw(yaw)
            _glasses_down(stage, down)
            p = stage.render(os.path.join(tmp, "face_%d_%d.png" % (yaw, int(down * 10))), 300)
            cells.append(over_bg(load_png(p), BG_LIGHT))
    stage.pose(None, 0)
    stage.set_yaw(0)
    cam.ortho_scale, stage.cam.location = old[0], old[1]
    img = sheet(cells, 3, 300, (0.8, 0.8, 0.82), title="face: the glasses on, lowered half and all the way; front, 3/4")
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
                title="melow rest: front, 3/4 (30 deg), 64 px (1x and 3x)")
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
                    stage.set_value("sheen", 1.0)
                    stage.set_value("lens_glint", 1.0)
                p = stage.render(os.path.join(tmp, "var_%s_%d.png" % (vid, yaw)), 220)
                cells.append(over_bg(load_png(p), BG_LIGHT if yaw == 0 else BG_DARK))
    stage.set_variant(S.DEFAULT_VARIANT)
    stage.set_yaw(0)
    stage.pose(None, 0)
    img = sheet(cells, 8, 220, (0.8, 0.8, 0.82),
                title="variants " + " ".join(S.VARIANTS) + "; lower row: blush, rind sheen, lens glint")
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
    import melow_rig as RG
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
    """The sunglasses stand out of the rind, the stem and leaf read over the melon and the arms beside it at
    64 px."""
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

    import melow_geo as G
    lens = [sample(G.lens_point(sx, -0.03, -0.028, S.LENS_T + 0.001), 1) for sx in (1.0, -1.0)]
    rind = [sample(Vector(S.front_point(x, z)), 2) for x, z in ((0.0, 0.30), (0.22, 0.36), (-0.22, 0.36))]
    ll, lr = float(np.mean(lens)), float(np.median(rind))
    con = VA.contrast(ll, lr)
    rep["lens_luminance"] = round(ll, 4)
    rep["rind_luminance"] = round(lr, 4)
    rep["lens_rind_contrast"] = round(con, 2)
    VA.check(con >= 3.0, "lens-to-rind contrast %.2f < 3:1" % con)
    p = stage.render(os.path.join(work, "sil_64.png"), 64, mode="silhouette")
    a = load_png(p)[..., 3]
    _, top = stage.project(Vector((0.0, -0.1, S.HEAD_TOP)), 64)
    rows = int(math.ceil(top)) + 1
    n = int(np.sum(a[rows:, :] > 0.5))
    rep["stem_px_over_head_64"] = n
    VA.check(n >= 4, "readability: only %d stem pixels over the melon at 64 px" % n)
    x_arm, _ = stage.project(Vector((0.335, 0.0, 0.25)), 64)
    cols = int(math.ceil(x_arm))
    _, ztop = stage.project(Vector((0.0, 0.0, 0.33)), 64)
    _, zbot = stage.project(Vector((0.0, 0.0, 0.17)), 64)
    n = int(np.sum(a[int(zbot):int(ztop), cols:] > 0.5))
    rep["arm_px_beside_body_64"] = n
    VA.check(n >= 4, "readability: only %d arm pixels beside the melon at 64 px" % n)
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
HAND_DEPTH_MAX = 0.030       # a hand may press on the rind (a pat, a sip), not sink in (nor pass through it)
# its arms (docs/melow.md, "Its arms"): a palm no farther behind the melon's middle than this (its back half), but
# round the frames a clip keys a hand behind it on purpose (melow_clips.BEHIND: behind its head, behind its back)
BEHIND_Y = 0.10
BEHIND_SLACK = 2             # frames either side of those (melow_clips.arm_bake adds the keys round them)
ELBOW_FLIP_MAX = 60.0        # the bend's plane turns no more than this from one frame to the next (degrees)...
ELBOW_BENT = 25.0            # ...while the elbow is bent at least this much (a straight arm has no bend to flip)
TWIST_FLIP_MAX = 100.0       # the hand turns no more than this from one frame to the next: past it, a whirl
                             # (a quick reach to its glasses turns it up to about 95)
ARM_FLIP_FREE = {}           # clip: frames where a flip is the move (a snap of the wrist)
JUICE_OUT = {"sip_juice", "eat_berry"}
HAND_TOUCH = {}              # clips where a hand goes into the rind on purpose: depth allowed
# Its window is 1.2 m wide round its origin (src/creature/footprint.rs): no part may reach farther sideways than
# this, with the body turned the runtime's way (25 degrees into a gait's travel and the look's 10, else the
# look's)
REACH_MAX = 0.56
REACH_GAITS = {"walk_waddle", "walk_start", "jog", "walk_stop", "walk_stop_right", "walk_turn"}
REACH_FREE = {"peek_side_loop", "cling_wall_loop", "hang_top_loop", "hang_snap_drop"}   # at a screen edge on purpose
GLASSES_OFF = set()          # clips where the glasses leave the face (in a hand): set by melow_clips


# its limbs against the melon (docs/melow.md, "Its arms"): every frame of every clip, the palms, the fingers and the
# arms (capsules along their bones) against the posed melon. A palm or a finger may press on the rind (a pat, a slap
# on its belly, a hand flat on its hip): a little; an arm never passes through it (the tolerance is the tube's
# facets). The upper arm's root is under the rind on purpose (its shoulder rounds out of it): only its outer half.
LIMB_DEPTH_MAX = {"palm": 0.012, "finger": 0.010, "forearm": 0.004, "upper arm": 0.004}
LIMB_TOUCH = {}              # clip: {part: depth} where a part goes into the rind on purpose (none is)
UPPER_FROM = 0.75            # the upper arm checked from this fraction of its length out from the shoulder
# the glasses (frame, temples and lenses) never touch the rind, in any clip, on or lowered or in a hand; nor does a
# hand go through a lens (a fingertip on the bridge, fingers pinching the frame are meant: the frame is not checked)
GLASSES_GAP_MIN = 0.002
LENS_HAND_MAX = 0.006        # a finger may touch a lens (its centre stays out of it), never go into it


def limb_samples(rig):
    """Spheres along its arms and hands at this frame (world space): (side, part, centre, radius)."""
    M = rig.matrix_world
    pb = rig.pose.bones
    out = []
    for sd in ("L", "R"):
        sh, el = M @ pb["arm_%s_01" % sd].head, M @ pb["arm_%s_02" % sd].head
        h = pb["hand_" + sd]
        wr, tip = M @ h.head, M @ h.tail
        for k in range(3):
            t = UPPER_FROM + (1.0 - UPPER_FROM) * k / 2.0
            out.append((sd, "upper arm", sh.lerp(el, t), S.ARM_R[0] + (S.ARM_R[1] - S.ARM_R[0]) * t))
        for k in range(7):
            t = k / 6.0
            out.append((sd, "forearm", el.lerp(wr, t), S.ARM_R[1] + (S.ARM_R[2] - S.ARM_R[1]) * t))
        along = (tip - wr).normalized()
        centre = wr + along * S.HAND_C
        for d in (-0.012, 0.0, 0.014):
            out.append((sd, "palm", centre + along * d, S.PALM_R[0]))
        for n in S.FINGER_NAMES:
            b = pb["%s_%s" % (n, sd)]
            base, ftip = M @ b.head, M @ b.tail
            r = S.FINGERS[n][3]
            for t in (0.0, 0.5, 1.0):
                out.append((sd, "finger", base.lerp(ftip, t), r * (1.0 - 0.12 * t)))
    return out


def _depth(bvh, p, r):
    """How far a sphere (p, r) sinks under the surface in `bvh` (negative: clear of it by that much)."""
    loc, n, _, _ = bvh.find_nearest(p)
    if loc is None:
        return -1.0
    return r - (p - loc).dot(n) if (p - loc).dot(n) < 0 else r - (p - loc).length


def _glasses_points(stage):
    """Indices of the frame's and lenses' vertices the glasses check samples (every few, all the temples')."""
    import melow_geo as G
    fr = stage.parts["melow_glasses_frame"]
    part = G.ANALYTIC["melow_glasses_frame"]["part"]
    idx_f = [i for i in range(len(fr.data.vertices)) if i % (2 if part[i] > 0.75 else 5) == 0]
    idx_l = list(range(0, len(stage.parts["melow_glasses_lens"].data.vertices), 5))
    return idx_f, idx_l


def _mesh_co(ob, dg):
    ev = ob.evaluated_get(dg)
    me = ev.to_mesh()
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    ev.to_mesh_clear()
    return co.reshape(-1, 3)


def _arm_frame(rig):
    """Each arm at this frame, in the melon's rest frame (through the cog): shoulder, elbow, wrist, palm, and the
    hand's turn."""
    M = rig.matrix_world
    pb = rig.pose.bones
    cog = pb["cog"]
    to_rest = (M @ cog.matrix @ cog.bone.matrix_local.inverted()).inverted()
    out = {}
    for sd in ("L", "R"):
        h = pb["hand_" + sd]
        wr, tip = M @ h.head, M @ h.tail
        palm = wr + (tip - wr) * (S.HAND_C / (S.HAND_C + S.PALM_R[2]))
        turn = (to_rest.to_3x3() @ (M @ h.matrix).to_3x3()).normalized().to_quaternion()
        out[sd] = (to_rest @ (M @ pb["arm_%s_01" % sd].head), to_rest @ (M @ pb["arm_%s_02" % sd].head),
                   to_rest @ wr, to_rest @ palm, turn)
    return out


def _meant_frames(keys, n, loop, arm_keys=()):
    """The frames round the keys that mean a hand behind it (BEHIND_SLACK either side): from the first to the
    last; in a loop (where the first and the last are not its ends) each meant key's and, between two of the arm's
    keys going round, the frames from one to the next when both mean it (a pose held behind it, across the loop's
    end too)."""
    if not keys:
        return set()
    keys = {int(round(k)) for k in keys}
    if not loop:
        return set(range(min(keys) - BEHIND_SLACK, max(keys) + BEHIND_SLACK + 1))
    out = {(k + d) % n for k in keys for d in range(-BEHIND_SLACK, BEHIND_SLACK + 1)}
    ks = sorted({int(round(a)) % n for a in arm_keys} | {k % n for k in keys})
    for a, b in zip(ks, ks[1:] + [ks[0] + n]):
        if a % n in keys and b % n in keys:
            out |= {f % n for f in range(a, b + 1)}
    return out


def _arm_check(c, frames):
    """Its arms over the clip: how far behind its middle a palm goes where no key means it (BEHIND_Y), the most
    the elbow's bend and the hand turn from one frame to the next. Returns {name: (value, failure)}."""
    import melow_clips as CL
    meant = CL.BEHIND.get(c.name, {})
    free = ARM_FLIP_FREE.get(c.name, set())
    behind, behind_at = -1.0, None
    flip, flip_at, twist, twist_at = 0.0, None, 0.0, None
    for sd in ("L", "R"):
        keys = meant.get(sd, [])
        meant_at = _meant_frames(keys, len(frames), c.loop, CL.ARM_KEYS.get((c.name, sd), ()))
        for f, fr in enumerate(frames):
            sh, el, wr, palm, x = fr[sd]
            ok = f in meant_at
            if not ok and palm.y > behind:
                behind, behind_at = palm.y, (f, sd)
            if f == 0 or f in free:
                continue
            psh, pel, pwr, _, px = frames[f - 1][sd]
            u0, w0, u1, w1 = pel - psh, pwr - pel, el - sh, wr - el
            if math.degrees(u0.angle(w0, 0.0)) > ELBOW_BENT and math.degrees(u1.angle(w1, 0.0)) > ELBOW_BENT:
                a = math.degrees(u0.cross(w0).angle(u1.cross(w1), 0.0))
                if a > flip:
                    flip, flip_at = a, (f, sd)
            a = math.degrees(px.rotation_difference(x).angle)
            if a > 180.0:
                a = 360.0 - a
            if a > twist:
                twist, twist_at = a, (f, sd)
    rep = {"palm_behind_m": (round(behind, 4), None), "elbow_flip_deg": (round(flip, 1), None),
           "hand_twist_deg": (round(twist, 1), None)}
    if behind > BEHIND_Y:
        rep["palm_behind_m"] = (rep["palm_behind_m"][0], "%s: a hand goes %.3f m behind its middle where no key "
                                "means it (frame %d, side %s)" % (c.name, behind, *behind_at))
    if flip > ELBOW_FLIP_MAX:
        rep["elbow_flip_deg"] = (rep["elbow_flip_deg"][0], "%s: an elbow's bend flips %.0f degrees in a frame "
                                 "(frame %d, side %s)" % (c.name, flip, *flip_at))
    if twist > TWIST_FLIP_MAX:
        rep["hand_twist_deg"] = (rep["hand_twist_deg"][0], "%s: a hand whirls %.0f degrees in a "
                                 "frame (frame %d, side %s)" % (c.name, twist, *twist_at))
    return rep


def motion_check(stage, airborne, no_skate, only=None):
    """Per clip and frame: the body squashes within the limits, planted feet do not skate, grounded clips
    never sink under the floor, the hands never sink into the melon, the juice box stays hidden (but where it
    is drunk), nothing reaches out of the window."""
    rig = stage.rig
    legs, body = stage.parts["melow_legs"], stage.parts["melow_body"]
    polys = [tuple(p.vertices) for p in body.data.polygons]
    lco = np.array([tuple(v.co) for v in legs.data.vertices])
    foot_idx = {"L": np.where((lco[:, 0] > 0) & (lco[:, 2] < 0.075))[0],
                "R": np.where((lco[:, 0] < 0) & (lco[:, 2] < 0.075))[0]}
    lo_s, hi_s = S.SQUASH_LIMITS
    rep = {"cog_scale_range": {}, "planted_foot_skate_max_m": {}, "lowest_point_m": {}, "hand_depth_max_m": {},
           "juice_out_m": {}, "reach_m": {}, "limb_depth_m": {}, "glasses_gap_min_m": {}, "lens_hand_m": {}}
    gl_frame, gl_lens = stage.parts["melow_glasses_frame"], stage.parts["melow_glasses_lens"]
    idx_f, idx_l = _glasses_points(stage)
    lens_polys = [tuple(p.vertices) for p in gl_lens.data.polygons]
    wide = [o for o in stage.parts.values() if o.type == "MESH" and o.name != "melow_juice"]
    fails = []
    for c in stage.clip_list:
        if only and c.name not in only:
            continue
        d = stage.data[c.name]["cog"]["scale"]
        lo = min(min(s) for s in d)
        hi = max(max(s) for s in d)
        rep["cog_scale_range"][c.name] = [round(lo, 4), round(hi, 4)]
        if lo < lo_s - 1e-6 or hi > hi_s + 1e-6:
            fails.append("%s: the body scales %.3f..%.3f (limits %.2f..%.2f)" % (c.name, lo, hi, lo_s, hi_s))
        stage.pose(c.name, 0)
        low, depth = 1.0, 0.0
        low_at, depth_at = None, None
        yaw = math.radians(35.0 if c.name in REACH_GAITS else 10.0)
        reach, reach_at = 0.0, None
        contact = {"L": [], "R": []}
        arm_frames = []
        limb = {}            # part: (depth, frame, side)
        gap, gap_at = 1.0, None
        lens_hit, lens_at = -1.0, None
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
            arm_frames.append(_arm_frame(rig))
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
                    if dd > depth:
                        depth, depth_at = dd, (f, sd)
            samples = limb_samples(rig)
            for sd, part, p, r in samples:
                dd = _depth(bvh, p, r)
                if dd > limb.get(part, (-1.0,))[0]:
                    limb[part] = (dd, f, sd)
            # the glasses against the melon, and the hands against the lenses
            gw = np.array(gl_frame.matrix_world)
            gf = _mesh_co(gl_frame, dg)[idx_f] @ gw[:3, :3].T + gw[:3, 3]
            lw = np.array(gl_lens.matrix_world)
            lc_all = _mesh_co(gl_lens, dg) @ lw[:3, :3].T + lw[:3, 3]
            for q in np.concatenate([gf, lc_all[idx_l]]):
                dd = -_depth(bvh, Vector(q), 0.0)
                if dd < gap:
                    gap, gap_at = dd, f
            near = [(sd, p, r) for sd, part, p, r in samples if part in ("palm", "finger")
                    and float(np.abs(lc_all - np.array(tuple(p))).sum(axis=1).min()) < 0.08]
            if near:
                lbvh = BVHTree.FromPolygons([Vector(v) for v in lc_all], lens_polys)
                for sd, p, r in near:
                    loc, _, _, dist = lbvh.find_nearest(p)
                    if loc is not None and r - dist > lens_hit:
                        lens_hit, lens_at = r - dist, (f, sd)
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
        arm_rep = _arm_check(c, arm_frames)
        for k, v in arm_rep.items():
            rep.setdefault(k, {})[c.name] = v[0]
            if v[1]:
                fails.append(v[1])
        if c.name not in JUICE_OUT:
            moved = max(v.length for v in stage.data[c.name]["juice"]["loc"])
            rep["juice_out_m"][c.name] = round(moved, 5)
            if moved > 1e-5:
                fails.append("%s: the hidden juice box moves %.4f m" % (c.name, moved))
        rep["reach_m"][c.name] = round(reach, 4)
        if reach > REACH_MAX and c.name not in REACH_FREE:
            fails.append("%s: reaches %.3f m sideways, out of its window (frame %d, %s)" % (c.name, reach, *reach_at))
        rep["hand_depth_max_m"][c.name] = round(depth, 4)
        rep["limb_depth_m"][c.name] = {k: round(v[0], 4) for k, v in sorted(limb.items())}
        for part, (dd, f, sd) in sorted(limb.items()):
            if dd > LIMB_TOUCH.get(c.name, {}).get(part, LIMB_DEPTH_MAX[part]):
                fails.append("%s: the %s %s goes %.4f m into the melon (frame %d)" % (c.name, sd, part, dd, f))
        rep["glasses_gap_min_m"][c.name] = round(gap, 4)
        if gap < GLASSES_GAP_MIN:
            fails.append("%s: the glasses come %.4f m from the rind (frame %d; %.3f the least)" % (
                c.name, gap, gap_at, GLASSES_GAP_MIN))
        rep["lens_hand_m"][c.name] = round(lens_hit, 4)
        if lens_hit > LENS_HAND_MAX:
            fails.append("%s: a hand goes %.4f m into a lens (frame %d, side %s)" % (c.name, lens_hit, *lens_at))
        if depth > HAND_TOUCH.get(c.name, HAND_DEPTH_MAX):
            fails.append("%s: a hand sinks %.4f m into the melon (frame %d, side %s)" % (c.name, depth, *depth_at))
        if c.name not in no_skate:
            rep["planted_foot_skate_max_m"][c.name] = round(skate, 4)
            if skate > SKATE_MAX:
                fails.append("%s: a planted foot skates %.4f m (frame %d, side %s)" % (c.name, skate, *skate_at))
        if c.name not in airborne:
            rep["lowest_point_m"][c.name] = round(low, 4)
            if low < FLOOR_MIN:
                fails.append("%s: Melow sinks %.4f m under the floor (frame %d, %s)" % (c.name, low, *low_at))
    stage.pose(None, 0)
    VA.check(not fails, "motion check:\n  " + "\n  ".join(fails))
    rep["summary"] = {
        "cog_scale": [min(v[0] for v in rep["cog_scale_range"].values()),
                      max(v[1] for v in rep["cog_scale_range"].values())],
        "planted_foot_skate_max_m": max(rep["planted_foot_skate_max_m"].values() or [0.0]),
        "lowest_point_m": min(rep["lowest_point_m"].values() or [0.0]),
        "hand_depth_max_m": max(rep["hand_depth_max_m"].values()),
        "limb_depth_max_m": {k: max(v.get(k, -1.0) for v in rep["limb_depth_m"].values()) for k in LIMB_DEPTH_MAX},
        "glasses_gap_min_m": min(rep["glasses_gap_min_m"].values()),
        "lens_hand_max_m": max(rep["lens_hand_m"].values()),
        "palm_behind_max_m": max(rep["palm_behind_m"].values()),
        "elbow_flip_max_deg": max(rep["elbow_flip_deg"].values()),
        "hand_twist_max_deg": max(rep["hand_twist_deg"].values()),
        "reach_max_m": max(v for k, v in rep["reach_m"].items() if k not in REACH_FREE),
        "juice_moved_max_m": max(rep["juice_out_m"].values() or [0.0]),
        "limits": {"cog_scale": list(S.SQUASH_LIMITS), "skate": SKATE_MAX, "floor": FLOOR_MIN,
                   "hand_depth": HAND_DEPTH_MAX, "juice_moved": 0.0, "reach": REACH_MAX, "palm_behind": BEHIND_Y,
                   "elbow_flip": ELBOW_FLIP_MAX, "hand_twist": TWIST_FLIP_MAX, "limb_depth": LIMB_DEPTH_MAX,
                   "glasses_gap": GLASSES_GAP_MIN, "lens_hand": LENS_HAND_MAX},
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
    rep["reimport"] = reimport_check(glb, list(clip_frames))
    return rep
