"""glTF export shared by every wibble: the exact exporter settings of docs/creature.md, a check that
the exporter still has them, and a GLB writer whose triangle order is stable from run to run."""

import json
import os

import bpy

EXPORT_SETTINGS = dict(
    export_format="GLB", use_selection=True, export_yup=True, export_apply=True,
    export_texcoords=True, export_normals=True, export_tangents=False,
    export_vertex_color="ACTIVE", export_materials="EXPORT", export_image_format="NONE",
    export_skins=True, export_all_influences=False, export_def_bones=False,
    export_rest_position_armature=True, export_hierarchy_flatten_bones=False,
    export_animations=True, export_animation_mode="ACTIONS", export_force_sampling=True,
    export_frame_step=1, export_anim_slide_to_zero=True, export_optimize_animation_size=False,
    export_morph=False, export_draco_mesh_compression_enable=False,
    export_extras=True, export_cameras=False, export_lights=False,
)


def check_parameters(settings=EXPORT_SETTINGS):
    """Fail loudly if the exporter renamed or dropped a parameter or an enum value."""
    props = bpy.ops.export_scene.gltf.get_rna_type().properties
    missing, bad = [], []
    for key, val in settings.items():
        if key not in props:
            missing.append(key)
            continue
        p = props[key]
        if p.type == "ENUM":
            items = [it.identifier for it in p.enum_items]
            if items and val not in items:
                bad.append("%s=%r not in %s" % (key, val, items))
    if missing or bad:
        raise RuntimeError("glTF exporter parameters changed: missing %s; bad values %s" % (missing, bad))
    return True


def _select_only(objs):
    for ob in bpy.context.view_layer.objects:
        ob.select_set(False)
    for ob in objs:
        ob.select_set(True)


def export_glb(path, objs, active=None, **overrides):
    check_parameters()
    settings = dict(EXPORT_SETTINGS)
    settings.update(overrides)
    os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    _select_only(objs)
    vl = bpy.context.view_layer
    if active is not None:
        vl.objects.active = active
    with bpy.context.temp_override(selected_objects=list(objs), selected_editable_objects=list(objs),
                                   active_object=active or objs[0], object=active or objs[0],
                                   scene=bpy.context.scene, view_layer=vl):
        res = bpy.ops.export_scene.gltf(filepath=os.path.abspath(path), **settings)
    if "FINISHED" not in res:
        raise RuntimeError("glTF export failed: %s" % res)
    canonicalize_indices(os.path.abspath(path))
    share_indices(os.path.abspath(path))
    return os.path.abspath(path)


def canonicalize_indices(path):
    """Make triangle order deterministic.

    The exporter sometimes emits the same triangles in a different order from one run to the
    next. Each triangle is rotated so its smallest index comes first (winding kept), then the
    list is sorted. Rendering is unaffected; the GLB becomes byte-stable.
    """
    import struct

    import numpy as np
    with open(path, "rb") as fh:
        data = bytearray(fh.read())
    jlen = struct.unpack_from("<I", data, 12)[0]
    js = json.loads(bytes(data[20:20 + jlen]).decode("utf-8"))
    boff = 20 + jlen + 8
    done = set()
    for mesh in js.get("meshes", []):
        for prim in mesh["primitives"]:
            if prim.get("mode", 4) != 4 or "indices" not in prim or prim["indices"] in done:
                continue
            done.add(prim["indices"])
            acc = js["accessors"][prim["indices"]]
            bv = js["bufferViews"][acc["bufferView"]]
            dt = {5121: np.uint8, 5123: np.uint16, 5125: np.uint32}[acc["componentType"]]
            start = boff + bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
            n = acc["count"]
            nbytes = n * np.dtype(dt).itemsize
            tri = np.frombuffer(bytes(data[start:start + nbytes]), dtype=dt).reshape(-1, 3).copy()
            k = np.argmin(tri, axis=1)
            rows = np.arange(len(tri))
            tri = np.stack([tri[rows, k], tri[rows, (k + 1) % 3], tri[rows, (k + 2) % 3]], axis=1)
            order = np.lexsort((tri[:, 2], tri[:, 1], tri[:, 0]))
            data[start:start + nbytes] = tri[order].astype(dt).tobytes()
    with open(path, "wb") as fh:
        fh.write(bytes(data))


