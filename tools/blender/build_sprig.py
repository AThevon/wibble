"""Build Sprig end to end, headless.

blender -b --factory-startup -P tools/blender/build_sprig.py -- --out assets/creatures/sprig [--previews [DIR]]

Steps: geometry, masks, rig, weights, clips, GLB export, meta.json, play.json, its toys' props, optional previews,
validation. Any failed check exits with code 1.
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
    ap = argparse.ArgumentParser(prog="build_sprig")
    ap.add_argument("--out", default="assets/creatures/sprig")
    ap.add_argument("--previews", nargs="?", const="", default=None,
                    help="render previews; optional directory (default <out>/previews; '.' also means default)")
    ap.add_argument("--anim", action="store_true", help="also render PNG sequences, contact sheets and MP4s")
    ap.add_argument("--clips", default="",
                    help="previews of these clips only (comma separated): their strips and, with --anim, sequences")
    ap.add_argument("--no-validate", action="store_true", help="skip the render-based checks (quick looks)")
    ap.add_argument("--check-clips", default="", help="run the per-frame motion check on these clips only (iteration)")
    ap.add_argument("--props-only", action="store_true", help="build only its toys' props (quick, the asset untouched)")
    ap.add_argument("--rest-only", action="store_true",
                    help="geometry, masks and rig only, the rest sheets rendered to --previews (a quick look, no asset)")
    return ap.parse_args(argv)


def log(msg):
    print("[sprig] " + msg, flush=True)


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
    """Its toys' props (sprig_props.py), each its own GLB in `out`."""
    import creature_props as PP
    import sprig_props as PR
    sc = sc or setup_scene()
    out = os.path.abspath(out)
    os.makedirs(out, exist_ok=True)
    props = PR.build_all(sc)
    PP.export(out, props)
    log("props: " + ", ".join(sorted(props)))


def build_body(out, mask_path):
    import sprig_geo as G
    import sprig_masks as MK
    import sprig_rig as RG
    col, parts = G.build_all()
    log("geometry: " + ", ".join("%s %d v" % (k, len(v.data.vertices)) for k, v in parts.items()))
    vc_stats = MK.build_vertex_colors(parts)
    mask_img = MK.paint_masks()
    MK.save_mask_image(mask_img, mask_path)
    log("masks: COLOR_0 and %s (%dx%d)" % (os.path.basename(mask_path), MK.MASK_W, MK.MASK_H))
    rig = RG.build_armature(col)
    sockets = RG.build_sockets(col, rig)
    weight_report = RG.skin(parts, rig)
    log("rig: %d bones, %d sockets, weights ok" % (len(rig.data.bones), len(sockets)))
    return col, parts, rig, sockets, weight_report, vc_stats


