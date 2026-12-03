"""Whether two GLBs hold the same thing, the exporter's version stamp left out.

python3 tools/blender/glb_same.py a.glb b.glb [c.glb d.glb ...]

Pairs of files: each pair is the same when its binary chunk is byte for byte the same and its JSON is the same but
for `asset.generator` (the glTF exporter writes its version there, so a build on a newer Blender differs from the
committed file by that stamp alone). Prints each pair's verdict, exits 1 if any pair differs.
"""

import json
import struct
import sys


def chunks(path):
    with open(path, "rb") as fh:
        data = fh.read()
    jlen = struct.unpack_from("<I", data, 12)[0]
    js = json.loads(data[20:20 + jlen].decode("utf-8"))
    blen = struct.unpack_from("<I", data, 20 + jlen)[0] if len(data) > 20 + jlen else 0
    blob = data[20 + jlen + 8:20 + jlen + 8 + blen]
    stamp = js.get("asset", {}).pop("generator", None)
    return js, blob, stamp


def same(a, b):
    ja, ba, sa = chunks(a)
    jb, bb, sb = chunks(b)
    if ja != jb:
        return False, "the JSON differs"
    if ba != bb:
        return False, "the binary differs"
    return True, "same" + ("" if sa == sb else " but for the stamp (%s, %s)" % (sa, sb))


def main(argv):
    if len(argv) < 2 or len(argv) % 2:
        print(__doc__.strip())
        return 2
    bad = 0
    for a, b in zip(argv[0::2], argv[1::2]):
        ok, why = same(a, b)
        bad += not ok
        print("%s %s: %s" % (a, b, why))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
