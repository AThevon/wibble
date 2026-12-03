"""Build Caillou end to end, headless.

blender -b --factory-startup -P tools/blender/build_caillou.py -- --out assets/creatures/caillou [--previews [DIR]]

Steps: geometry, masks, rig, weights, clips, GLB export, meta.json, its play (caillou.play.json), optional previews,
validation.
Any failed check exits with code 1.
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
    ap = argparse.ArgumentParser(prog="build_caillou")
    ap.add_argument("--out", default="assets/creatures/caillou")
    ap.add_argument("--previews", nargs="?", const="", default=None,
                    help="render previews; optional directory (default <out>/previews; '.' also means default)")
    ap.add_argument("--anim", action="store_true", help="also render PNG sequences, contact sheets and MP4s")
    ap.add_argument("--clips", default="",
                    help="previews of these clips only (comma separated): their strips and, with --anim, sequences")
    ap.add_argument("--no-validate", action="store_true", help="skip the render-based checks (quick looks)")
    ap.add_argument("--check-clips", default="", help="run the per-frame motion check on these clips only (iteration)")
    ap.add_argument("--props-only", action="store_true", help="build only its toys' props (quick, the asset untouched)")
    return ap.parse_args(argv)


def log(msg):
    print("[caillou] " + msg, flush=True)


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


def build_props(out, sc=None):
    """Its toys' props (caillou_props.py), each its own GLB in `out`."""
    import creature_props as PP
    import caillou_props as PR
    sc = sc or setup_scene()
    out = os.path.abspath(out)
    os.makedirs(out, exist_ok=True)
    props = PR.build_all(sc)
    PP.export(out, props)
    log("props: " + ", ".join(sorted(props)))


