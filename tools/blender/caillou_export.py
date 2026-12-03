"""Caillou's GLB objects and caillou.meta.json; the export itself is creature_export's."""

import json

import caillou_spec as S
from creature_export import check_parameters, export_glb  # noqa: F401


def creature_objects(rig, parts, sockets):
    return [rig] + [parts[n] for n in S.OBJECTS] + list(sockets.values())


def _bristle_table(pose):
    return {b: {"rot_deg_world": list(v["rot"]), "lscale_along_bone": v["lscale"],
                "move_along_cluster_axis_m": v["loc_along_axis"]} for b, v in pose.items()}


def write_meta(path, clips, mask_layout, extra):
    meta = {
        "name": "caillou",
        "kind": {"id": "caillou", "name": {"en": "Caillou", "fr": "Caillou"}},
        "version": 1,
        "units": "meters, 1.0 m = 150 pt at the default size",
        "coordinates": {
            "blender": "Z up, faces -Y, creature left = +X, bones use _L/_R",
            "gltf": "Y up, faces +Z",
            "origin": "on the ground between the feet",
            "positions": "bones and socket rest_position are Blender meters (Z up); *_gltf fields are glTF (Y up)",
            "total_height": round(S.TOTAL_HEIGHT, 4),
            "camera": "orthographic, looking toward the creature, pitched 6 deg down",
        },
        "fps": S.FPS,
        "clips": [
            {"name": c.name, "frames": c.N, "duration_s": c.N / S.FPS, "loop": c.loop, "priority": c.priority,
             "layers": c.layers.split(), "hold_last_frame": c.hold_last, "description": c.desc,
             "events": c.events, "caillou_only": bool(getattr(c, "own", False))}
            for c in clips
        ],
        "simulation_owned_bones": S.SIM_OWNED,
        "rigid": {
            "shell": "caillou_body is weighted to the cog alone: one rigid piece. Clips scale the cog only on hard "
                     "landings, within squash.limits; the runtime's squash layer must stay within them too.",
            "no_jelly_bones": ["crown", "belly_bar", "pillar_L", "pillar_R", "hole", "film_center", "cheek_L",
                               "cheek_R", "antenna_01..04", "antenna_loop", "ctrl_film"],
            "look": "no crown: the head is the whole stone, a look turns the cog (a few degrees) and the eyes",
        },
        "bones": [{"name": n, "parent": p, "head": h, "tail": t, "deform": d} for n, p, h, t, d in S.BONES],
        "sockets": [{"name": n, "parent_bone": b, "rest_position": p,
                     "rest_position_gltf": [p[0], p[2], -p[1]],
                     "contact_normal": nrm,
                     "contact_normal_gltf": [nrm[0], nrm[2], -nrm[1]] if nrm else None,
                     "orientation": ("glTF: socket +Y points along the contact normal (Blender +Z before the Y-up "
                                     "conversion)") if nrm else "aligned with the creature frame"}
                    for n, b, p, nrm in S.SOCKETS],
        "socket_roles": {
            "socket_grab": "picked up by the top of the shell (no hole)",
            "socket_cling_top": "the tallest crystal's point (the marble balances there); it hangs from the top "
                                "edge by its left mitten instead (hang_top_loop: the runtime hooks the mitten)",
            "socket_bubble": "over the crystals: where sparkles and the proud sparkle rise",
            "socket_cling_L": "its left flank against a wall", "socket_cling_R": "its right flank against a wall",
        },
        "footprint": S.FOOTPRINT,
        "palette": {
            "slots": list(S.VARIANT_SLOTS),
            "slot_roles": {
                "stone": "the shell's albedo and the eyelids (M_body)",
                "speckle": "the faint speckles (mask B)",
                "rim": "the agate band round the geode's cut (mask R)",
                "cavity": "the geode's bowl (mask A)",
                "crystal": "the crystals' body colour (M_crystal)",
                "crystal_glow": "the crystals' light (ctrl_fx.y), the bowl's inner light (ctrl_fx.z) and the "
                                "spill on the stone near the opening (COLOR_0.a of the shell)",
                "cheek": "the blush (mask G, ctrl_fx.x) and the tongue",
                "limbs": "the arms and legs (M_feet)",
                "iris": "both irises",
            },
            "default": S.DEFAULT_VARIANT,
            "variants": {vid: {"name": {"en": en, "fr": fr}, **dict(zip(S.VARIANT_SLOTS, cols))}
                         for vid, (en, fr, cols) in S.VARIANTS.items()},
            "fixed": S.FIXED_COLORS,
            "material_slots": {"M_body": "stone", "M_crystal": "crystal", "M_feet": "limbs", "M_eye_L": "iris",
                               "M_eye_R": "iris"},
        },
        "materials": S.MATERIALS,
        "material_roles": {
            "M_body": "the stone shell, opaque, faintly polished (a river pebble); masks and COLOR_0 say where the "
                      "speckles, the agate rim, the bowl and the cheeks are; the mouth decal on TEXCOORD_1",
            "M_crystal": "faceted crystals, flat shaded (each facet its own vertices), glassy, lit by ctrl_fx.y",
            "M_feet": "the arms and legs, a matte clay a shade darker than the stone",
            "M_eye_L": "a lens the shader draws the eye on, as the jelly's", "M_eye_R": "same",
        },
        "objects": S.OBJECTS,
        "ctrl": {
            "contract": "parameter = delta of the bone's glTF local translation from its bind translation, "
                        "in glTF parent axes (root's glTF frame equals the creature frame: +X creature left, "
                        "+Y up, +Z toward the viewer). Enum channels are keyed CONSTANT and rounded by the runtime. "
                        "ctrl_gaze, ctrl_lid_*, ctrl_mouth and ctrl_fx keep the jelly's names and meanings; "
                        "ctrl_fx.y lights the crystals where the jelly's lights its freckles; ctrl_geode is "
                        "Caillou's own; there is no ctrl_film.",
            "channels": S.CTRL_SEMANTICS,
            "enum_channels": sorted("%s.%s" % (b, "xyz"[c]) for b, c in S.ENUM_CHANNELS),
            "crystal_modes": S.CRYSTAL_MODES,
            "rest": "all deltas 0: gaze centred, lids open, mouth smile, no blush, crystals unlit and at rest",
        },
        "crystals": {
            "count": len(S.CRYSTALS),
            "ids": "COLOR_0.g of caillou_crystals = (i + 0.5) / count; the chase of ctrl_fx.y >= 1 runs over i",
            "list": [{"id": i, "bone": g[0], "base": [round(v, 4) for v in g[1]],
                      "axis": [round(v, 4) for v in g[2]], "radius": g[4], "length": g[5], "tip": g[6]}
                     for i, g in enumerate(S.CRYSTAL_GEOM)],
            "bones": S.CRYSTAL_BONES,
            "bristle": _bristle_table(S.BRISTLE),
            "fold": _bristle_table(S.FOLD),
            "bristle_note": "ctrl_geode.x = b: for b > 0 each crystal bone takes b times its bristle pose, for b < 0 "
                            "|b| times its fold pose (world-axis rotation about the bone head, then the stretch "
                            "along the bone, then the move along the cluster axis); the clips bake exactly this",
        },
        "masks": mask_layout,
    }
    meta.update(extra)
    with open(path, "w") as fh:
        json.dump(meta, fh, indent=1, sort_keys=False, ensure_ascii=False)
        fh.write("\n")
    return path
