"""Caillou's EEVEE stand-in, contact sheets and render-based checks.

The stand-in is not the real look (the Metal shaders own it): it shows proportions, silhouette, the face,
the crystals' light and clip timing. Faces are painted per frame from the ctrl data bones with the jelly's
painter in Caillou's colours; the crystal light follows ctrl_fx.y and ctrl_geode like the shader will.
"""

import math
import os
import shutil

import bpy
import numpy as np
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector
from mathutils.bvhtree import BVHTree

import caillou_spec as S
import caillou_validate as VA
import jelly_preview as JP
from creature_sheet import BG_DARK, BG_LIGHT, load_png, over_bg, save_png, sheet, strip_frames, upscale

EYE_W, EYE_H = JP.EYE_W, JP.EYE_H
MOUTH_PX, MOUTH_M = JP.MOUTH_PX, JP.MOUTH_M
CAM_AIM_Z = 0.43
CAM_SCALE = 1.15


def srgb(h):
    return np.array(S.hex_to_srgb(h))


def face_colors(variant=S.DEFAULT_VARIANT):
    v = dict(zip(S.VARIANT_SLOTS, S.VARIANTS[variant][2]))
    return {"lid": srgb(v["stone"]) * 0.97, "ink": srgb(S.FIXED_COLORS["pupil"]),
            "cream": srgb(S.FIXED_COLORS["sclera"]), "iris_L": srgb(v["iris"]), "iris_R": srgb(v["iris"]),
            "plum": srgb(S.FIXED_COLORS["mouth_interior"]), "tongue": srgb(v["cheek"]) * 0.9,
            "mouth_w": S.MOUTH_W}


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

    # ------------------------------------------------------------ materials
    def _materials(self):
        masks = bpy.data.images["caillou_masks"]
        self.eye_img = {s: _img("caillou_eye_%s_preview" % s, EYE_W, EYE_H) for s in ("L", "R")}
        self.mouth_img = _img("caillou_mouth_preview", MOUTH_PX, MOUTH_PX)

        def value(nt, name, v):
            n = nt.nodes.new("ShaderNodeValue")
            n.outputs[0].default_value = v
            self.values[name] = n
            return n.outputs[0]

        def rgb(nt, name, h):
            n = nt.nodes.new("ShaderNodeRGB")
            n.outputs[0].default_value = S.hex_lin(h)
            self.colors.setdefault(name, []).append(n)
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

        P = S.PALETTE
        # ---- shell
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
        vc = nt.nodes.new("ShaderNodeVertexColor")
        vc.layer_name = "COLOR_0"
        vsep = nt.nodes.new("ShaderNodeSeparateColor")
        nt.links.new(vc.outputs["Color"], vsep.inputs[0])
        ao, conv = vsep.outputs[0], vsep.outputs[1]
        near = vc.outputs["Alpha"]
        c = rgb(nt, "stone", P["stone"])
        c = mix(nt, c, rgb(nt, "speckle", P["speckle"]), math_(nt, "MULTIPLY", B, 0.85))
        c = mix(nt, c, rgb(nt, "rim", P["rim"]), R)
        c = mix(nt, c, rgb(nt, "cavity", P["cavity"]), A)
        # worn ridges a touch lighter, the bottom a touch darker
        c = mix(nt, c, (1.0, 1.0, 1.0, 1.0), math_(nt, "MULTIPLY", math_(nt, "MAXIMUM",
                                                                         math_(nt, "SUBTRACT", conv, 0.5), 0.0), 0.25))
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
        glow = value(nt, "glow", 0.0)
        inner = value(nt, "inner", 0.0)
        spill = math_(nt, "ADD", math_(nt, "MULTIPLY", math_(nt, "MULTIPLY", near, glow), 0.35),
                      math_(nt, "MULTIPLY", math_(nt, "MULTIPLY", A, inner), 2.2))
        nt.links.new(rgb(nt, "crystal_glow", P["crystal_glow"]), bsdf.inputs["Emission Color"])
        nt.links.new(spill, bsdf.inputs["Emission Strength"])
        bsdf.inputs["Roughness"].default_value = 0.58
        bsdf.inputs["Coat Weight"].default_value = 0.18
        bsdf.inputs["Coat Roughness"].default_value = 0.35
        bsdf.inputs["Sheen Weight"].default_value = 0.08
        # ---- crystals: faceted, glassy, lit from within by ctrl_fx.y (a chase above 1)
        m = bpy.data.materials["M_crystal"]
        nt, bsdf = _principled(m)
        vc = nt.nodes.new("ShaderNodeVertexColor")
        vc.layer_name = "COLOR_0"
        vsep = nt.nodes.new("ShaderNodeSeparateColor")
        nt.links.new(vc.outputs["Color"], vsep.inputs[0])
        shade, cid, along = vsep.outputs[0], vsep.outputs[1], vsep.outputs[2]
        base = rgb(nt, "crystal", P["crystal"])
        c = vmul(nt, base, math_(nt, "ADD", 0.70, math_(nt, "MULTIPLY", shade, 0.55)))
        c = mix(nt, c, rgb(nt, "crystal_glow", P["crystal_glow"]), math_(nt, "MULTIPLY", along, 0.35))
        nt.links.new(c, bsdf.inputs["Base Color"])
        n = len(S.CRYSTALS)
        idx = math_(nt, "SUBTRACT", math_(nt, "MULTIPLY", cid, float(n)), 0.5)
        lvl = value(nt, "crystal_level", 0.0)
        head = math_(nt, "MULTIPLY", math_(nt, "FRACT", lvl), float(n))
        dd = math_(nt, "FLOORED_MODULO", math_(nt, "SUBTRACT", head, idx), float(n))
        chase = math_(nt, "MAXIMUM", math_(nt, "SUBTRACT", 1.0, math_(nt, "DIVIDE", dd, 4.0)), 0.0)
        is_chase = math_(nt, "GREATER_THAN", lvl, 0.999)
        uni = math_(nt, "MINIMUM", lvl, 1.0)
        level = math_(nt, "ADD", math_(nt, "MULTIPLY", chase, is_chase),
                      math_(nt, "MULTIPLY", uni, math_(nt, "SUBTRACT", 1.0, is_chase)))
        jitter = value(nt, "crystal_jitter", 1.0)
        level = math_(nt, "MULTIPLY", level, jitter)
        lv2 = math_(nt, "POWER", math_(nt, "MAXIMUM", level, 0.0), 1.6)
        strength = math_(nt, "ADD", 0.02, math_(nt, "MULTIPLY", lv2,
                                                 math_(nt, "ADD", 1.0, math_(nt, "MULTIPLY", along, 2.6))))
        nt.links.new(mix(nt, rgb(nt, "crystal", P["crystal"]), rgb(nt, "crystal_glow", P["crystal_glow"]), 0.55),
                     bsdf.inputs["Emission Color"])
        nt.links.new(strength, bsdf.inputs["Emission Strength"])
        bsdf.inputs["Roughness"].default_value = 0.10
        bsdf.inputs["Coat Weight"].default_value = 1.0
        bsdf.inputs["Coat Roughness"].default_value = 0.04
        bsdf.inputs["Specular IOR Level"].default_value = 0.8
        bsdf.inputs["Subsurface Weight"].default_value = 0.25
        bsdf.inputs["Subsurface Radius"].default_value = (0.06, 0.04, 0.09)
        bsdf.inputs["Subsurface Scale"].default_value = 0.04
        # ---- eyes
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
        # ---- arms and legs
        m = bpy.data.materials["M_feet"]
        nt, bsdf = _principled(m)
        vc = nt.nodes.new("ShaderNodeVertexColor")
        vc.layer_name = "COLOR_0"
        vsep = nt.nodes.new("ShaderNodeSeparateColor")
        nt.links.new(vc.outputs["Color"], vsep.inputs[0])
        c = vmul(nt, rgb(nt, "limbs", P["limbs"]), math_(nt, "ADD", 0.6, math_(nt, "MULTIPLY", vsep.outputs[0], 0.4)))
        nt.links.new(c, bsdf.inputs["Base Color"])
        bsdf.inputs["Roughness"].default_value = 0.55
        bsdf.inputs["Coat Weight"].default_value = 0.15

    def set_variant(self, variant):
        self.variant = variant
        v = dict(zip(S.VARIANT_SLOTS, S.VARIANTS[variant][2]))
        for slot, nodes in self.colors.items():
            for n in nodes:
                n.outputs[0].default_value = S.hex_lin(v[slot])

    # ------------------------------------------------------------ dust puff (a stand-in for the runtime's particles)
    def _dust(self):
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
            import bmesh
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
            self.dust_alpha.outputs[0].default_value = 0.75 * (1.0 - u) ** 1.3
            for ob, side, ring in self.dust:
                r = 0.022 + 0.030 * u + 0.006 * ring
                x = side * (0.17 + 0.05 * ring + 0.16 * (1 - (1 - u) ** 2))
                z = 0.02 + 0.01 * ring + 0.05 * u
                y = -0.05 + 0.04 * ring
                ob.location = (x, y, z)
                ob.scale = (r, r, r * 0.8)
                ob.hide_render = False

    # ------------------------------------------------------------ camera, lights, world
    def _camera_and_lights(self):
        sc = self.scene
        cam = bpy.data.cameras.new("caillou_cam")
        cam.type = "ORTHO"
        cam.ortho_scale = CAM_SCALE
        cam.clip_end = 20.0
        co = bpy.data.objects.new("caillou_cam", cam)
        sc.collection.objects.link(co)
        pitch = math.radians(6.0)
        co.location = (0.0, -5.0 * math.cos(pitch), CAM_AIM_Z + 5.0 * math.sin(pitch))
        co.rotation_euler = (math.radians(90.0) - pitch, 0.0, 0.0)
        sc.camera = co
        self.cam = co
        for name, hexc, strength, d in (("key", "#FFF1DE", 3.4, (-0.45, -0.55, 0.70)),
                                        ("back", "#FFE2B8", 2.4, (0.55, 0.65, 0.50))):
            L = bpy.data.lights.new("caillou_" + name, "SUN")
            L.color = S.hex_lin(hexc)[:3]
            L.energy = strength
            L.angle = math.radians(8.0)
            ob = bpy.data.objects.new("caillou_" + name, L)
            sc.collection.objects.link(ob)
            ob.rotation_euler = Vector((0, 0, 1)).rotation_difference(Vector(d).normalized()).to_euler()
        world = bpy.data.worlds.new("caillou_world")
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
                    "mouth": z, "fx": z, "geode": z}
        d = self.data[clip]

        def g(b):
            return tuple(d[b]["loc"][f])

        return {"gaze": g("ctrl_gaze"), "pupil": d["ctrl_gaze"]["scale"][f].x,
                "lid_L": g("ctrl_lid_L"), "lid_R": g("ctrl_lid_R"),
                "tilt_L": d["ctrl_lid_L"]["quat"][f].to_euler("XYZ").z,
                "tilt_R": d["ctrl_lid_R"]["quat"][f].to_euler("XYZ").z,
                "mouth": g("ctrl_mouth"), "fx": g("ctrl_fx"), "geode": g("ctrl_geode")}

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
        self.mouth_img.pixels.foreach_set(JP.paint_mouth(ctrl, f, fc).astype(np.float32).reshape(-1))
        self.mouth_img.update()
        blush, light, inner = ctrl["fx"]
        bristle, flicker, mode = ctrl["geode"]
        mode = int(round(mode))
        self.values["blush"].outputs[0].default_value = float(blush)
        # the shader's crystal modes, roughly: flicker jitters, twinkle and breathe swell, flash boosts, dim
        jit = 1.0
        if flicker > 0.01:
            jit *= 1.0 - flicker * (0.5 + 0.5 * math.sin(f * 2.7) * math.sin(f * 1.3 + 1.0))
        if mode == 1:
            jit *= 0.8 + 0.2 * math.sin(f * 0.9)
        elif mode == 3:
            jit *= 0.75 + 0.25 * math.sin(f * 2 * math.pi / 120.0)
        elif mode == 4:
            jit *= 1.4
        elif mode == 5:
            jit *= 0.35
        self.values["crystal_level"].outputs[0].default_value = float(light)
        self.values["crystal_jitter"].outputs[0].default_value = float(jit)
        self.values["glow"].outputs[0].default_value = float(min(light, 1.0) * jit)
        self.values["inner"].outputs[0].default_value = float(inner)
        self._dust_at(clip, f)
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
def _strip_sheet(stage, clist, tmp, title, path, n=6, cell=170):
    cells, labels = [], []
    for c in clist:
        frames = strip_frames(c, n)
        for f in frames:
            stage.pose(c.name, f)
            p = stage.render(os.path.join(tmp, "%s_%03d.png" % (c.name, f)), cell)
            cells.append(over_bg(load_png(p), BG_LIGHT))
        own = "  (caillou)" if c.name in OWN else ""
        labels.append("%s%s\n%d f %s\nframes %s" % (c.name, own, c.N, "loop" if c.loop else "once",
                                                     " ".join(str(x) for x in frames)))
    img = sheet(cells, n, cell, BG_LIGHT, labels=labels, label_w=300, title=title)
    save_png(img, path)


