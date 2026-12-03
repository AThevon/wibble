"""The jelly's GLB objects and meta.json; the export itself is creature_export's."""

import json

import jelly_spec as S
from creature_export import EXPORT_SETTINGS, canonicalize_indices, check_parameters, export_glb  # noqa: F401


def creature_objects(rig, parts, sockets):
    return [rig] + [parts[n] for n in S.OBJECTS] + list(sockets.values())


def write_meta(path, clips, mask_layout, extra):
    import jelly_props as PR
    meta = {
        "name": "jelly",
        "version": 1,
        "units": "meters, 1.0 m = 150 pt at the default size",
        "coordinates": {
            "blender": "Z up, faces -Y, creature left = +X, bones use _L/_R",
            "gltf": "Y up, faces +Z",
            "origin": "on the ground between the feet",
            "positions": "bones and socket rest_position are Blender meters (Z up); *_gltf fields are glTF (Y up)",
            "total_height": S.TOTAL_HEIGHT,
            "camera": "orthographic, looking toward the creature, pitched 6 deg down",
        },
        "fps": S.FPS,
        "clips": [
            {"name": c.name, "frames": c.N, "duration_s": c.N / S.FPS, "loop": c.loop, "priority": c.priority,
             "layers": c.layers.split(), "hold_last_frame": c.hold_last, "description": c.desc,
             "events": c.events}
            for c in clips
        ],
        "simulation_owned_bones": S.SIM_OWNED,
        "bones": [{"name": n, "parent": p, "head": h, "tail": t, "deform": d} for n, p, h, t, d in S.BONES],
        "sockets": [{"name": n, "parent_bone": b, "rest_position": p,
                     "rest_position_gltf": [p[0], p[2], -p[1]],
                     "contact_normal": nrm,
                     "contact_normal_gltf": [nrm[0], nrm[2], -nrm[1]] if nrm else None,
                     "orientation": ("glTF: socket +Y points along the contact normal (Blender +Z before the Y-up "
                                     "conversion)") if nrm else "aligned with the creature frame"}
                    for n, b, p, nrm in S.SOCKETS],
        "footprint": S.FOOTPRINT,
        "palette": {
            "slots": {k: {"default_name": v[0], "hex": v[1]} for k, v in S.PALETTE.items()},
            "fixed": S.FIXED_COLORS,
            "themes": {k: dict(zip(["body", "freckle", "lining", "cheek", "feet", "loop", "iris"], v))
                       for k, v in S.THEMES.items()},
            "material_slots": {"M_body": "body", "M_feet": "feet", "M_eye_L": "iris_left", "M_eye_R": "iris_right",
                               "M_antenna_stem": "body", "M_antenna_loop": "loop", "M_film": "film (fixed)"},
        },
        "materials": S.MATERIALS,
        "objects": S.OBJECTS,
        "ctrl": {
            "contract": "parameter = delta of the bone's glTF local translation from its bind translation, "
                        "in glTF parent axes (root's glTF frame equals the creature frame: +X creature left, "
                        "+Y up, +Z toward the viewer). Enum channels are keyed CONSTANT and rounded by the runtime.",
            "channels": S.CTRL_SEMANTICS,
            "enum_channels": sorted("%s.%s" % (b, "xyz"[c]) for b, c in S.ENUM_CHANNELS),
            "rest": "all deltas 0: gaze centred, lids open, eye shape 0, mouth shape 0, film coverage 0 (hole open)",
        },
        "masks": mask_layout,
        "props": {
            "files": ["prop_dish.glb", "prop_marble.glb", "prop_foam.glb"],
            "materials": {k: {"hex": v[0], "role": v[1]} for k, v in PR.PROP_MATERIALS.items()},
            "berries": {n: {"node": "prop_berry_" + n, "flash_color": h} for n, h in PR.BERRIES},
        },
    }
    meta.update(extra)
    with open(path, "w") as fh:
        json.dump(meta, fh, indent=1, sort_keys=False)
        fh.write("\n")
    return path
