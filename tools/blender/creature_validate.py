"""GLB reading and the checks every wibble's validation shares (docs/creature.md).

Pure Python and numpy: the reader needs no Blender, so it also reads a GLB outside it.
Every check raises ValidationError; a build fails on any of them.
"""

import json
import struct

import numpy as np


class ValidationError(AssertionError):
    pass


def check(cond, msg):
    if not cond:
        raise ValidationError(msg)


# ---------------------------------------------------------------- GLB reader (pure Python + numpy)
COMP = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
NCOMP = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT2": 4, "MAT3": 9, "MAT4": 16}


class GLB:
    def __init__(self, path):
        with open(path, "rb") as fh:
            data = fh.read()
        magic, version, length = struct.unpack_from("<4sII", data, 0)
        check(magic == b"glTF" and version == 2, "%s is not a glTF 2 binary" % path)
        check(length == len(data), "GLB length mismatch")
        off = 12
        self.json = None
        self.bin = b""
        while off < length:
            clen, ctype = struct.unpack_from("<II", data, off)
            chunk = data[off + 8: off + 8 + clen]
            if ctype == 0x4E4F534A:
                self.json = json.loads(chunk.decode("utf-8"))
            elif ctype == 0x004E4942:
                self.bin = chunk
            off += 8 + clen
        check(self.json is not None, "GLB without a JSON chunk")
        self.path = path
        g = self.json
        self.nodes = g.get("nodes", [])
        self.parent = {}
        for i, n in enumerate(self.nodes):
            for ch in n.get("children", []):
                self.parent[ch] = i

    def accessor(self, idx):
        a = self.json["accessors"][idx]
        bv = self.json["bufferViews"][a["bufferView"]]
        dt = np.dtype(COMP[a["componentType"]])
        n = NCOMP[a["type"]]
        count = a["count"]
        start = bv.get("byteOffset", 0) + a.get("byteOffset", 0)
        stride = bv.get("byteStride", 0)
        if stride and stride != dt.itemsize * n:
            raw = np.frombuffer(self.bin, dtype=np.uint8, count=stride * count, offset=start)
            raw = raw.reshape(count, stride)[:, :dt.itemsize * n].copy()
            arr = raw.view(dt).reshape(count, n)
        else:
            arr = np.frombuffer(self.bin, dtype=dt, count=count * n, offset=start).reshape(count, n)
        arr = arr.astype(np.float64)
        if a.get("normalized"):
            arr = arr / float(np.iinfo(dt).max)
        return arr

    def node_index(self, name):
        for i, n in enumerate(self.nodes):
            if n.get("name") == name:
                return i
        return None

    def node_matrix(self, i):
        n = self.nodes[i]
        if "matrix" in n:
            return np.array(n["matrix"], dtype=float).reshape(4, 4).T
        t = np.array(n.get("translation", [0, 0, 0]), dtype=float)
        x, y, z, w = n.get("rotation", [0, 0, 0, 1])
        s = np.array(n.get("scale", [1, 1, 1]), dtype=float)
        R = np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                      [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                      [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])
        M = np.eye(4)
        M[:3, :3] = R * s
        M[:3, 3] = t
        return M

    def world_matrix(self, i):
        M = self.node_matrix(i)
        p = self.parent.get(i)
        while p is not None:
            M = self.node_matrix(p) @ M
            p = self.parent.get(p)
        return M


# ---------------------------------------------------------------- shared clip checks
def check_clip_samples(g, anims, clip_info, enum_channels):
    """Loops close exactly, the hold clip repeats its last frame, enum channels stay integral."""
    enum_nodes = {}
    for bone, comp in enum_channels:
        enum_nodes.setdefault(g.node_index(bone), []).append(comp)
    worst_seam = 0.0
    for name, a in anims.items():
        frames, loop, hold = clip_info[name]
        for ch in a["channels"]:
            smp = a["samplers"][ch["sampler"]]
            out = g.accessor(smp["output"])
            node, path = ch["target"].get("node"), ch["target"]["path"]
            if loop:
                d = out[-1] - out[0]
                if path == "rotation":
                    d = min(np.abs(out[-1] - out[0]).max(), np.abs(out[-1] + out[0]).max())
                else:
                    d = np.abs(d).max()
                worst_seam = max(worst_seam, float(d))
                check(d < 1e-4, "%s: loop seam %.2e on %s %s" % (name, d, g.nodes[node]["name"], path))
            if hold:
                d = np.abs(out[-1] - out[-2]).max()
                check(d < 1e-6, "%s: last frame is not held on %s %s" % (name, g.nodes[node]["name"], path))
            if path == "translation" and node in enum_nodes:
                bind = np.array(g.nodes[node].get("translation", [0, 0, 0]))
                for comp in enum_nodes[node]:
                    v = out[:, comp] - bind[comp]
                    check(np.all(np.abs(v - np.round(v)) < 1e-4),
                          "%s: enum channel %s.%s is not integral" % (name, g.nodes[node]["name"], "xyz"[comp]))
    return {"loop_seam_max": worst_seam, "enum_channels_integral": True, "hold_ok": True}


def validate_probe(path, probe_name, frame_last, values, fps=30):
    g = GLB(path)
    anims = {a["name"]: a for a in g.json.get("animations", [])}
    check(probe_name in anims, "probe animation missing from the probe GLB")
    a = anims[probe_name]
    rep = {}
    worst = 0.0
    for bone, vals in values.items():
        ni = g.node_index(bone)
        check(ni is not None, "ctrl node %s missing" % bone)
        bind = np.array(g.nodes[ni].get("translation", [0, 0, 0]))
        chs = [c for c in a["channels"] if c["target"].get("node") == ni and c["target"]["path"] == "translation"]
        check(chs, "probe has no translation channel for %s" % bone)
        smp = a["samplers"][chs[0]["sampler"]]
        times = g.accessor(smp["input"])[:, 0]
        out = g.accessor(smp["output"])
        k0 = int(np.argmin(np.abs(times - 0.0)))
        k1 = int(np.argmin(np.abs(times - frame_last / fps)))
        d0 = out[k0] - bind
        d1 = out[k1] - bind
        err = max(np.max(np.abs(d0)), np.max(np.abs(d1 - np.array(vals))))
        worst = max(worst, err)
        check(err < 1e-4, "ctrl round trip %s: delta %s, expected %s" % (bone, d1, vals))
        rep[bone] = [round(float(x), 6) for x in d1]
    rep["max_error"] = worst
    return rep


# ---------------------------------------------------------------- readability
def luminance(rgb):
    c = np.asarray(rgb, dtype=float)
    lin = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    return 0.2126 * lin[..., 0] + 0.7152 * lin[..., 1] + 0.0722 * lin[..., 2]


def contrast(l1, l2):
    hi, lo = max(l1, l2), min(l1, l2)
    return (hi + 0.05) / (lo + 0.05)
