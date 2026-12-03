"""Melow's GLB objects and melow.meta.json; the export itself is creature_export's."""

import json

import melow_spec as S
from creature_export import check_parameters, export_glb  # noqa: F401


def creature_objects(rig, parts, sockets):
    return [rig] + [parts[n] for n in S.OBJECTS] + list(sockets.values())


def _finger_poses():
    import melow_clips as CL
    return {k: {n: {"curl_deg": v[n][0], "spread_deg": v[n][1]} for n in S.FINGER_NAMES}
            for k, v in CL.FINGER_POSES.items()}


def write_meta(path, clips, mask_layout, extra):
    import melow_clips as CL
    meta = {
        "name": "melow",
        "kind": {"id": "melow", "name": {"en": "Melow", "fr": "Melow"},
                 "character": {"en": "Super chill", "fr": "Très cool"}},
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
             "events": c.events, "melow_only": bool(getattr(c, "own", False))}
            for c in clips
        ],
        "simulation_owned_bones": S.SIM_OWNED,
        "soft": {
            "body": "melow_body rides the cog (its lower half) and the crown (its upper half, over its middle at z "
                    "%.3f), blended from z 0.33 to 0.53: a lean or a tilt of the crown bends the one round melon; "
                    "the eyes, brows, glasses, stem and leaf ride the crown" % S.NECK[2],
            "squash": "clips squash and stretch the cog within squash.limits, the feet kept on the floor: rounder "
                      "and slower than the tiggy's",
            "look": "the crown is the upper half of the melon: the runtime's look turns it as the jelly's crown",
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
            "socket_grab": "picked up by its stem, just over the melon (stem_01)",
            "socket_cling_top": "the top of the stem's curl (stem_03): it hangs from the top edge by its stem, "
                                "hooked over it (hang_top_loop holds the curl up there); the runtime raises it "
                                "until this point is on the edge",
            "socket_bubble": "over the stem: where sparkles, z's and the proud sparkle rise",
            "socket_cling_L": "its left side against a wall", "socket_cling_R": "its right side against a wall",
            "socket_glasses": "the bridge of its sunglasses (the glasses bone): where a ting's star shines",
            "socket_leaf_tip": "the leaf's tip (leaf): where a hair flick's sparkle is",
        },
        "footprint": S.FOOTPRINT,
        "palette": {
            "slots": list(S.VARIANT_SLOTS),
            "slot_roles": {
                "rind": "the melon's rind, the base of M_body, and the eyelids",
                "stripe": "the stripes (mask R): a watermelon's dark bands, the others' faint sutures",
                "net": "the netting (mask B): a cantaloupe's net; the rind's colour where there is none",
                "cheek": "the blush (mask G, ctrl_fx.x) and the tongue",
                "limb": "the arms, hands, legs and feet (M_feet); the soles a lighter tone",
                "stem": "the stem (M_stem), the eyebrows (M_brow), the mouth's line (a darker tone)",
                "leaf": "the leaf (M_leaf); its veins a darker tone",
                "frame": "the sunglasses' frame (M_glasses_frame), glossy: a colour of its own per variant",
                "iris": "both irises (seen when the glasses are lowered)",
            },
            "app_slots": {
                "note": "the app's eight Palette slots on a melon (src/creature/palette.rs), and Variant::extra",
                "body": "rind", "freckle": "stripe", "lining": "net", "cheek": "cheek", "feet": "limb",
                "loop_": "stem", "iris_left": "iris", "iris_right": "iris", "extra": ["leaf", "frame"],
            },
            "default": S.DEFAULT_VARIANT,
            "variants": {vid: {"name": {"en": en, "fr": fr}, **dict(zip(S.VARIANT_SLOTS, cols))}
                         for vid, (en, fr, cols) in S.VARIANTS.items()},
            "fixed": S.FIXED_COLORS,
            "speckle_mix": S.SPECKLE_MIX,
            "material_slots": dict(S.MATERIAL_SLOTS, M_glasses_lens="fixed.lens", M_prop="fixed.juice"),
        },
        "materials": S.MATERIALS,
        "material_roles": {
            "M_body": "the melon: a smooth waxy rind (a soft broad highlight, a little sheen), the masks' stripes, "
                      "netting, speckles and blush, the face kept smooth (COLOR_0.a), the mouth decal on TEXCOORD_1",
            "M_feet": "the arms, hands, legs and feet: a soft matte vine green (palette slot limb), the mask atlas "
                      "(TEXCOORD_0) for the soles",
            "M_eye_L": "a lens the shader draws the eye on, as the jelly's; behind the sunglasses, seen when they are "
                       "lowered (and through them as ctrl_glasses.y)",
            "M_eye_R": "same",
            "M_brow": "the eyebrows: two little matte bars over the frame (palette slot stem)",
            "M_stem": "the curly stem: matte, a little fibrous (palette slot stem)",
            "M_leaf": "the leaf: thin, both faces, a little waxy; the veins from the mask atlas (R)",
            "M_glasses_frame": "the frame: glossy plastic (palette slot frame), a crisp highlight along the brow bar",
            "M_glasses_lens": "the lenses: mirror shades with a retro sunset in them, over a horizon a little "
                              "under their middle the sky from gold through fixed.lens_sky, coral and pink up into "
                              "the deep glass (fixed.lens), under it the sea with ripples of the sun; two crisp bars "
                              "of light across each upper corner; ctrl_glasses.x brightens it (>= 1 a sweep across "
                              "both lenses along TEXCOORD_1.x), ctrl_glasses.y lets the eyes show through; drawn "
                              "after the eyes, never seen through when y is 0",
            "M_prop": "the juice box (sip_juice): fixed.juice carton, fixed.juice_label band (COLOR_0.b), "
                      "fixed.straw straw (COLOR_0.g), matte",
        },
        "objects": S.OBJECTS,
        "ctrl": {
            "contract": "parameter = delta of the bone's glTF local translation from its bind translation, "
                        "in glTF parent axes (root's glTF frame equals the creature frame: +X creature left, "
                        "+Y up, +Z toward the viewer). Enum channels are keyed CONSTANT and rounded by the runtime. "
                        "ctrl_gaze, ctrl_lid_*, ctrl_mouth and ctrl_fx keep the jelly's names and meanings (the "
                        "eyes behind the glasses); ctrl_fx.y is the rind's sheen where the jelly lights its "
                        "freckles; ctrl_glasses is Melow's own; there is no ctrl_film. The glasses, brows, stem and "
                        "leaf are real bones the clips key (the glasses slide down and up, come off in a hand).",
            "channels": S.CTRL_SEMANTICS,
            "enum_channels": sorted("%s.%s" % (b, "xyz"[c]) for b, c in S.ENUM_CHANNELS),
            "rest": "all deltas 0: gaze centred, lids open, its small smile, no blush, no sheen, the lenses dark",
        },
        "glasses": {
            "bone": "glasses",
            "pivot": list(S.GLASSES_PIVOT),
            "lowered": {"rot_deg_world_x": S.GLASSES_DOWN_DEG, "slide_centre": list(S.GLASSES_SLIDE),
                        "forward_m": round(CL.GLASSES_FWD, 4), "down_m": round(-CL.glasses_drop(), 4),
                        "ease": "k = 1 - (1 - down)^1.6 for down in 0..1 (half way is 0.67 of the turn)",
                        "note": "glasses(down) turns the glasses k x rot about world X round slide_centre (a "
                                "point inside the melon, so the frame follows the face down), slides them k x down_m "
                                "straight down (a small turn and a slide: the wrapped frame stays a rigid piece, "
                                "never tipping into a V) and k x forward_m toward the viewer, keyed on the glasses bone as that turn about its "
                                "head and a loc: lowered all the way (1) the brow bar crosses the middle of the "
                                "eyes, the eyes look over it; half way the tops of the eyes show"},
            "in_hand": "clips that take them off key the glasses bone frame by frame to follow a hand",
            "lens_uv0": "0..1 over each lens: u toward screen right, v up (the sunset's horizon, the bars of light)",
            "lens_uv1": "(x, z - %.3f) meters across both lenses at rest: a sweep of light runs along x" % S.GL_Z,
        },
        "brows": {"bones": ["brow_L", "brow_R"], "raise_m": CL.BROW_UP,
                  "note": "keyed by the clips: up (along the face) and a tilt about world Y (+ the inner end up, "
                          "worried; - down, cool or cross); they sit over the frame, so Melow stays expressive "
                          "with its glasses on"},
        "fingers": {"bones": S.FINGER_BONES, "poses": _finger_poses(),
                    "note": "each finger curls about its hand's thumb axis into the palm and spreads about the back "
                            "of the hand (the thumb across the palm); the clips key named poses: finger guns "
                            "(gun), a shaka, a snap (snap_ready then snap), a point, a fist, open"},
        "stem": {"bones": S.STEM_BONES, "leaf": "leaf", "rest_points": [list(p) for p in S.STEM_PTS],
                 "secondary": {"note": "the clips bake the stem's and the leaf's follow-through (each stem bone "
                                       "lags the one before, a spring of about 3.4 Hz, damping 0.30; the leaf "
                                       "flops after, 2.7 Hz, 0.28); a runtime sway over them should match",
                               "freq_hz": 3.4, "damping": 0.30, "leaf_freq_hz": 2.7, "leaf_damping": 0.28}},
        "masks": mask_layout,
    }
    meta.update(extra)
    with open(path, "w") as fh:
        json.dump(meta, fh, indent=1, sort_keys=False, ensure_ascii=False)
        fh.write("\n")
    return path
