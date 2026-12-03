"""Jelly validation (docs/creature.md). Every check raises ValidationError; the build fails on any of them."""

import json
import os

import numpy as np

import creature_validate as CV
import jelly_spec as S
from creature_validate import GLB, ValidationError, check, contrast, luminance  # noqa: F401


# ---------------------------------------------------------------- GLB checks
def validate_glb(path, clip_frames, clip_info=None):
    g = GLB(path)
    js = g.json
    rep = {}
    # joints
    skins = js.get("skins", [])
    check(len(skins) >= 1, "no skin in the GLB")
    joint_sets = [tuple(g.nodes[j]["name"] for j in sk["joints"]) for sk in skins]
    for js_ in joint_sets:
        check(len(js_) == 31, "skin has %d joints, expected 31" % len(js_))
        check(set(js_) == set(S.BONE_NAMES), "joint names differ: %s" % sorted(set(js_) ^ set(S.BONE_NAMES)))
    rep["joints"] = 31
    # sockets under the right joints, at their rest positions (glTF Y up)
    for name, bone, pos, normal in S.SOCKETS:
        i = g.node_index(name)
        check(i is not None, "socket %s missing" % name)
        p = g.parent.get(i)
        check(p is not None and g.nodes[p].get("name") == bone,
              "socket %s parented to %s, expected %s" % (name, p is not None and g.nodes[p].get("name"), bone))
        W = g.world_matrix(i)
        exp = np.array([pos[0], pos[2], -pos[1]])
        check(np.allclose(W[:3, 3], exp, atol=1e-4), "socket %s at %s, expected %s" % (name, W[:3, 3], exp))
        if normal is not None:
            yaxis = W[:3, 1] / np.linalg.norm(W[:3, 1])
            n_exp = np.array([normal[0], normal[2], -normal[1]])
            check(np.dot(yaxis, n_exp) > 0.999, "socket %s +Y not along its contact normal" % name)
    socket_nodes = [n["name"] for n in g.nodes if n.get("name", "").startswith("socket_")]
    check(len(socket_nodes) == 9, "%d socket nodes, expected 9" % len(socket_nodes))
    rep["sockets"] = 9
    # animations
    anims = {a["name"]: a for a in js.get("animations", [])}
    check(set(anims) == set(clip_frames), "animation names differ: %s" % sorted(set(anims) ^ set(clip_frames)))
    check(len(anims) == len(clip_frames), "%d animations, expected %d" % (len(anims), len(clip_frames)))
    durations = {}
    for name, a in anims.items():
        tmax = 0.0
        tmin = 1e9
        for smp in a["samplers"]:
            acc = js["accessors"][smp["input"]]
            tmax = max(tmax, acc["max"][0])
            tmin = min(tmin, acc["min"][0])
        durations[name] = tmax
        exp = clip_frames[name] / S.FPS
        check(abs(tmin) < 1e-4, "%s does not start at 0 (%g)" % (name, tmin))
        check(abs(tmax - exp) <= 1.0 / S.FPS + 1e-4, "%s lasts %.4f s, expected %.4f" % (name, tmax, exp))
        targets = {(ch["target"].get("node"), ch["target"]["path"]) for ch in a["channels"]}
        root = g.node_index("root")
        for path_ in ("rotation", "scale"):
            if (root, path_) in targets:
                ch = [c for c in a["channels"] if c["target"].get("node") == root and c["target"]["path"] == path_][0]
                vals = g.accessor(a["samplers"][ch["sampler"]]["output"])
                first = vals[0]
                check(np.allclose(vals, first, atol=1e-5), "%s animates root %s" % (name, path_))
        if (root, "translation") in targets:
            ch = [c for c in a["channels"] if c["target"].get("node") == root and c["target"]["path"] == "translation"][0]
            vals = g.accessor(a["samplers"][ch["sampler"]]["output"])
            bind = np.array(g.nodes[root].get("translation", [0, 0, 0]))
            check(np.allclose(vals[:, 0], bind[0], atol=1e-5) and np.allclose(vals[:, 2], bind[2], atol=1e-5),
                  "%s keys root x/y (glTF x/z)" % name)
    rep["animations"] = len(anims)
    rep["durations_ok"] = True
    if clip_info:
        rep.update(check_clip_samples(g, anims, clip_info))
    # meshes
    mats = [m.get("name") for m in js.get("materials", [])]
    check(set(mats) == set(S.MATERIALS), "material names differ: %s" % sorted(set(mats) ^ set(S.MATERIALS)))
    slot = {"M_body": "body", "M_feet": "feet", "M_antenna_loop": "loop", "M_eye_L": "iris_left"}
    for m in js["materials"]:
        if m["name"] in slot:
            exp = S.hex_lin(S.PALETTE[slot[m["name"]]][1])[:3]
            got = m.get("pbrMetallicRoughness", {}).get("baseColorFactor", [0, 0, 0])[:3]
            check(np.allclose(got, exp, atol=1e-3), "%s base colour %s, expected palette %s" % (m["name"], got, exp))
    for n in g.nodes:
        if "extras" in n:
            check(len(json.dumps(n["extras"])) < 1024, "node %s carries %d bytes of extras" % (
                n.get("name"), len(json.dumps(n["extras"]))))
    mesh_nodes = {n.get("name"): n for n in g.nodes if "mesh" in n}
    for oname in S.OBJECTS:
        check(oname in mesh_nodes, "mesh node %s missing" % oname)
    ymin, ymax = 1e9, -1e9
    for oname, n in mesh_nodes.items():
        mesh = js["meshes"][n["mesh"]]
        check(np.allclose(g.world_matrix(g.node_index(oname)), np.eye(4), atol=1e-6) or "skin" in n,
              "mesh node %s is not at identity" % oname)
        for prim in mesh["primitives"]:
            at = prim["attributes"]
            check("targets" not in prim, "%s has morph targets" % oname)
            check("TEXCOORD_0" in at, "%s has no TEXCOORD_0" % oname)
            check("JOINTS_0" in at and "WEIGHTS_0" in at, "%s is not skinned" % oname)
            check("JOINTS_1" not in at and "WEIGHTS_1" not in at, "%s has more than 4 influences" % oname)
            w = g.accessor(at["WEIGHTS_0"])
            check(np.all(np.abs(w.sum(axis=1) - 1.0) < 2e-3), "%s weights do not sum to 1" % oname)
            if oname == "jelly_body":
                check("TEXCOORD_1" in at, "jelly_body has no TEXCOORD_1")
                check("COLOR_0" in at, "jelly_body has no COLOR_0")
            acc = js["accessors"][at["POSITION"]]
            ymin = min(ymin, acc["min"][1])
            ymax = max(ymax, acc["max"][1])
            check(prim.get("material") is not None, "%s primitive without material" % oname)
    height = ymax - ymin
    check(abs(height - 1.0) <= 0.01, "creature height %.4f m, expected 1.000 +- 0.01" % height)
    rep["height"] = round(height, 4)
    rep["materials"] = sorted(mats)
    rep["morph_targets"] = 0
    rep["size_bytes"] = os.path.getsize(path)
    return rep


def check_clip_samples(g, anims, clip_info):
    """Loops close exactly, the hold clip repeats its last frame, enum channels stay integral."""
    return CV.check_clip_samples(g, anims, clip_info, S.ENUM_CHANNELS)


def ctrl_probe_values():
    return {
        "ctrl_gaze": (0.37, -0.52, 0.11),
        "ctrl_lid_L": (0.8, 0.25, 3.0),
        "ctrl_lid_R": (0.15, 0.6, 5.0),
        "ctrl_mouth": (4.0, 0.7, -0.35),
        "ctrl_fx": (0.9, 1.25, 0.4),
        "ctrl_film": (0.66, -0.8, 6.0),
    }


def validate_probe(path, probe_name, frame_last):
    return CV.validate_probe(path, probe_name, frame_last, ctrl_probe_values(), S.FPS)


# ---------------------------------------------------------------- readability
def count_hole_pixels(alpha, bbox):
    x0, y0, x1, y1 = bbox
    sub = alpha[max(0, y0):y1 + 1, max(0, x0):x1 + 1]
    return int(np.sum(sub <= 0.0))
