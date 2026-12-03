"""Build the jelly end to end, headless.

blender -b --factory-startup -P tools/blender/build_jelly.py -- --out assets/creatures/jelly [--previews [DIR]]

Steps: geometry, masks, rig, weights, clips, GLB export (creature and props), meta.json,
optional previews, validation. Any failed check exits with code 1.
"""

import argparse
import json
import os
import random
import sys
import tempfile
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)

import bpy  # noqa: E402
import numpy as np  # noqa: E402


def parse_args():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    ap = argparse.ArgumentParser(prog="build_jelly")
    ap.add_argument("--out", default="assets/creatures/jelly")
    ap.add_argument("--previews", nargs="?", const="", default=None,
                    help="render previews; optional directory (default <out>/previews; '.' also means default)")
    ap.add_argument("--all-clip-strips", action="store_true", help="also render P2 clip strips")
    ap.add_argument("--anim", action="store_true", help="also render PNG sequences (and MP4s with ffmpeg)")
    ap.add_argument("--clips", default="",
                    help="previews of these clips only (comma separated): their strips and, with --anim, sequences")
    return ap.parse_args(argv)


def log(msg):
    print("[jelly] " + msg, flush=True)


def setup_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.unit_settings.system = "METRIC"
    sc.unit_settings.scale_length = 1.0
    sc.render.fps = 30
    sc.render.fps_base = 1.0
    sc.frame_start = 0
    return sc


class Build:
    pass


def build(out):
    """Geometry, masks, rig, clips, exports and meta. Returns a Build with the scene handles."""
    random.seed(7)
    np.random.seed(7)
    sc = setup_scene()

    import creature_anim as AN
    import jelly_clips as CL
    import jelly_export as EX
    import jelly_geo as G
    import jelly_masks as MK
    import jelly_preview as PV
    import jelly_props as PR
    import jelly_rig as RG
    import jelly_spec as S
    import jelly_validate as VA

    out = os.path.abspath(out)
    os.makedirs(out, exist_ok=True)
    EX.check_parameters()

    col, parts = G.build_all()
    log("geometry: " + ", ".join("%s %d v" % (k, len(v.data.vertices)) for k, v in parts.items()))
    vc_stats = MK.build_vertex_colors(parts)
    mask_img = MK.paint_masks()
    MK.save_mask_image(mask_img, os.path.join(out, "jelly_masks.png"))
    log("masks: COLOR_0 and jelly_masks.png (%dx%d)" % (MK.MASK_W, MK.MASK_H))

    rig = RG.build_armature(col)
    sockets = RG.build_sockets(col, rig)
    weight_report = RG.skin(parts, rig)
    log("rig: %d bones, %d sockets, weights ok" % (len(rig.data.bones), len(sockets)))

    info = AN.RigInfo(rig)
    clips = CL.build_all()
    clip_data = {}
    for c in clips:
        act, data = AN.write_action(bpy, rig, c, info)
        clip_data[c.name] = data
    log("clips: %d actions" % len(clips))
    sc.frame_set(0)

    glb = os.path.join(out, "jelly.glb")
    EX.export_glb(glb, EX.creature_objects(rig, parts, sockets), active=rig)
    names = {a.get("name") for a in VA.GLB(glb).json.get("animations", [])}
    if not set(CL.CLIP_NAMES) <= names:
        # docs/creature.md: fall back to NLA tracks if ACTIONS mode misses clips
        log("ACTIONS export missed %s, retrying with NLA_TRACKS" % sorted(set(CL.CLIP_NAMES) - names))
        EX.export_glb(glb, EX.creature_objects(rig, parts, sockets), active=rig,
                      export_animation_mode="NLA_TRACKS")
    log("export: %s (%.1f KB)" % (glb, os.path.getsize(glb) / 1024.0))

    props, foam = PR.build_all(sc)
    for key, objs in props.items():
        EX.export_glb(os.path.join(out, key + ".glb"), objs, active=objs[0],
                      export_skins=False, export_animations=False)
        for ob in objs:
            ob.hide_render = True
            ob.hide_set(True)
    log("props: " + ", ".join(props))

    extra = {
        "files": {"glb": "jelly.glb", "masks": "jelly_masks.png", "meta": "jelly.meta.json"},
        "walk": {"clip": "walk_waddle", "stride_m": 0.10, "steps_per_loop": 2, "speed_m_s": 0.25,
                 "note": "the runtime adds the yaw into travel (<= 25 deg); the clip only waddles +-3 deg"},
        "squash": {"limits": [0.72, 1.35], "hole_counter_fraction": CL.HOLE_COUNTER,
                   "eye_counter_fraction": CL.EYE_COUNTER},
        "foam_pile": {"count": len(foam), "bubbles": [[round(v, 4) for v in b] for b in foam]},
        "eye_units": "lens half-width, UV 0..1 -> -1..1",
        "face": {
            "eye_lens": {"width": S.EYE_W, "height": S.EYE_H, "centers": [[S.EYE_X, S.EYE_Z], [-S.EYE_X, S.EYE_Z]],
                         "protrude": S.EYE_PROTRUDE},
            "eye_shading": PV.EYE_UNITS,
            "mouth": {"center_z": S.MOUTH_Z, "width": S.MOUTH_W, "socket": "socket_mouth",
                      "texcoord_1_origin": [0.0, S.MOUTH_Z]},
            "mouth_curve": PV.MOUTH_CURVE,
            "freckles": {"ring_radius": S.FRECKLE_RING, "jitter": S.FRECKLE_JITTER, "count": S.FRECKLE_COUNT},
        },
        "build": {"blender": bpy.app.version_string, "vertex_color_stats": vc_stats},
    }
    EX.write_meta(os.path.join(out, "jelly.meta.json"), clips, MK.MASK_LAYOUT, extra)

    b = Build()
    b.out, b.glb, b.parts, b.rig, b.sockets, b.clips, b.clip_data = out, glb, parts, rig, sockets, clips, clip_data
    b.weight_report = weight_report
    b.stage = PV.Stage(parts, rig, sockets, clips, clip_data)
    return b


def main():
    args = parse_args()
    t0 = time.time()
    b = build(args.out)
    import jelly_preview as PV
    out, glb, clips, stage, weight_report = b.out, b.glb, b.clips, b.stage, b.weight_report
    work = tempfile.mkdtemp(prefix="jelly_validate_")
    if args.previews is not None:
        pdir = args.previews if args.previews not in ("", ".") else os.path.join(out, "previews")
        only = [n.strip() for n in args.clips.split(",") if n.strip()] or None
        PV.render_previews(stage, os.path.abspath(pdir), all_clips=args.all_clip_strips, anim=args.anim, only=only)
        log("previews: " + os.path.abspath(pdir))

    report = PV.run_validation(stage, glb, {c.name: c.N for c in clips}, work)
    report["weights"] = weight_report
    with open(os.path.join(out, "jelly.validation.json"), "w") as fh:
        json.dump(report, fh, indent=1, default=str)
        fh.write("\n")
    print(json.dumps(report, indent=1, default=str))
    log("validation passed in %.1f s total" % (time.time() - t0))


if __name__ == "__main__":
    try:
        main()
    except Exception:
        traceback.print_exc()
        sys.stdout.flush()
        sys.stderr.flush()
        os._exit(1)
    sys.stdout.flush()
    os._exit(0)