OWN = set()


def render_previews(stage, pdir, anim=False, only=None, own=()):
    OWN.clear()
    OWN.update(own)
    os.makedirs(pdir, exist_ok=True)
    tmp = os.path.join(pdir, "_tmp")
    os.makedirs(tmp, exist_ok=True)
    stage.pose(None, 0)
    clist = [c for c in stage.clip_list if not only or c.name in only]
    if not only:
        rest_sheets(stage, pdir, tmp)
    for part in range(0, len(clist), 8):
        chunk = clist[part:part + 8]
        name = "clips_only_%d.png" % (part // 8 + 1) if only else "clips_%d.png" % (part // 8 + 1)
        _strip_sheet(stage, chunk, tmp, "caillou clips (%d)" % (part // 8 + 1), os.path.join(pdir, name))
    if anim:
        render_sequences(stage, os.path.join(pdir, "anim"), clist)
    stage.pose(None, 0)
    shutil.rmtree(tmp, ignore_errors=True)


def rest_sheets(stage, pdir, tmp):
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
                title="caillou rest: front, 3/4 (30 deg), 64 px (1x and 3x)")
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
    # the four variants, front and 3/4, at rest and with the crystals lit
    cells = []
    for lit in (False, True):
        for vid in S.VARIANTS:
            stage.set_variant(vid)
            for yaw in (0, 35):
                stage.set_yaw(yaw)
                stage.pose(None, 0)
                if lit:
                    stage.values["crystal_level"].outputs[0].default_value = 1.0
                    stage.values["glow"].outputs[0].default_value = 1.0
                    stage.values["inner"].outputs[0].default_value = 0.6
                    stage.values["blush"].outputs[0].default_value = 1.0
                p = stage.render(os.path.join(tmp, "var_%s_%d.png" % (vid, yaw)), 220)
                cells.append(over_bg(load_png(p), BG_LIGHT if yaw == 0 else BG_DARK))
    stage.set_variant(S.DEFAULT_VARIANT)
    stage.set_yaw(0)
    stage.pose(None, 0)
    img = sheet(cells, 8, 220, (0.8, 0.8, 0.82),
                title="variants " + " ".join(S.VARIANTS) + "; lower row: crystals lit, blush, inner light")
    save_png(img, os.path.join(pdir, "variants.png"))


def render_sequences(stage, adir, clips, res=200):
    """Every frame of each clip (PNG, and an MP4 with ffmpeg), plus a contact sheet of every other frame."""
    import subprocess
    os.makedirs(adir, exist_ok=True)
    ff = shutil.which("ffmpeg")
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
    import caillou_rig as RG
    import creature_export as EX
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
    """The eyes stand out of the stone, and the crystals read over the shell's top at 64 px."""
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

    import caillou_geo as G
    pup = []
    for side in ("L", "R"):
        c = G.ANALYTIC["caillou_eye_" + side]["center"]
        n = G.ANALYTIC["caillou_eye_" + side]["normal"]
        pup.append(sample(c + n * (S.EYE_D / 2), 1))
    body = [sample(Vector(S.front_point(x, z)), 2) for x, z in ((0.0, 0.56), (0.22, 0.50), (-0.22, 0.50),
                                                                (0.0, 0.30))]
    lp, lb = float(np.mean(pup)), float(np.median(body))
    con = VA.contrast(lp, lb)
    rep["pupil_luminance"] = round(lp, 4)
    rep["stone_luminance"] = round(lb, 4)
    rep["eye_stone_contrast"] = round(con, 2)
    VA.check(con >= 3.0, "eye-to-stone contrast %.2f < 3:1" % con)
    # silhouette at 64 px: pixels above the shell's top row belong to the crystals
    p = stage.render(os.path.join(work, "sil_64.png"), 64, mode="silhouette")
    a = load_png(p)[..., 3]
    _, top = stage.project(Vector((0.0, 0.0, 0.675)), 64)
    rows = int(math.ceil(top)) + 1
    n = int(np.sum(a[rows:, :] > 0.5))
    rep["crystal_px_over_shell_64"] = n
    VA.check(n >= 6, "readability: only %d crystal pixels over the shell at 64 px" % n)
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
HAND_DEPTH_MAX = 0.016       # a mitten may press into the stone (a pat, a hug), not sink in
HAND_HIDDEN = 0.072          # deeper than this the mitten is tucked out of sight (a roll, a dive): fine


def _mesh_co(ob, dg):
    ev = ob.evaluated_get(dg)
    me = ev.to_mesh()
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    ev.to_mesh_clear()
    return co.reshape(-1, 3)


def motion_check(stage, airborne, no_skate, only=None):
    """Per clip and frame: the shell stays rigid (2 to 3 percent at most), planted feet do not skate,
    grounded clips never sink under the floor, the mittens never sink into the stone."""
    rig = stage.rig
    legs, body = stage.parts["caillou_legs"], stage.parts["caillou_body"]
    polys = [tuple(p.vertices) for p in body.data.polygons]
    lco = np.array([tuple(v.co) for v in legs.data.vertices])
    foot_idx = {"L": np.where((lco[:, 0] > 0) & (lco[:, 2] < 0.07))[0],
                "R": np.where((lco[:, 0] < 0) & (lco[:, 2] < 0.07))[0]}
    rep = {"shell_scale_range": {}, "planted_foot_skate_max_m": {}, "lowest_point_m": {},
           "hand_depth_max_m": {}}
    fails = []
    for c in stage.clip_list:
        if only and c.name not in only:
            continue
        d = stage.data[c.name]["cog"]["scale"]
        lo = min(min(s) for s in d)
        hi = max(max(s) for s in d)
        rep["shell_scale_range"][c.name] = [round(lo, 4), round(hi, 4)]
        if lo < 0.97 - 1e-6 or hi > 1.03 + 1e-6:
            fails.append("%s: the shell scales %.3f..%.3f (rigid: 0.97..1.03)" % (c.name, lo, hi))
        stage.pose(c.name, 0)
        low, depth = 1.0, 0.0
        low_at, depth_at = None, None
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
            if f % 2 == 0 or f == c.N:
                bc = _mesh_co(body, dg)
                if float(bc[:, 2].min()) < low:
                    low, low_at = float(bc[:, 2].min()), (f, "shell")
                bvh = BVHTree.FromPolygons([Vector(v) for v in bc], polys)
                for sd in ("L", "R"):
                    if rig.pose.bones["arm_%s_01" % sd].scale.x < 0.8:
                        continue        # tucked into the stone (a roll, a dive)
                    hc = M @ rig.pose.bones["hand_" + sd].head
                    tip = M @ rig.pose.bones["hand_" + sd].tail
                    centre = hc + (tip - hc) * ((S.HAND_C - S.ARM_LEN) / (S.HAND_C + S.HAND_R - S.ARM_LEN))
                    loc, n, _, _ = bvh.find_nearest(centre)
                    if loc is not None:
                        inside = -(centre - loc).dot(n)
                        dd = inside + S.HAND_R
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
        rep["hand_depth_max_m"][c.name] = round(depth, 4)
        if depth > HAND_DEPTH_MAX:
            fails.append("%s: a mitten sinks %.4f m into the stone (frame %d, side %s)" % (c.name, depth, *depth_at))
        if c.name not in no_skate:
            rep["planted_foot_skate_max_m"][c.name] = round(skate, 4)
            if skate > SKATE_MAX:
                fails.append("%s: a planted foot skates %.4f m (frame %d, side %s)" % (c.name, skate, *skate_at))
        if c.name not in airborne:
            rep["lowest_point_m"][c.name] = round(low, 4)
            if low < -0.001:
                fails.append("%s: Caillou sinks %.4f m under the floor (frame %d, %s)" % (c.name, low, *low_at))
    stage.pose(None, 0)
    VA.check(not fails, "motion check:\n  " + "\n  ".join(fails))
    rep["summary"] = {
        "shell_scale": [min(v[0] for v in rep["shell_scale_range"].values()),
                        max(v[1] for v in rep["shell_scale_range"].values())],
        "planted_foot_skate_max_m": max(rep["planted_foot_skate_max_m"].values() or [0.0]),
        "lowest_point_m": min(rep["lowest_point_m"].values() or [0.0]),
        "hand_depth_max_m": max(rep["hand_depth_max_m"].values()),
        "limits": {"shell_scale": [0.97, 1.03], "skate": SKATE_MAX, "floor": -0.001, "hand_depth": HAND_DEPTH_MAX},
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