def build(out):
    random.seed(7)
    np.random.seed(7)
    sc = setup_scene()

    import caillou_clips as CL
    import caillou_export as EX
    import caillou_geo as G
    import caillou_masks as MK
    import caillou_preview as PV
    import caillou_rig as RG
    import caillou_spec as S
    import caillou_validate as VA
    import creature_anim as AN

    out = os.path.abspath(out)
    os.makedirs(out, exist_ok=True)
    EX.check_parameters()

    col, parts = G.build_all()
    log("geometry: " + ", ".join("%s %d v" % (k, len(v.data.vertices)) for k, v in parts.items()))
    vc_stats = MK.build_vertex_colors(parts)
    mask_img = MK.paint_masks()
    MK.save_mask_image(mask_img, os.path.join(out, "caillou_masks.png"))
    log("masks: COLOR_0 and caillou_masks.png (%dx%d)" % (MK.MASK_W, MK.MASK_H))

    rig = RG.build_armature(col)
    sockets = RG.build_sockets(col, rig)
    weight_report = RG.skin(parts, rig)
    log("rig: %d bones, %d sockets, weights ok" % (len(rig.data.bones), len(sockets)))

    info = AN.RigInfo(rig)
    clips = CL.build_all()
    clip_data = {}
    for c in clips:
        _, data = AN.write_action(bpy, rig, c, info)
        clip_data[c.name] = data
    log("clips: %d actions (%d Caillou's own)" % (len(clips), sum(1 for c in clips if c.own)))
    sc.frame_set(0)

    glb = os.path.join(out, "caillou.glb")
    EX.export_glb(glb, EX.creature_objects(rig, parts, sockets), active=rig)
    names = {a.get("name") for a in VA.GLB(glb).json.get("animations", [])}
    if not {c.name for c in clips} <= names:
        log("ACTIONS export missed %s, retrying with NLA_TRACKS" % sorted({c.name for c in clips} - names))
        EX.export_glb(glb, EX.creature_objects(rig, parts, sockets), active=rig,
                      export_animation_mode="NLA_TRACKS")
    log("export: %s (%.1f KB)" % (glb, os.path.getsize(glb) / 1024.0))
    build_props(out, sc)

    extra = {
        "files": {"glb": "caillou.glb", "masks": "caillou_masks.png", "meta": "caillou.meta.json"},
        "walk": {"clip": "walk_waddle", "stride_m": 0.10, "steps_per_loop": 2, "speed_m_s": 0.25,
                 "note": "little quick steps, the shell rocking from foot to foot; the runtime adds the yaw"},
        "roll": {"clip": "roll_loop", "radius_m": S.ROLL_RADIUS, "enter": "roll_start", "exit": "roll_stop",
                 "note": "when it hurries: roll_start tucks it in, roll_loop while the runtime spins it, "
                         "roll_stop pops it back on its feet"},
        "squash": {"limits": [0.97, 1.03], "hole_counter_fraction": 0.0, "eye_counter_fraction": 0.0,
                   "note": "a stone: no squash and stretch; 2 to 3 percent on a hard landing only"},
        "eye_units": "lens half-width, UV 0..1 -> -1..1",
        "face": {
            "eye_lens": {"width": S.EYE_W, "height": S.EYE_H, "centers": [[S.EYE_X, S.EYE_Z], [-S.EYE_X, S.EYE_Z]],
                         "protrude": S.EYE_PROTRUDE},
            "mouth": {"center_z": S.MOUTH_Z, "width": S.MOUTH_W, "socket": "socket_mouth",
                      "texcoord_1_origin": [0.0, S.MOUTH_Z]},
            "cheeks": {"x": S.CHEEK_X, "z": S.CHEEK_Z, "width": S.CHEEK_W, "height": S.CHEEK_H},
            "eye_shading": "as the jelly's (jelly.meta.json face.eye_shading), the lids in the stone colour",
        },
        "events": CL.EVENTS,
        "clip_roles": CL.ROLES,
        "build": {"blender": bpy.app.version_string, "vertex_color_stats": vc_stats},
    }
    EX.write_meta(os.path.join(out, "caillou.meta.json"), clips, MK.MASK_LAYOUT, extra)
    import caillou_play as PY
    PY.write(os.path.join(out, "caillou.play.json"), rig, sockets, clips)
    log("play: caillou.play.json")

    b = Build()
    b.out, b.glb, b.parts, b.rig, b.sockets, b.clips, b.clip_data = out, glb, parts, rig, sockets, clips, clip_data
    b.weight_report = weight_report
    b.stage = PV.Stage(parts, rig, sockets, clips, clip_data)
    return b


def main():
    args = parse_args()
    t0 = time.time()
    if args.props_only:
        build_props(args.out)
        return
    b = build(args.out)
    import caillou_clips as CL
    import caillou_preview as PV
    out, glb, clips, stage = b.out, b.glb, b.clips, b.stage
    work = tempfile.mkdtemp(prefix="caillou_validate_")
    if args.previews is not None:
        pdir = args.previews if args.previews not in ("", ".") else os.path.join(out, "previews")
        only = [n.strip() for n in args.clips.split(",") if n.strip()] or None
        PV.render_previews(stage, os.path.abspath(pdir), anim=args.anim, only=only,
                           own={c.name for c in clips if c.own})
        log("previews: " + os.path.abspath(pdir))
    if args.no_validate:
        log("built in %.1f s, render checks skipped" % (time.time() - t0))
        return
    only_check = [n.strip() for n in args.check_clips.split(",") if n.strip()] or None
    report = PV.run_validation(stage, glb, {c.name: c.N for c in clips}, work, CL.AIRBORNE, CL.NO_SKATE, only_check)
    report["weights"] = b.weight_report
    if only_check:
        log("motion checked on %s only: report not written" % only_check)
        return
    with open(os.path.join(out, "caillou.validation.json"), "w") as fh:
        json.dump(report, fh, indent=1, default=str)
        fh.write("\n")
    print(json.dumps(report["glb"], indent=1, default=str))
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
