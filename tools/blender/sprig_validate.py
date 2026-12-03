"""Sprig's GLB checks. Every check raises ValidationError; the build fails on any of them."""

import json
import os

import numpy as np

import creature_validate as CV
import sprig_spec as S
from creature_validate import GLB, ValidationError, check, contrast, luminance  # noqa: F401


def validate_glb(path, clip_frames, clip_info=None):
    g = GLB(path)
    js = g.json
    rep = {}
    skins = js.get("skins", [])
    check(len(skins) >= 1, "no skin in the GLB")
    n_bones = len(S.BONE_NAMES)
    for sk in skins:
        names = tuple(g.nodes[j]["name"] for j in sk["joints"])
        check(len(names) == n_bones, "skin has %d joints, expected %d" % (len(names), n_bones))
        check(set(names) == set(S.BONE_NAMES), "joint names differ: %s" % sorted(set(names) ^ set(S.BONE_NAMES)))
    rep["joints"] = n_bones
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
    check(len(socket_nodes) == len(S.SOCKETS), "%d socket nodes, expected %d" % (len(socket_nodes), len(S.SOCKETS)))
    rep["sockets"] = len(S.SOCKETS)
    anims = {a["name"]: a for a in js.get("animations", [])}
    check(set(anims) == set(clip_frames), "animation names differ: %s" % sorted(set(anims) ^ set(clip_frames)))
    root = g.node_index("root")
    for name, a in anims.items():
        tmax, tmin = 0.0, 1e9
        for smp in a["samplers"]:
            acc = js["accessors"][smp["input"]]
            tmax = max(tmax, acc["max"][0])
            tmin = min(tmin, acc["min"][0])
        exp = clip_frames[name] / S.FPS
        check(abs(tmin) < 1e-4, "%s does not start at 0 (%g)" % (name, tmin))
        check(abs(tmax - exp) <= 1.0 / S.FPS + 1e-4, "%s lasts %.4f s, expected %.4f" % (name, tmax, exp))
        for ch in a["channels"]:
            if ch["target"].get("node") != root:
                continue
            vals = g.accessor(a["samplers"][ch["sampler"]]["output"])
            path_ = ch["target"]["path"]
            if path_ in ("rotation", "scale"):
                check(np.allclose(vals, vals[0], atol=1e-5), "%s animates root %s" % (name, path_))
            else:
                bind = np.array(g.nodes[root].get("translation", [0, 0, 0]))
                check(np.allclose(vals[:, 0], bind[0], atol=1e-5) and np.allclose(vals[:, 2], bind[2], atol=1e-5),
                      "%s keys root x/y (glTF x/z)" % name)
    rep["animations"] = len(anims)
    rep["durations_ok"] = True
    if clip_info:
        rep.update(CV.check_clip_samples(g, anims, clip_info, S.ENUM_CHANNELS))
    mats = [m.get("name") for m in js.get("materials", [])]
    check(set(mats) == set(S.MATERIALS), "material names differ: %s" % sorted(set(mats) ^ set(S.MATERIALS)))
    for m in js["materials"]:
        slot = S.MATERIAL_SLOTS.get(m["name"])
        if slot is None:
            continue
        exp = S.hex_lin(S.PALETTE[slot])[:3]
        got = m.get("pbrMetallicRoughness", {}).get("baseColorFactor", [0, 0, 0])[:3]
        check(np.allclose(got, exp, atol=1e-3), "%s base colour %s, expected palette %s" % (m["name"], got, exp))
    for n in g.nodes:
        if "extras" in n:
            check(len(json.dumps(n["extras"])) < 1024, "node %s carries %d bytes of extras" % (
                n.get("name"), len(json.dumps(n["extras"]))))
    mesh_nodes = {n.get("name"): n for n in g.nodes if "mesh" in n}
    for oname in S.OBJECTS:
        check(oname in mesh_nodes, "mesh node %s missing" % oname)
    joint_names = [g.nodes[j]["name"] for j in skins[0]["joints"]]
    ymin, ymax = 1e9, -1e9
    for oname, n in mesh_nodes.items():
        mesh = js["meshes"][n["mesh"]]
        for prim in mesh["primitives"]:
            at = prim["attributes"]
            check("targets" not in prim, "%s has morph targets" % oname)
            check("TEXCOORD_0" in at, "%s has no TEXCOORD_0" % oname)
            check("COLOR_0" in at, "%s has no COLOR_0" % oname)
            check("JOINTS_0" in at and "WEIGHTS_0" in at, "%s is not skinned" % oname)
            check("JOINTS_1" not in at and "WEIGHTS_1" not in at, "%s has more than 4 influences" % oname)
            w = g.accessor(at["WEIGHTS_0"])
            check(np.all(np.abs(w.sum(axis=1) - 1.0) < 2e-3), "%s weights do not sum to 1" % oname)
            joints = g.accessor(at["JOINTS_0"])
            used = {joint_names[int(j)] for j in np.unique(joints[w > 1e-4])}
            if oname == "sprig_body":
                check("TEXCOORD_1" in at, "sprig_body has no TEXCOORD_1")
                check(used == {"cog", "crown"}, "the pot rides %s, expected the cog and the crown" % sorted(used))
            if oname == "sprig_soil":
                check(used == {"crown"}, "the soil rides %s, expected the crown" % sorted(used))
            if oname == "sprig_stem":
                want = set(S.STEM_BONES) | {"bud", "crown"} | {b for b in S.LEAF_BONES if b.endswith("_01")}
                check(set(S.STEM_BONES) <= used <= want | set(S.LEAF_BONES), "the stem rides %s" % sorted(used))
            if oname == "sprig_leaves":
                check(used == set(S.LEAF_BONES), "the leaves ride %s" % sorted(used))
            if oname == "sprig_petals":
                check(used == set(S.PETAL_BONES), "the petals ride %s" % sorted(used))
            if oname == "sprig_bud":
                check(used == {"bud"}, "the bud rides %s" % sorted(used))
            if oname == "sprig_hands":
                check(set(S.FINGER_BONES) | {"hand_L", "hand_R"} == used, "the hands ride %s" % sorted(used))
            acc = js["accessors"][at["POSITION"]]
            ymin = min(ymin, acc["min"][1])
            ymax = max(ymax, acc["max"][1])
            check(prim.get("material") is not None, "%s primitive without material" % oname)
    height = ymax - ymin
    check(abs(height - S.TOTAL_HEIGHT) <= 0.01, "creature height %.4f m, expected %.3f" % (height, S.TOTAL_HEIGHT))
    rep["height"] = round(height, 4)
    rep["materials"] = sorted(mats)
    rep["morph_targets"] = 0
    rep["size_bytes"] = os.path.getsize(path)
    return rep


def ctrl_probe_values():
    return {
        "ctrl_gaze": (0.37, -0.52, 0.11),
        "ctrl_lid_L": (0.8, 0.25, 3.0),
        "ctrl_lid_R": (0.15, 0.6, 5.0),
        "ctrl_mouth": (7.0, 0.7, -0.35),
        "ctrl_fx": (0.9, 0.75, 0.6),
        "ctrl_bloom": (0.8, 0.45, 0.0),
        "ctrl_light": (-0.7, 0.4, 1.0),
    }


def validate_probe(path, probe_name, frame_last):
    return CV.validate_probe(path, probe_name, frame_last, ctrl_probe_values(), S.FPS)
