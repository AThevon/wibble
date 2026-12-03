"""Builds tests/fixtures/mini_jelly.glb, the tiny creature the asset loader's
tests read: four bones (one a non-deform ctrl_* data bone), one socket, one
skinned box with two materials, and two clips.

Usage (from the repository root):
    blender -b --factory-startup -P tools/blender/fixtures/make_fixture.py -- tests/fixtures/mini_jelly.glb

Blender meters, Z up, the creature facing -Y; the exporter writes glTF Y up,
facing +Z. What the tests expect is written down at the end of this file.
"""

import sys

import bmesh
import bpy
from mathutils import Matrix, Vector

FPS = 30
BONES = [
    # name, parent, head, tail, deform
    ("root", None, (0, 0, 0), (0, 0, 0.10), False),
    ("cog", "root", (0, 0, 0.31), (0, 0, 0.40), True),
    ("crown", "cog", (0, 0, 0.45), (0, 0, 0.70), True),
    ("ctrl_mouth", "root", (0.6, 0, 0.70), (0.6, 0, 0.75), False),
]


def out_path():
    args = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    if not args:
        raise SystemExit("usage: ... -- <out.glb>")
    return args[0]


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.fps = FPS
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 1.0
    return scene


def make_rig(scene):
    data = bpy.data.armatures.new("jelly_rig")
    rig = bpy.data.objects.new("jelly_rig", data)
    scene.collection.objects.link(rig)
    rig["jelly_fixture"] = 1
    bpy.context.view_layer.objects.active = rig
    with bpy.context.temp_override(active_object=rig, object=rig):
        bpy.ops.object.mode_set(mode="EDIT")
    for name, parent, head, tail, deform in BONES:
        bone = data.edit_bones.new(name)
        bone.head = head
        bone.tail = tail
        bone.roll = 0.0
        bone.use_deform = deform
        if parent:
            bone.parent = data.edit_bones[parent]
    with bpy.context.temp_override(active_object=rig, object=rig):
        bpy.ops.object.mode_set(mode="OBJECT")
    for pose_bone in rig.pose.bones:
        pose_bone.rotation_mode = "XYZ"
    return rig


def make_socket(scene, rig):
    socket = bpy.data.objects.new("socket_chat", None)
    socket.empty_display_type = "PLAIN_AXES"
    socket.empty_display_size = 0.03
    socket["purpose"] = "chat"
    scene.collection.objects.link(socket)
    socket.parent = rig
    socket.parent_type = "BONE"
    socket.parent_bone = "crown"
    bpy.context.view_layer.update()
    # Bone children hang from the tail: set the world matrix, not a location.
    socket.matrix_world = Matrix.Translation((0, 0, 1.06))
    return socket


def make_body(scene, rig):
    mesh = bpy.data.meshes.new("jelly_body")
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for v in bm.verts:
        v.co = Vector((v.co.x * 0.6, v.co.y * 0.3, v.co.z * 0.7 + 0.35))
    bm.to_mesh(mesh)
    bm.free()
    body = bpy.data.objects.new("jelly_body", mesh)
    scene.collection.objects.link(body)

    for name in ("M_body", "M_eye_L"):
        mesh.materials.append(bpy.data.materials.new(name))
    # The front face (normal -Y) wears the eye material.
    for poly in mesh.polygons:
        poly.material_index = 1 if poly.normal.y < -0.5 else 0
        poly.use_smooth = False

    front = mesh.uv_layers.new(name="UVMap")
    planar = mesh.uv_layers.new(name="UVMap.001")
    for loop in mesh.loops:
        co = mesh.vertices[loop.vertex_index].co
        front.data[loop.index].uv = (co.x + 0.5, co.z)
        planar.data[loop.index].uv = (co.x, co.z - 0.5)

    colors = mesh.color_attributes.new("Col", "FLOAT_COLOR", "POINT")
    for v in mesh.vertices:
        colors.data[v.index].color = (1.0, 0.5, 1.0 if v.co.z > 0.45 else 0.0, 0.25)
    mesh.color_attributes.active_color = colors

    cog = body.vertex_groups.new(name="cog")
    crown = body.vertex_groups.new(name="crown")
    for v in mesh.vertices:
        group = crown if v.co.z > 0.45 else cog
        group.add([v.index], 1.0, "REPLACE")

    body.parent = rig
    modifier = body.modifiers.new("Armature", "ARMATURE")
    modifier.object = rig
    return body