def share_indices(path):
    """Make index sharing deterministic.

    The exporter shares one index accessor between meshes whose triangles it emits identically (the dish's
    three berries, the foam's core and film: spheres of the same topology), and its triangle order changes
    from run to run (with Python's string hash seed, randomized per run): so a build shares some, all or none
    of them. Once canonicalize_indices has sorted the triangles, identical index lists are identical bytes:
    each primitive is pointed at the first accessor with the same indices, and the accessors and buffer views
    no longer used are dropped, the binary packed again as the exporter packs it (each view after the last,
    4-byte aligned). A file with nothing to share is left untouched, byte for byte.
    """
    import struct

    with open(path, "rb") as fh:
        data = fh.read()
    jlen = struct.unpack_from("<I", data, 12)[0]
    js = json.loads(data[20:20 + jlen].decode("utf-8"))
    boff = 20 + jlen + 8
    blen = struct.unpack_from("<I", data, 20 + jlen)[0]
    blob = data[boff:boff + blen]
    accs, views = js.get("accessors", []), js.get("bufferViews", [])
    if any("sparse" in a for a in accs) or len(js.get("buffers", [])) != 1:
        return False
    # an extension may point at accessors in ways not followed here (or name ids that are not accessors, as
    # Draco's attributes): such a file is left as the exporter wrote it
    if js.get("extensionsUsed"):
        return False

    def body(i):
        a = accs[i]
        bv = views[a["bufferView"]]
        start = bv.get("byteOffset", 0) + a.get("byteOffset", 0)
        size = {5121: 1, 5123: 2, 5125: 4}[a["componentType"]] * a["count"]
        return a["componentType"], a["count"], blob[start:start + size]

    first, remap = {}, {}
    for mesh in js.get("meshes", []):
        for prim in mesh["primitives"]:
            i = prim.get("indices")
            if i is None:
                continue
            key = body(i)
            if first.setdefault(key, i) != i:
                remap[i] = first[key]
    if not remap:
        return False
    # the exporter's packing, checked: views in order, each 4-byte aligned after the last
    end = 0
    for bv in views:
        end += -end % 4
        if bv.get("buffer", 0) != 0 or bv.get("byteOffset", 0) != end:
            return False
        end += bv["byteLength"]
    for mesh in js["meshes"]:
        for prim in mesh["primitives"]:
            if prim.get("indices") in remap:
                prim["indices"] = remap[prim["indices"]]

    used = set()

    def refs(o, fix=None):
        """Every accessor index outside the accessors themselves (collected, or renumbered by `fix`)."""
        if isinstance(o, list):
            for x in o:
                refs(x, fix)
            return
        if not isinstance(o, dict):
            return
        for k, v in list(o.items()):
            if k in ("indices", "inverseBindMatrices", "input", "output") and isinstance(v, int):
                if fix:
                    o[k] = fix[v]
                else:
                    used.add(v)
            elif k == "attributes":
                for name, a in list(v.items()):
                    if fix:
                        v[name] = fix[a]
                    else:
                        used.add(a)
            elif k == "targets":
                # morph targets: a list of {POSITION: n, NORMAL: n, ...}, each an accessor
                for target in v:
                    for name, a in list(target.items()):
                        if fix:
                            target[name] = fix[a]
                        else:
                            used.add(a)
            elif k not in ("accessors", "bufferViews"):
                refs(v, fix)

    refs(js)
    keep = [i for i in range(len(accs)) if i in used]
    acc_new = {old: new for new, old in enumerate(keep)}
    view_used = {accs[i]["bufferView"] for i in keep}
    view_used |= {img["bufferView"] for img in js.get("images", []) if "bufferView" in img}
    kept_views = [i for i in range(len(views)) if i in view_used]
    view_new = {old: new for new, old in enumerate(kept_views)}
    refs(js, acc_new)
    js["accessors"] = [accs[i] for i in keep]
    for a in js["accessors"]:
        a["bufferView"] = view_new[a["bufferView"]]
    for img in js.get("images", []):
        if "bufferView" in img:
            img["bufferView"] = view_new[img["bufferView"]]
    out = bytearray()
    new_views = []
    for i in kept_views:
        bv = dict(views[i])
        out += b"\0" * (-len(out) % 4)
        src = bv.get("byteOffset", 0)
        bv["byteOffset"] = len(out)
        out += blob[src:src + bv["byteLength"]]
        new_views.append(bv)
    out += b"\0" * (-len(out) % 4)
    js["bufferViews"] = new_views
    js["buffers"][0]["byteLength"] = len(out)
    text = json.dumps(js, separators=(",", ":")).encode("utf-8")
    text += b" " * (-len(text) % 4)
    glb = bytearray(struct.pack("<III", 0x46546C67, 2, 12 + 8 + len(text) + 8 + len(out)))
    glb += struct.pack("<II", len(text), 0x4E4F534A) + text
    glb += struct.pack("<II", len(out), 0x004E4942) + out
    with open(path, "wb") as fh:
        fh.write(bytes(glb))
    return True
