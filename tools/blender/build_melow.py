"""Build Melow end to end, headless.

blender -b --factory-startup -P tools/blender/build_melow.py -- --out assets/creatures/melow [--previews [DIR]]

Steps: geometry, masks, rig, weights, clips, GLB export, meta.json, optional previews, validation.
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
    ap = argparse.ArgumentParser(prog="build_melow")
    ap.add_argument("--out", default="assets/creatures/melow")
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
    print("[melow] " + msg, flush=True)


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


def glasses_clearance(parts):
    """How far forward the lowered glasses must slide so no point of the frame, the temples or the lenses comes
    nearer the rind than 3.5 mm, cocked up to S.GLASSES_TILT_MAX too (the temples are shaped to clear it without:
    melow_geo.temple_path)."""
    import melow_clips as CL
    import melow_spec as S
    from mathutils import Vector
    pts = [v.co.copy() for v in parts["melow_glasses_lens"].data.vertices]
    pts += [v.co.copy() for v in parts["melow_glasses_frame"].data.vertices]
    for k in range(0, 101):
        fwd = 0.0005 * k
        CL.GLASSES_FWD = fwd
        worst = 1.0
        for down in (0.0, 0.25, 0.5, 0.75, 1.0):
            for tilt in (-S.GLASSES_TILT_MAX, 0.0, S.GLASSES_TILT_MAX):
                M = CL.glasses_matrix(down, tilt)
                q = np.array([tuple(M @ Vector(p)) for p in pts])
                worst = min(worst, float(S.body_sdf(q).min()))
        if worst >= 0.0035:
            return fwd
    raise RuntimeError("the lowered glasses cannot clear the rind")


def build_props(out, sc=None):
    """Its toys' props (melow_props.py), each its own GLB in `out`."""
    import creature_props as PP
    import melow_props as PR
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

    import creature_anim as AN
    import melow_clips as CL
    import melow_clips_walk as WK
    import melow_export as EX
    import melow_geo as G
    import melow_masks as MK
    import melow_preview as PV
    import melow_rig as RG
    import melow_spec as S
    import melow_validate as VA

    out = os.path.abspath(out)
    os.makedirs(out, exist_ok=True)
    EX.check_parameters()

    col, parts = G.build_all()
    log("geometry: " + ", ".join("%s %d v" % (k, len(v.data.vertices)) for k, v in parts.items()))
    vc_stats = MK.build_vertex_colors(parts)
    mask_img = MK.paint_masks()
    MK.save_mask_image(mask_img, os.path.join(out, "melow_masks.png"))
    log("masks: COLOR_0 and melow_masks.png (%dx%d)" % (MK.MASK_W, MK.MASK_H))

    CL.GLASSES_FWD = glasses_clearance(parts)
    log("glasses: lowered, they slide %.1f mm forward to clear the rind" % (1000 * CL.GLASSES_FWD))

    rig = RG.build_armature(col)
    sockets = RG.build_sockets(col, rig)
    weight_report = RG.skin(parts, rig)
    log("rig: %d bones, %d sockets, weights ok" % (len(rig.data.bones), len(sockets)))

    info = AN.RigInfo(rig)
    CL.RIG_INFO = info
    clips = CL.build_all()
    clip_data = {}
    for c in clips:
        _, data = AN.write_action(bpy, rig, c, info)
        clip_data[c.name] = data
    log("clips: %d actions (%d Melow's own)" % (len(clips), sum(1 for c in clips if c.own)))
    sc.frame_set(0)

    glb = os.path.join(out, "melow.glb")
    EX.export_glb(glb, EX.creature_objects(rig, parts, sockets), active=rig)
    names = {a.get("name") for a in VA.GLB(glb).json.get("animations", [])}
    if not {c.name for c in clips} <= names:
        log("ACTIONS export missed %s, retrying with NLA_TRACKS" % sorted({c.name for c in clips} - names))
        EX.export_glb(glb, EX.creature_objects(rig, parts, sockets), active=rig,
                      export_animation_mode="NLA_TRACKS")
    log("export: %s (%.1f KB)" % (glb, os.path.getsize(glb) / 1024.0))
    build_props(out, sc)

    extra = {
        "files": {"glb": "melow.glb", "masks": "melow_masks.png", "meta": "melow.meta.json"},
        "walk": {"clip": "walk_waddle", "stride_m": WK.GAITS["walk_waddle"]["stride_m"], "steps_per_loop": 2,
                 "speed_m_s": WK.GAITS["walk_waddle"]["speed_m_s"],
                 "note": "its stroll, nonchalant, its feet planted heel to toe; the runtime adds the yaw"},
        "gaits": WK.GAITS,
        "roll": {"clip": "roll_loop", "radius_m": S.ROLL_RADIUS,
                 "note": "a melon rolls well: limbs tucked, the glasses held on with one hand"},
        "squash": {"limits": list(S.SQUASH_LIMITS), "hole_counter_fraction": 0.0, "eye_counter_fraction": 0.3,
                   "note": "a soft melon: a little squash into landings and stretch into a hop, slow and round"},
        "eye_units": "lens half-width, UV 0..1 -> -1..1",
        "face": {
            "eye_lens": {"width": S.EYE_W, "height": S.EYE_H, "centers": [[S.EYE_X, S.EYE_Z], [-S.EYE_X, S.EYE_Z]],
                         "protrude": S.EYE_PROTRUDE},
            "mouth": {"center_z": S.MOUTH_Z, "width": S.MOUTH_W, "socket": "socket_mouth",
                      "texcoord_1_origin": [0.0, S.MOUTH_Z]},
            "cheeks": {"x": S.CHEEK_X, "z": S.CHEEK_Z, "width": S.CHEEK_W, "height": S.CHEEK_H},
            "glasses": {"lens_centres": [[S.LENS_X, S.GL_Z], [-S.LENS_X, S.GL_Z]], "lens_width": S.LENS_W,
                        "lens_height": S.LENS_H, "bridge": list(S.BRIDGE),
                        "note": "the eyes sit behind the lenses: hidden while the glasses are on"},
            "brows": {"centres": [[S.BROW_X, S.BROW_Z], [-S.BROW_X, S.BROW_Z]], "length": S.BROW_LEN},
            "eye_shading": "as the jelly's (jelly.meta.json face.eye_shading), the lids in the rind colour",
        },
        "arms": {"chains": [["arm_%s_01" % s, "arm_%s_02" % s, "hand_%s" % s] for s in ("L", "R")],
                 "body": {"centre_gltf": [S.BODY_C[0], S.BODY_C[2], -S.BODY_C[1]],
                          "radii_gltf": [S.BODY_R[0], S.BODY_R[2], S.BODY_R[1]]},
                 "note": "two-bone arms the engine blends as arms (the wrist round the shoulder, the elbow toward "
                         "its pole, the hand the short way), the wrist kept out of the melon (docs/melow.md)"},
        "director_slots": CL.DIRECTOR_SLOTS,
        "events": CL.EVENTS,
        "clip_roles": CL.ROLES,
        "build": {"blender": bpy.app.version_string, "vertex_color_stats": vc_stats},
    }
    EX.write_meta(os.path.join(out, "melow.meta.json"), clips, MK.MASK_LAYOUT, extra)
    if not CL.PARTIAL:
        import melow_clips_toys as TY
        with open(os.path.join(out, "melow.play.json"), "w") as fh:
            json.dump(TY.play_book(clips), fh, indent=1)
            fh.write("\n")
        log("play: melow.play.json")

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
    import melow_clips as CL
    import melow_preview as PV
    out, glb, clips, stage = b.out, b.glb, b.clips, b.stage
    work = tempfile.mkdtemp(prefix="melow_validate_")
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
    with open(os.path.join(out, "melow.validation.json"), "w") as fh:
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
