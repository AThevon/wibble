"""Sprig's GLB objects and sprig.meta.json; the export itself is creature_export's."""

import json
import math

import sprig_spec as S
from creature_export import check_parameters, export_glb  # noqa: F401


def creature_objects(rig, parts, sockets):
    return [rig] + [parts[n] for n in S.OBJECTS] + list(sockets.values())


def _gltf(v):
    return [round(v[0], 4), round(v[2], 4), round(-v[1], 4)]


def _finger_poses():
    import sprig_clips as CL
    return {k: {n: {"curl_deg": v[n][0], "spread_deg": v[n][1]} for n in S.FINGER_NAMES}
            for k, v in CL.FINGER_POSES.items()}


def _leaves():
    import sprig_clips as CL
    out = {}
    for nm in S.LEAF_NAMES:
        d, lift, swing, roll = CL.LEAF_AXES[nm]
        out[nm] = {"bones": ["leaf_%s_01" % nm, "leaf_%s_02" % nm],
                   "lift_axis_gltf": _gltf(lift), "swing_axis_gltf": _gltf(swing), "roll_axis_gltf": _gltf(roll),
                   "tip_rest_gltf": _gltf(S.leaf_tip(nm))}
    return out


def write_meta(path, clips, mask_layout, extra):
    import sprig_clips as CL
    meta = {
        "name": "sprig",
        "kind": {"id": "sprig", "name": {"en": "Sprig", "fr": "Sprig"},
                 "character": {"en": "Curious and sunny", "fr": "Curieux et solaire"}},
        "version": 1,
        "units": "meters, 1.0 m = 150 pt at the default size",
        "coordinates": {
            "blender": "Z up, faces -Y, creature left = +X, bones use _L/_R",
            "gltf": "Y up, faces +Z",
            "origin": "on the ground between the feet",
            "positions": "bones and socket rest_position are Blender meters (Z up); *_gltf fields are glTF (Y up)",
            "total_height": round(S.TOTAL_HEIGHT, 4),
            "head_top": round(S.HEAD_TOP, 4),
            "camera": "orthographic, looking toward the creature, pitched 6 deg down",
        },
        "fps": S.FPS,
        "clips": [
            {"name": c.name, "frames": c.N, "duration_s": c.N / S.FPS, "loop": c.loop, "priority": c.priority,
             "layers": c.layers.split(), "hold_last_frame": c.hold_last, "description": c.desc,
             "events": c.events, "sprig_only": bool(getattr(c, "own", False))}
            for c in clips
        ],
        "simulation_owned_bones": S.SIM_OWNED,
        "soft": {
            "body": "sprig_body (the pot) rides the cog (its lower half) and the crown (its upper half, over its "
                    "middle at z %.3f), blended from z 0.215 to 0.395: a lean or a tilt of the crown bends the clay "
                    "pot a little; the rim, the soil, the eyes, the stem and the leaves ride the crown" % S.NECK[2],
            "squash": "clay: clips squash and stretch the cog within squash.limits only, the feet kept on the floor",
            "look": "the crown is the pot's upper half with the face: the runtime's look turns it as the jelly's",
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
            "socket_grab": "picked up by the top of its pot, the rim's middle (crown): it hugs its rim when held",
            "socket_cling_top": "on stem_03 under the bud: it hangs from the top edge by its stem hooked over it "
                                "(hang_top_loop bends the stem there); the runtime raises it until this point is on "
                                "the edge",
            "socket_bubble": "over its bud: where sparkles, z's and the proud sparkle rise",
            "socket_cling_L": "its left side against a wall", "socket_cling_R": "its right side against a wall",
            "socket_bud": "the flower's heart (bud): where a bloom's pop of petals and pollen bursts, a sneeze's pollen",
            "socket_soil": "the soil's middle, toward its front (crown): where crumbs fly from on a hard fall and a "
                           "watering's drops land",
            "socket_leaf_L": "the left leaf's blade (leaf_L_02): droplets shaken off, a puff resting",
            "socket_leaf_R": "the right leaf's blade (leaf_R_02)",
            "socket_toy": "on the toy bone: where its own play has its toy (the watering can's centre, the puff's), "
                          "keyed frame by frame in its play's clips (its rotation is the can's tip), at the origin "
                          "in every other",
        },
        "footprint": S.FOOTPRINT,
        "palette": {
            "slots": list(S.VARIANT_SLOTS),
            "slot_roles": {
                "pot": "the pot's clay, the base of M_body (the raw foot a touch deeper), and the eyelids",
                "band": "the painted band under the rim (mask B)",
                "cheek": "the blush (mask G, ctrl_fx.x) and the tongue",
                "limb": "the arms, mittens, legs and feet (M_feet): the pot's clay a deeper tone; the soles lighter",
                "soil": "the soil (M_soil); its crumbs lighter, its damp patches darker (ctrl_fx.z deepens them)",
                "stem": "the stem and the petioles (M_stem), the sepals (M_bud, COLOR_0.b 0), the mouth's line on a "
                        "dark pot",
                "leaf": "the leaves (M_leaf): the top face this colour, the underside paler and greyer (COLOR_0.g), "
                        "the veins a darker tone (mask R), lit through warmer",
                "petal": "the petals (M_petal): their base deeper (mask G), fine streaks (mask R)",
                "heart": "the flower's heart (M_bud, COLOR_0.b 1), dusted with fixed.pollen as ctrl_bloom.y",
                "iris": "both irises",
            },
            "app_slots": {
                "note": "the app's eight Palette slots on a potted plant (src/creature/palette.rs), and Variant::extra",
                "body": "pot", "freckle": "band", "lining": "soil", "cheek": "cheek", "feet": "limb",
                "loop_": "stem", "iris_left": "iris", "iris_right": "iris", "extra": ["leaf", "petal"],
            },
            "default": S.DEFAULT_VARIANT,
            "variants": {vid: {"name": {"en": en, "fr": fr}, **dict(zip(S.VARIANT_SLOTS, cols)), "glaze": glaze}
                         for vid, (en, fr, cols, glaze) in S.VARIANTS.items()},
            "glaze_note": "variants.glaze 0..1: how glossy the glazed part of the pot is (mask R): a terracotta's "
                          "is a soft sealed sheen, a glazed pot's a glassy coat with crisp highlights",
            "fixed": S.FIXED_COLORS,
            "material_slots": dict(S.MATERIAL_SLOTS, M_bud="stem (COLOR_0.b 0) and heart (COLOR_0.b 1)"),
        },
        "materials": S.MATERIALS,
        "material_roles": {
            "M_body": "the pot: clay, matte where raw (its foot under the glaze line), glazed above it (mask R, the "
                      "variant's glaze), the painted band (mask B), hairline cracks (mask A), the blush (mask G), the "
                      "rim (COLOR_0.b) a touch lighter on its rolled edge and darker inside; the face kept clean "
                      "(COLOR_0.a); the mouth decal on TEXCOORD_1",
            "M_soil": "the soil: matte, crumbly (mask R crumbs, G damp patches, B grits), darker and glossy as "
                      "ctrl_fx.z (watered)",
            "M_feet": "the arms, mittens, legs and feet: the pot's clay a deeper tone (palette slot limb), matte; the "
                      "soles (mask B in the feet's tile) lighter",
            "M_eye_L": "a lens the shader draws the eye on, as the jelly's",
            "M_eye_R": "same",
            "M_stem": "the stem and the leaves' petioles: a fresh green, satin, a little fibrous along it",
            "M_leaf": "the three leaves, both faces: waxy on top, paler and matte under (COLOR_0.g 1 top, 0 under), "
                      "the veins (mask R) and a pale margin (mask G); lit through toward the light behind; brighter "
                      "and warmer as ctrl_fx.y (basking)",
            "M_bud": "the calyx and sepals (COLOR_0.b 0, the stem colour) and the flower's heart (COLOR_0.b 1, "
                     "palette heart, pollen dusted over it as ctrl_bloom.y)",
            "M_petal": "the five petals, both faces: soft satin, their base deeper (mask G), fine streaks (mask R); "
                       "the outer face (COLOR_0.g 1) a touch greener near its base, so the closed bud reads as a bud",
        },
        "objects": S.OBJECTS,
        "ctrl": {
            "contract": "parameter = delta of the bone's glTF local translation from its bind translation, "
                        "in glTF parent axes (root's glTF frame equals the creature frame: +X creature left, "
                        "+Y up, +Z toward the viewer). Enum channels are keyed CONSTANT and rounded by the runtime. "
                        "ctrl_gaze, ctrl_lid_*, ctrl_mouth and ctrl_fx keep the jelly's names and meanings; ctrl_fx.y "
                        "is the sunlit glow where the jelly lights its freckles, ctrl_fx.z the wet of a watering; "
                        "ctrl_bloom and ctrl_light are Sprig's own; there is no ctrl_film. The stem, the bud, the "
                        "leaves and the petals are real bones the clips key.",
            "channels": S.CTRL_SEMANTICS,
            "enum_channels": sorted("%s.%s" % (b, "xyz"[c]) for b, c in S.ENUM_CHANNELS),
            "rest": "all deltas 0: gaze centred, lids open, its small smile, no blush, the bud closed, no lean",
        },
        "bloom": {
            "bones": S.PETAL_BONES, "bud": "bud",
            "petals": [{"bone": "petal_%d" % (k + 1), "hinge_rest": list(S._r(S.petal_hinge(k))),
                        "hinge_axis_gltf": _gltf(S.petal_axis(k))} for k in range(S.PETALS)],
            "open": {"rot_local_x_deg": S.PETAL_OPEN_DEG, "scale_local": list(CL.PETAL_SCALE),
                     "bud_face_deg": CL.BLOOM_FACE, "bud_grow": CL.BLOOM_GROW},
            "note": "each petal bone's local X is its hinge (its roll set so): open by a (0 the bud, 1 open) is a turn "
                    "of a x rot_local_x_deg about its local X and a local scale lerped from 1 to scale_local by a "
                    "(wider, flattened out of its curl into a broad round petal); the bud bone tips toward the "
                    "viewer by a x bud_face_deg (world X) so the flower shows its heart. The clips key it so "
                    "(bloom, proud_bubble, can_done, pollen_sneeze) and key ctrl_bloom.x = a with it; an engine "
                    "that holds the flower open over other clips (a task done, held proudly for a while) applies the "
                    "same on its own layer, then closes it",
        },
        "light_lean": {
            "across_deg": CL.LIGHT_ACROSS,
            "up_deg": CL.LIGHT_UP,
            "note": "how it turns toward the light (the pointer as its sun): for a light at (dx across, -1..1, + "
                    "toward screen right with the creature facing right; dy up, -1..1), each bone in across_deg turns "
                    "its top toward the light by deg x dx about the view axis (Blender world Y, glTF -Z, in the "
                    "bone's rest-aligned axes), and each leaf petiole in up_deg lifts by deg x dy about its leaf's "
                    "lift axis (leaves.<L|R|B>.lift_axis_gltf). The clips that lean (lean_to_light, bask_loop) use "
                    "exactly this and key ctrl_light (dx, dy, held); the engine adds its own lean scaled by (1 - "
                    "ctrl_light.z), eased over about 0.4 s, so a held clip (folded, hugging its rim, asleep) is "
                    "left alone",
        },
        "leaves": {
            "bones": S.LEAF_BONES,
            "each": _leaves(),
            "poses": {k: {nm: {"lift": v[0], "swing": v[1], "roll": v[2]} for nm, v in p.items()}
                      for k, p in CL.LEAF_POSES.items()},
            "share": {"petiole": list(CL.LEAF_SHARE[0]), "blade": list(CL.LEAF_SHARE[1])},
            "secondary": {"note": "the clips bake each leaf's follow-through (a spring of about 2.6 Hz, damping "
                                  "0.26, for the petiole's lift after the pot rises or lands; 2.4 Hz, 0.28 side to "
                                  "side; the blade after its petiole, 3.2 Hz, 0.30); a runtime sway over them (as a "
                                  "stem's) should match",
                          "freq_hz": 2.6, "damping": 0.26, "blade_freq_hz": 3.2, "blade_damping": 0.30},
            "note": "lift + raises a leaf's tip, swing + turns it toward the viewer (the back leaf: toward screen "
                    "right), roll + turns its face toward the viewer (the back leaf: toward screen right), degrees, "
                    "shared between its petiole's bone and its blade's (share); poses are the clips' named ones",
        },
        "fingers": {"bones": S.FINGER_BONES, "poses": _finger_poses(),
                    "note": "stubby mittens: a thumb and three nubs, each curling into the palm about the hand's thumb "
                            "axis and spreading about its back; the clips key named poses (relaxed, open, spread, "
                            "fist, point, hold, grip, cup)"},
        "stem": {"bones": S.STEM_BONES, "leaf": "bud", "rest_points": [list(p) for p in S.STEM_PTS],
                 "secondary": {"note": "the clips bake the stem's and the bud's follow-through (each stem bone lags "
                                       "the one before, a spring of about 3 Hz, damping 0.30; the bud bobs after, "
                                       "3 Hz, 0.24); a runtime sway over them should match (the engine's stem sway "
                                       "reads this: the bud is its last bone)",
                               "freq_hz": 3.0, "damping": 0.30}},
        "masks": mask_layout,
    }
    meta.update(extra)
    with open(path, "w") as fh:
        json.dump(meta, fh, indent=1, sort_keys=False, ensure_ascii=False)
        fh.write("\n")
    return path


_ = math