def fcurves_of(action, slot):
    layers = getattr(action, "layers", None)
    if layers:
        return layers[0].strips[0].channelbag(slot).fcurves
    return action.fcurves


def make_clip(rig, name, frames, keys):
    """`keys`: {bone: [(frame, location, rotation_euler, interpolation)]}."""
    action = bpy.data.actions.new(name)
    action.use_fake_user = True
    rig.animation_data_create()
    rig.animation_data.action = action
    if rig.animation_data.action_slot is None and hasattr(action, "slots"):
        rig.animation_data.action_slot = action.slots.new(id_type="OBJECT", name=rig.name)
    slot = rig.animation_data.action_slot
    # Every bone keyed at the first and last frame, so clips never leak.
    for pose_bone in rig.pose.bones:
        pose_bone.location = (0, 0, 0)
        pose_bone.rotation_euler = (0, 0, 0)
        pose_bone.scale = (1, 1, 1)
        for frame in (0, frames):
            for path in ("location", "rotation_euler", "scale"):
                pose_bone.keyframe_insert(path, frame=frame)
    modes = {}
    for bone, bone_keys in keys.items():
        pose_bone = rig.pose.bones[bone]
        for frame, location, rotation, interpolation in bone_keys:
            pose_bone.location = location
            pose_bone.rotation_euler = rotation
            pose_bone.keyframe_insert("location", frame=frame)
            pose_bone.keyframe_insert("rotation_euler", frame=frame)
            modes[(bone, frame)] = interpolation
    # One interpolation per curve: the exporter bakes mixed ones to linear.
    for fcurve in fcurves_of(action, slot):
        bone = fcurve.data_path.split('"')[1]
        constant = any(mode == "CONSTANT" for (b, _), mode in modes.items() if b == bone)
        for point in fcurve.keyframe_points:
            point.interpolation = "CONSTANT" if constant else "LINEAR"
    track = rig.animation_data.nla_tracks.new()
    track.name = name
    track.strips.new(name, 0, action)
    track.mute = True
    rig.animation_data.action = None


def export(path, objects):
    bpy.ops.object.select_all(action="DESELECT")
    for obj in objects:
        obj.select_set(True)
    wanted = {
        "export_format": "GLB",
        "use_selection": True,
        "export_yup": True,
        "export_apply": True,
        "export_texcoords": True,
        "export_normals": True,
        "export_tangents": False,
        "export_vertex_color": "ACTIVE",
        "export_materials": "EXPORT",
        "export_image_format": "NONE",
        "export_skins": True,
        "export_all_influences": False,
        "export_def_bones": False,
        "export_rest_position_armature": True,
        "export_hierarchy_flatten_bones": False,
        "export_animations": True,
        "export_animation_mode": "ACTIONS",
        "export_force_sampling": True,
        "export_frame_step": 1,
        "export_anim_slide_to_zero": True,
        "export_optimize_animation_size": False,
        "export_morph": False,
        "export_draco_mesh_compression_enable": False,
        "export_extras": True,
        "export_cameras": False,
        "export_lights": False,
    }
    known = bpy.ops.export_scene.gltf.get_rna_type().properties.keys()
    missing = [name for name in wanted if name not in known]
    if missing:
        raise SystemExit(f"glTF exporter parameters renamed: {missing}")
    bpy.ops.export_scene.gltf(filepath=path, **wanted)


def main():
    path = out_path()
    scene = clear_scene()
    rig = make_rig(scene)
    socket = make_socket(scene, rig)
    body = make_body(scene, rig)
    # idle_breathe: 30 frames, the crown rises 0.006 m (along its bone, glTF +Y).
    make_clip(
        rig,
        "idle_breathe",
        30,
        {"crown": [(15, (0, 0.006, 0), (0, 0, 0), "LINEAR")]},
    )
    # think_loop: 20 frames, ctrl_mouth set to shape 3, open 0.5, curve -0.25 at
    # frame 10, constant. A bone pointing up with roll 0 has the glTF axes, so
    # its pose location is the data-bone parameter itself.
    make_clip(
        rig,
        "think_loop",
        20,
        {
            "ctrl_mouth": [
                (0, (0, 0, 0), (0, 0, 0), "CONSTANT"),
                (10, (3.0, 0.5, -0.25), (0, 0, 0), "CONSTANT"),
            ],
            "cog": [(10, (0, 0, 0), (0, 0.3, 0), "LINEAR")],
        },
    )
    export(path, [rig, socket, body])
    print(f"wrote {path}")


main()