def build(out):
    random.seed(7)
    np.random.seed(7)
    sc = setup_scene()

    import creature_anim as AN
    import sprig_clips as CL
    import sprig_clips_walk as WK
    import sprig_export as EX
    import sprig_masks as MK
    import sprig_preview as PV
    import sprig_spec as S
    import sprig_validate as VA

    out = os.path.abspath(out)
    os.makedirs(out, exist_ok=True)
    EX.check_parameters()
    col, parts, rig, sockets, weight_report, vc_stats = build_body(out, os.path.join(out, "sprig_masks.png"))

    info = AN.RigInfo(rig)
    CL.RIG_INFO = info
    clips = CL.build_all()
    clip_data = {}
    for c in clips:
        _, data = AN.write_action(bpy, rig, c, info)
        clip_data[c.name] = data
    log("clips: %d actions (%d Sprig's own)" % (len(clips), sum(1 for c in clips if c.own)))
    sc.frame_set(0)

    glb = os.path.join(out, "sprig.glb")
    EX.export_glb(glb, EX.creature_objects(rig, parts, sockets), active=rig)
    names = {a.get("name") for a in VA.GLB(glb).json.get("animations", [])}
    if not {c.name for c in clips} <= names:
        log("ACTIONS export missed %s, retrying with NLA_TRACKS" % sorted({c.name for c in clips} - names))
        EX.export_glb(glb, EX.creature_objects(rig, parts, sockets), active=rig,
                      export_animation_mode="NLA_TRACKS")
    log("export: %s (%.1f KB)" % (glb, os.path.getsize(glb) / 1024.0))
    build_props(out, sc)

    extra = {
        "files": {"glb": "sprig.glb", "masks": "sprig_masks.png", "meta": "sprig.meta.json",
                  "play": "sprig.play.json"},
        "walk": {"clip": "walk_waddle", "stride_m": WK.GAITS["walk_waddle"]["stride_m"], "steps_per_loop": 2,
                 "speed_m_s": WK.GAITS["walk_waddle"]["speed_m_s"],
                 "note": "its waddle, the pot rocking over each planted foot; the runtime adds the yaw"},
        "gaits": WK.GAITS,
        "roll": {"clip": "roll_loop", "radius_m": S.ROLL_RADIUS,
                 "note": "a pot can roll on its side, but Sprig never rolls on purpose: in a hurry it waddles fast "
                         "(jog); roll_loop is a tumble on its side, its leaves folded, if the engine ever plays it"},
        "squash": {"limits": list(S.SQUASH_LIMITS), "hole_counter_fraction": 0.0, "eye_counter_fraction": 0.2,
                   "note": "clay: a soft squash into landings and a stretch into a hop, stiffer than the jelly's"},
        "eye_units": "lens half-width, UV 0..1 -> -1..1",
        "face": {
            "eye_lens": {"width": S.EYE_W, "height": S.EYE_H, "centers": [[S.EYE_X, S.EYE_Z], [-S.EYE_X, S.EYE_Z]],
                         "protrude": S.EYE_PROTRUDE},
            "mouth": {"center_z": S.MOUTH_Z, "width": S.MOUTH_W, "socket": "socket_mouth",
                      "texcoord_1_origin": [0.0, S.MOUTH_Z]},
            "cheeks": {"x": S.CHEEK_X, "z": S.CHEEK_Z, "width": S.CHEEK_W, "height": S.CHEEK_H},
            "eye_shading": "as the jelly's (jelly.meta.json face.eye_shading), the lids in the pot's colour",
        },
        "director_slots": CL.DIRECTOR_SLOTS,
        "events": CL.EVENTS,
        "clip_roles": CL.ROLES,
        "build": {"blender": bpy.app.version_string, "vertex_color_stats": vc_stats},
    }
    EX.write_meta(os.path.join(out, "sprig.meta.json"), clips, MK.MASK_LAYOUT, extra)
    if not CL.PARTIAL:
        import sprig_clips_toys as TY
        with open(os.path.join(out, "sprig.play.json"), "w") as fh:
            json.dump(TY.play_book(clips), fh, indent=1)
            fh.write("\n")
        log("play: sprig.play.json")

    b = Build()
    b.out, b.glb, b.parts, b.rig, b.sockets, b.clips, b.clip_data = out, glb, parts, rig, sockets, clips, clip_data
    b.weight_report = weight_report
    b.stage = PV.Stage(parts, rig, sockets, clips, clip_data)
    return b


def rest_only(pdir):
    import sprig_preview as PV
    setup_scene()
    tmp = tempfile.mkdtemp(prefix="sprig_rest_")
    _, parts, rig, sockets, _, _ = build_body(tmp, os.path.join(tmp, "sprig_masks.png"))
    rig.animation_data_create()
    stage = PV.Stage(parts, rig, sockets, [], {})
    os.makedirs(pdir, exist_ok=True)
    PV.rest_sheets(stage, pdir, tmp)
    log("rest sheets: " + pdir)


def main():
    args = parse_args()
    t0 = time.time()
    if args.props_only:
        build_props(args.out)
        return
    if args.rest_only:
        pdir = args.previews if args.previews not in (None, "", ".") else os.path.join(args.out, "previews")
        rest_only(os.path.abspath(pdir))
        return
    b = build(args.out)
    import sprig_clips as CL
    import sprig_preview as PV
    out, glb, clips, stage = b.out, b.glb, b.clips, b.stage
    work = tempfile.mkdtemp(prefix="sprig_validate_")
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
    with open(os.path.join(out, "sprig.validation.json"), "w") as fh:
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
