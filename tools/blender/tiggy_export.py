"""Tiggy's GLB objects and tiggy.meta.json; the export itself is creature_export's."""

import json

import tiggy_spec as S
from creature_export import check_parameters, export_glb  # noqa: F401


def creature_objects(rig, parts, sockets):
    return [rig] + [parts[n] for n in S.OBJECTS] + list(sockets.values())


def _ear_poses():
    import tiggy_clips as CL
    return {k: {"back_deg": v[0], "out_deg": v[1], "twist_deg": v[2]} for k, v in CL.EAR_POSES.items()}


def _tail_poses():
    """Each mood's shape as the five tail bones' rotations (world axes at rest, degrees, XYZ: the clips' own)."""
    import tiggy_clips as CL

    class _Rec:
        name = "meta"

        def __init__(self):
            self.rot = {}

        def k(self, bone, f, rot=None, **kw):
            self.rot[bone] = [round(v, 3) for v in rot]

    out = {}
    for mood, pts in CL.TAIL.items():
        rec = _Rec()
        CL.tail_to(rec, 0, pts)
        out[mood] = {"points": [list(p) for p in pts], "rot_deg_world_xyz": rec.rot}
    return out


def write_meta(path, clips, mask_layout, extra):
    meta = {
        "name": "tiggy",
        "kind": {"id": "tiggy", "name": {"en": "Tiggy", "fr": "Tiggy"},
                 "character": {"en": "Cocky and mischievous", "fr": "Fier et espiègle"}},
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
             "events": c.events, "tiggy_only": bool(getattr(c, "own", False))}
            for c in clips
        ],
        "simulation_owned_bones": S.SIM_OWNED,
        "soft": {
            "body": "tiggy_body rides the cog (its lower half) and the crown (its head, over the neck at z %.2f), "
                    "blended through the neck: a head turn or tilt bends the one rounded mass; the cheek ruffs "
                    "ride cheek_L and cheek_R a little (the runtime's cheek springs jiggle them as the jelly's)"
                    % S.NECK[2],
            "squash": "clips squash and stretch the cog within squash.limits, the feet kept on the floor",
            "look": "the crown is the head: the runtime's look turns it as the jelly's crown",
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
            "socket_grab": "picked up by the scruff, the top and back of its head (a cat carried as its mother "
                           "would)",
            "socket_cling_top": "over its head, where its raised paws grip the top edge (hang_top_loop holds them "
                                "there): the runtime raises it until this point is on the edge",
            "socket_bubble": "over its head between the ears: where sparkles, z's and the proud sparkle rise",
            "socket_cling_L": "its left flank against a wall", "socket_cling_R": "its right flank against a wall",
            "socket_tail_tip": "the tail's tip (tail_05): where a tail swish's sparkle or the chase's catch is",
        },
        "footprint": S.FOOTPRINT,
        "palette": {
            "slots": list(S.VARIANT_SLOTS),
            "slot_roles": {
                "fur": "the fur's base colour, on M_body and M_feet, and the eyelids",
                "stripe": "the stripes (mask R), the backs of the ears, the tail's tip, the mouth's line",
                "cream": "the muzzle, chin, bib and belly, cheek ruffs, brow spots, paw undersides, ear spots "
                         "(mask B)",
                "skin": "the inner ears and the paw and foot pads (mask A)",
                "nose": "the nose (M_nose)",
                "cheek": "the blush (mask G, ctrl_fx.x) and the tongue",
                "whisker": "the whiskers (M_whisker)",
                "iris": "both irises, and the eye shine (ctrl_fx.z)",
            },
            "app_slots": {
                "note": "the app's eight Palette slots on a tiger (src/creature/palette.rs), and Variant::extra",
                "body": "fur", "freckle": "stripe", "lining": "cream", "cheek": "cheek", "feet": "skin",
                "loop_": "nose", "iris_left": "iris", "iris_right": "iris", "extra": ["whisker", "cream"],
            },
            "default": S.DEFAULT_VARIANT,
            "variants": {vid: {"name": {"en": en, "fr": fr}, **dict(zip(S.VARIANT_SLOTS, cols))}
                         for vid, (en, fr, cols) in S.VARIANTS.items()},
            "fixed": S.FIXED_COLORS,
            "material_slots": dict(S.MATERIAL_SLOTS, M_prop="fixed.pebble"),
        },
        "materials": S.MATERIALS,
        "material_roles": {
            "M_body": "the head-body mass: short soft fur (a broad sheen, no coat), the masks' stripes, cream and "
                      "blush, the face plate kept smooth (COLOR_0.a), the mouth decal on TEXCOORD_1",
            "M_feet": "the ears, arms, legs and tail: the same fur and the same mask atlas (TEXCOORD_0), the skin "
                      "of the inner ears and pads; the ears let a little warm light through toward their tips "
                      "(COLOR_0.a), the tail swells with ctrl_tail.y toward its tip",
            "M_eye_L": "a lens the shader draws the eye on, as the jelly's", "M_eye_R": "same",
            "M_nose": "the nose: a soft rounded triangle, a little glossy (palette slot nose)",
            "M_whisker": "the whiskers: thin ribbons both sides, matte (palette slot whisker); at 1x they are a "
                         "hairline, let them fade rather than shimmer",
            "M_prop": "the pebble it knocks off the edge (fixed.pebble), a matte stone",
        },
        "objects": S.OBJECTS,
        "ctrl": {
            "contract": "parameter = delta of the bone's glTF local translation from its bind translation, "
                        "in glTF parent axes (root's glTF frame equals the creature frame: +X creature left, "
                        "+Y up, +Z toward the viewer). Enum channels are keyed CONSTANT and rounded by the runtime. "
                        "ctrl_gaze, ctrl_lid_*, ctrl_mouth and ctrl_fx keep the jelly's names and meanings; "
                        "ctrl_mouth gains a shape (8, the roar); ctrl_fx.y is the fur's glint where the jelly's "
                        "lights its freckles; ctrl_tail is Tiggy's own; there is no ctrl_film.",
            "channels": S.CTRL_SEMANTICS,
            "enum_channels": sorted("%s.%s" % (b, "xyz"[c]) for b, c in S.ENUM_CHANNELS),
            "tail_moods": S.TAIL_MOODS,
            "rest": "all deltas 0: gaze centred, lids open, its cat smile, no blush, no glint, the tail relaxed",
        },
        "ears": {
            "bones": ["ear_L", "ear_R"],
            "poses": _ear_poses(),
            "note": "rotations of the ear bones about their heads in world axes at rest, mirrored for ear_R: back + "
                    "tips the ear back, out + rolls it out to its side, twist + turns its opening out; the clips "
                    "bake the same; a runtime twitch is EAR_POSES' flick: 2 frames out, a rebound, settled by 9",
        },
        "tail": {
            "bones": S.TAIL_BONES,
            "rest_points": [list(p) for p in S.TAIL_PTS],
            "radius": list(S.TAIL_R),
            "moods": _tail_poses(),
            "secondary": {"note": "the clips bake the tail's follow-through (each bone lags the one before, "
                                  "a spring of about 2.6 Hz, damping 0.32); a runtime swish over it should be "
                                  "a wave down the chain, each bone a quarter cycle later and a fifth wider, "
                                  "scaled by ctrl_tail.x",
                          "freq_hz": 2.6, "damping": 0.32, "phase_step_rad": 0.9},
        },
        "masks": mask_layout,
    }
    meta.update(extra)
    with open(path, "w") as fh:
        json.dump(meta, fh, indent=1, sort_keys=False, ensure_ascii=False)
        fh.write("\n")
    return path

