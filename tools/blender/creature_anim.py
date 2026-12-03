"""Clip authoring framework shared by every wibble (jelly_clips.py, caillou_clips.py).

Each creature binds it to its own spec module by subclassing Clip and setting `spec`
(BONE_NAMES, CTRL_BONES, ENUM_CHANNELS, FPS); nothing here names a creature's bones but the
jelly's antenna loop, whose face lock only runs on a rig that has one.

Authoring model
- A clip holds sparse key poses per bone, in *rest-aligned world axes*:
  loc (dx, dy, dz) meters, rot (rx, ry, rz) degrees, scale (sx, sy, sz).
  rx + leans the top toward the viewer (-Y), ry + rolls the top toward +X (screen right,
  clockwise on screen), rz + turns the front toward +X. Rotations compose Rz @ Ry @ Rx.
- `lscale` / `lrot` are bone-local (along-bone stretch, tilt of a data bone).
- Keys live on named layers. Layers add (loc, rot) or multiply (scale), so helpers such as
  squash or breath never overwrite the main pose.
- Each key carries the interpolation of the segment that leaves it:
  ease (in-out), in, out, snap (fast in, soft out), smooth (Catmull-Rom), linear, const.
- Loops evaluate periodically, so key N always equals key 0 and tangents wrap.
- Secondary motion: `drag` runs a damped spring on a source signal and adds the lag
  (overlap and follow-through); `plant` pins a foot on the ground with FK.
- The writer bakes every frame of every bone (export samples every frame anyway).
"""

import math

import numpy as np
from mathutils import Euler, Matrix, Quaternion, Vector

INTERPS = ("ease", "in", "out", "snap", "smooth", "linear", "const")
GROUP_DEFAULT = {"loc": 0.0, "rot": 0.0, "scale": 1.0, "lscale": 1.0, "lrot": 0.0, "ctrl": 0.0,
                 "off": 0.0, "w": 0.0}
MULT = {"scale", "lscale"}


class Clip:
    spec = None   # the creature's spec module, set by its subclass

    def __init__(self, name, frames, loop, priority, layers, desc="", hold_last=False):
        self.name = name
        self.N = frames
        self.loop = loop
        self.priority = priority
        self.layers = layers
        self.desc = desc
        self.hold_last = hold_last
        self.tracks = {}      # (bone, layer, group) -> list of (frame, tuple, interp)
        self.drags = []
        self.plants = {}      # side -> True
        self.events = {}

    # ------------------------------------------------------------ keys
    def k(self, bone, f, loc=None, rot=None, scale=None, lscale=None, lrot=None, i="ease", layer="main"):
        assert i in INTERPS, i
        S = self.spec
        assert bone in S.BONE_NAMES or bone.startswith("@"), bone
        if bone == "root":
            assert loc is None or (loc[0] in (None, 0) and loc[1] in (None, 0)), \
                "%s: root loc x/y are runtime-owned" % self.name
            assert rot is None and scale is None and lscale is None and lrot is None, \
                "%s: clips key only root loc z" % self.name
        if bone in S.CTRL_BONES:
            assert loc is None, "%s: use ctrl() for data-bone translation" % self.name
        for g, val in (("loc", loc), ("rot", rot), ("scale", scale), ("lscale", lscale), ("lrot", lrot)):
            if val is not None:
                self._add(bone, layer, g, f, val, i)
        return self

    def _add(self, bone, layer, group, f, val, i):
        assert 0 <= f <= self.N, "%s: key %s at frame %s outside 0..%d" % (self.name, bone, f, self.N)
        val = tuple(val) if isinstance(val, (tuple, list)) else (val, val, val)
        assert len(val) == 3
        self.tracks.setdefault((bone, layer, group), []).append((float(f), val, i))

    def ctrl(self, bone, f, g, i="ease"):
        assert bone in self.spec.CTRL_BONES, bone
        self._add(bone, "main", "ctrl", f, g, i)
        return self

    def event(self, name, f):
        self.events[name] = int(f)

    # ------------------------------------------------------------ secondary motion
    def drag(self, dst, group, comp, sources, freq, zeta, gain, delay=0, clamp=None):
        """dst[group][comp] += gain * (spring(p) - p), p = sum(w * src); clamp = (lo, hi) on the result."""
        self.drags.append(dict(dst=dst, group=group, comp=comp, sources=sources, freq=freq,
                               zeta=zeta, gain=gain, delay=delay, clamp=clamp))

    def plant(self, side, f, w=None, off=None, i="ease"):
        """Foot planting track: w = plant weight 0..1, off = (dx, dy, dz) target offset."""
        self.plants[side] = True
        if w is not None:
            self._add("@plant_" + side, "main", "w", f, (w, w, w), i)
        if off is not None:
            self._add("@plant_" + side, "main", "off", f, off, i)

    # ------------------------------------------------------------ data dump (the shape docs/creature.md gives)
    def as_data(self):
        keys, ctrl = {}, {}
        for (bone, layer, group), lst in sorted(self.tracks.items()):
            if group == "ctrl":
                ctrl.setdefault(bone, []).extend(sorted(lst))
                continue
            name = bone if layer == "main" else "%s@%s" % (bone, layer)
            for f, val, i in lst:
                keys.setdefault(name, []).append((int(f), {group: val}, i))
        return {"name": self.name, "frames": self.N, "loop": self.loop, "keys": keys, "ctrl": ctrl}


# ---------------------------------------------------------------- evaluation
def _w(t, kind):
    if kind == "linear":
        return t
    if kind == "ease":
        return t * t * (3.0 - 2.0 * t)
    if kind == "in":
        return t * t
    if kind == "out":
        return 1.0 - (1.0 - t) ** 2
    if kind == "snap":
        return 1.0 - (1.0 - t) ** 3
    if kind == "const":
        return 0.0
    raise ValueError(kind)


def eval_component(keys, N, loop, default, force_const=False):
    """keys: list of (frame, value, interp) for one scalar channel."""
    out = np.full(N + 1, default, dtype=float)
    if not keys:
        return out
    keys = sorted(keys, key=lambda k: k[0])
    # last key at a frame wins
    dedup = {}
    for f, v, i in keys:
        dedup[f] = (f, v, i)
    keys = [dedup[f] for f in sorted(dedup)]
    if force_const:
        keys = [(f, v, "const") for f, v, _ in keys]
    if loop:
        if keys[-1][0] == N:
            if keys[0][0] == 0:
                assert abs(keys[-1][1] - keys[0][1]) < 1e-9, "loop key N must equal key 0"
            else:
                keys = [(0.0, keys[-1][1], keys[-1][2])] + keys
            keys = keys[:-1]
        base = list(keys)
        keys = [(f - N, v, i) for f, v, i in base] + base + [(f + N, v, i) for f, v, i in base]
    fs = np.array([k[0] for k in keys])
    vs = np.array([k[1] for k in keys])
    for f in range(N + 1):
        if f <= fs[0]:
            out[f] = vs[0]
            continue
        if f >= fs[-1]:
            out[f] = vs[-1]
            continue
        j = int(np.searchsorted(fs, f, side="right")) - 1
        fa, fb = fs[j], fs[j + 1]
        va, vb = vs[j], vs[j + 1]
        kind = keys[j][2]
        t = (f - fa) / (fb - fa)
        if kind == "smooth":
            # Catmull-Rom tangents (zero at one-shot ends)
            def tang(idx):
                if idx <= 0 or idx >= len(fs) - 1:
                    return 0.0
                return (vs[idx + 1] - vs[idx - 1]) / (fs[idx + 1] - fs[idx - 1])
            ma, mb = tang(j) * (fb - fa), tang(j + 1) * (fb - fa)
            t2, t3 = t * t, t * t * t
            out[f] = ((2 * t3 - 3 * t2 + 1) * va + (t3 - 2 * t2 + t) * ma
                      + (-2 * t3 + 3 * t2) * vb + (t3 - t2) * mb)
        else:
            out[f] = va + (vb - va) * _w(t, kind)
    return out


def _group_arrays(clip):
    """Combine layers: returns {(bone, group): (N+1, 3) array}."""
    N, loop = clip.N, clip.loop
    acc = {}
    for (bone, layer, group), keys in clip.tracks.items():
        d = GROUP_DEFAULT[group]
        arr = np.zeros((N + 1, 3))
        for c in range(3):
            comp = [(f, v[c], i) for f, v, i in keys if v[c] is not None]
            force = group == "ctrl" and (bone, c) in clip.spec.ENUM_CHANNELS
            arr[:, c] = eval_component(comp, N, loop, d, force_const=force)
        key = (bone, group)
        if key not in acc:
            acc[key] = arr
        elif group in MULT:
            acc[key] = acc[key] * arr
        else:
            acc[key] = acc[key] + arr
    return acc


def _get(acc, N, bone, group):
    return acc.get((bone, group), np.full((N + 1, 3), GROUP_DEFAULT[group]))


def _spring(p, freq, zeta, loop, delay=0, fps=30):
    n = len(p)
    if delay:
        if loop:
            idx = (np.arange(n) - delay) % (n - 1)
            p = p[idx]
        else:
            p = np.concatenate([np.full(delay, p[0]), p[:-delay]])
    w = 2 * math.pi * freq
    dt = 1.0 / fps
    sub = 8
    h = dt / sub
    cycles = 4 if loop else 1
    phi, vel = p[0], 0.0
    out = np.zeros(n)
    for cyc in range(cycles):
        for f in range(n):
            target_a = p[f]
            target_b = p[min(f + 1, n - 1)] if not loop else p[(f + 1) % (n - 1)]
            if cyc == cycles - 1:
                out[f] = phi
            for s in range(sub):
                tgt = target_a + (target_b - target_a) * (s / sub)
                acc = w * w * (tgt - phi) - 2 * zeta * w * vel
                vel += acc * h
                phi += vel * h
        if loop:
            pass
    lag = out - p
    if loop:
        # enforce exact periodicity
        err = lag[-1] - lag[0]
        lag = lag - err * np.arange(n) / (n - 1)
    return lag


def apply_drags(clip, acc):
    N = clip.N
    for d in clip.drags:
        p = np.zeros(N + 1)
        for bone, group, comp, wgt in d["sources"]:
            p += wgt * _get(acc, N, bone, group)[:, comp]
        lag = _spring(p, d["freq"], d["zeta"], clip.loop, d["delay"], clip.spec.FPS)
        key = (d["dst"], d["group"])
        arr = _get(acc, N, d["dst"], d["group"]).copy()
        arr[:, d["comp"]] += d["gain"] * lag
        if d["clamp"] is not None:
            arr[:, d["comp"]] = np.clip(arr[:, d["comp"]], d["clamp"][0], d["clamp"][1])
        acc[key] = arr


# ---------------------------------------------------------------- local conversion
class RigInfo:
    def __init__(self, rig):
        self.B = {}
        self.rest = {}
        self.rest_rel = {}
        self.parent = {}
        for b in rig.data.bones:
            self.B[b.name] = b.matrix_local.to_3x3()
            self.rest[b.name] = b.matrix_local.copy()
            self.parent[b.name] = b.parent.name if b.parent else None
            self.rest_rel[b.name] = (b.parent.matrix_local.inverted() @ b.matrix_local) if b.parent \
                else b.matrix_local.copy()


def world_rot_matrix(rdeg):
    rx, ry, rz = (math.radians(a) for a in rdeg)
    return (Matrix.Rotation(rz, 3, "Z") @ Matrix.Rotation(ry, 3, "Y") @ Matrix.Rotation(rx, 3, "X"))


def to_local(info, bone, loc_w, rot_w, scale_w, lscale, lrot):
    B = info.B[bone]
    Bt = B.transposed()
    loc = Bt @ Vector(loc_w)
    R = Bt @ world_rot_matrix(rot_w) @ B
    if any(abs(a) > 1e-9 for a in lrot):
        R = R @ Euler([math.radians(a) for a in lrot], "XYZ").to_matrix()
    # scale: project world-aligned scale onto the local axes (exact for axis-aligned bones)
    sc = []
    for i in range(3):
        col = B.col[i]
        sc.append(sum((col[j] ** 2) * scale_w[j] for j in range(3)) * lscale[i])
    return loc, R.to_quaternion(), Vector(sc)


def ctrl_delta_to_loc(rest_rel_matrix, g):
    """glTF local-translation delta (parent axes) -> Blender pose-local location.

    The glTF exporter writes a child joint's local matrix as parent_rest^-1 @ rest @ basis,
    so a basis translation L moves the glTF translation by R_rel @ L, R_rel = rest_rel rotation.
    """
    return rest_rel_matrix.to_3x3().inverted() @ Vector(g)


def basis_matrix(loc, quat, scale):
    return Matrix.LocRotScale(Vector(loc), quat, Vector(scale))


def evaluate(clip, info):
    """Returns {bone: dict(loc=(N+1,3), quat=list[Quaternion], scale=(N+1,3))} in pose-local space."""
    N = clip.N
    acc = _group_arrays(clip)
    apply_drags(clip, acc)
    S = clip.spec
    out = {}
    for bone in S.BONE_NAMES:
        lw = _get(acc, N, bone, "loc")
        rw = _get(acc, N, bone, "rot")
        sw = _get(acc, N, bone, "scale")
        ls = _get(acc, N, bone, "lscale")
        lr = _get(acc, N, bone, "lrot")
        cg = _get(acc, N, bone, "ctrl")
        locs, quats, scales = [], [], []
        for f in range(N + 1):
            if bone in S.CTRL_BONES:
                loc = ctrl_delta_to_loc(info.rest_rel[bone], cg[f])  # same path as set_ctrl
                q = Euler([math.radians(a) for a in lr[f]], "XYZ").to_quaternion()
                sc = Vector(ls[f])
            else:
                loc, q, sc = to_local(info, bone, lw[f], rw[f], sw[f], ls[f], lr[f])
            locs.append(loc)
            quats.append(q)
            scales.append(sc)
        out[bone] = {"loc": locs, "quat": quats, "scale": scales}
    for side in clip.plants:
        _apply_plant(clip, info, acc, out, side)
    if LOOP in S.BONE_NAMES:
        _face_lock(clip, info, acc, out)
    return out


LOOP = "antenna_loop"
WORLD_Y = Vector((0.0, 1.0, 0.0))


def loop_axis_local(info):
    """Torus axis of the antenna loop (world Y at rest) in the antenna_loop bone frame."""
    return info.B[LOOP].transposed() @ WORLD_Y


def _rot_q(m):
    return m.to_3x3().normalized().to_quaternion()


def _face_lock(clip, info, acc, out):
    """The antenna loop always shows its "o" to the viewer (art-direction rule).

    Whatever the stem, crown and body do out of the screen plane, the loop is counter-rotated so its
    torus axis returns to the creature's view axis (Y), turned only by the loop's own authored yaw
    (think_loop spins it a little). In-plane roll and the stem's own bend are kept.
    """
    N = clip.N
    turn = _get(acc, N, LOOP, "rot")[:, 2]
    a_loc = loop_axis_local(info)
    d = out[LOOP]
    for f in range(N + 1):
        cache = {}
        W = _rot_q(_pose_mats(info, out, "antenna_04", f, cache) @ info.rest_rel[LOOP])
        q = d["quat"][f]
        a = (W @ q) @ a_loc
        t = Matrix.Rotation(math.radians(turn[f]), 3, "Z") @ WORLD_Y
        corr = a.rotation_difference(t)
        d["quat"][f] = W.inverted() @ corr @ W @ q


def loop_facing(info, out, N):
    """Per-frame |torus axis . Y| of the antenna loop from the evaluated clip (1 = full "o")."""
    a_loc = loop_axis_local(info)
    vals = []
    for f in range(N + 1):
        m = _pose_mats(info, out, LOOP, f, {})
        a = (m.to_3x3().normalized() @ a_loc).normalized()
        vals.append(abs(a.dot(WORLD_Y)))
    return np.array(vals)


def _pose_mats(info, out, bone, f, cache):
    key = (bone, f)
    if key in cache:
        return cache[key]
    d = out[bone]
    basis = basis_matrix(d["loc"][f], d["quat"][f], d["scale"][f])
    par = info.parent[bone]
    m = info.rest_rel[bone] @ basis
    if par is not None:
        m = _pose_mats(info, out, par, f, cache) @ m
    cache[key] = m
    return m


def _apply_plant(clip, info, acc, out, side):
    N = clip.N
    leg = "leg_" + side
    w = _get(acc, N, "@plant_" + side, "w")[:, 0]
    off = _get(acc, N, "@plant_" + side, "off")
    rest = info.rest[leg]
    for f in range(N + 1):
        if w[f] <= 1e-6:
            continue
        cache = {}
        parent_m = _pose_mats(info, out, "cog", f, cache)
        target = rest.translation + Vector(off[f])
        desired = Matrix.Translation(target) @ rest.to_3x3().to_4x4()
        basis = (parent_m @ info.rest_rel[leg]).inverted() @ desired
        loc, q, sc = basis.decompose()
        d = out[leg]
        a = float(min(1.0, w[f]))
        d["loc"][f] = d["loc"][f].lerp(loc, a)
        d["quat"][f] = d["quat"][f].slerp(q, a)
        d["scale"][f] = d["scale"][f].lerp(sc, a)


# ---------------------------------------------------------------- writer
def _fcurves(act, slot):
    try:
        return act.layers[0].strips[0].channelbag(slot).fcurves
    except Exception:
        return act.fcurves


def write_action(bpy, rig, clip, info):
    S = clip.spec
    data = evaluate(clip, info)
    act = bpy.data.actions.new(clip.name)
    act.use_fake_user = True
    ad = rig.animation_data or rig.animation_data_create()
    ad.action = act
    N = clip.N
    frames = np.arange(N + 1, dtype=float)
    enum_paths = set()
    for bone in S.BONE_NAMES:
        d = data[bone]
        prev = None
        eul = []
        for q in d["quat"]:
            e = q.to_euler("XYZ", prev) if prev is not None else q.to_euler("XYZ")
            eul.append(e)
            prev = e
        chans = {
            "location": np.array([tuple(v) for v in d["loc"]]),
            "rotation_euler": np.array([tuple(e) for e in eul]),
            "scale": np.array([tuple(v) for v in d["scale"]]),
        }
        if clip.loop:
            # periodic: key N is key 0 exactly (euler continuity can drift by 2 pi)
            for k in chans:
                chans[k][-1] = chans[k][0]
        if clip.hold_last:
            # docs/creature.md: the last key is repeated for 1 frame (springs included)
            for k in chans:
                chans[k][-1] = chans[k][-2]
            d["loc"][-1], d["quat"][-1], d["scale"][-1] = d["loc"][-2], d["quat"][-2], d["scale"][-2]
        for prop, arr in chans.items():
            for c in range(3):
                path = 'pose.bones["%s"].%s' % (bone, prop)
                fc = act.fcurve_ensure_for_datablock(rig, path, index=c, group_name=bone)
                fc.keyframe_points.add(N + 1)
                co = np.empty(2 * (N + 1))
                co[0::2] = frames
                co[1::2] = arr[:, c]
                fc.keyframe_points.foreach_set("co", co)
                const = prop == "location" and (bone, c) in S.ENUM_CHANNELS
                interp = 0 if const else 1  # CONSTANT / LINEAR
                fc.keyframe_points.foreach_set("interpolation", [interp] * (N + 1))
                fc.update()
                if const:
                    enum_paths.add((path, c))
    if ad.action_slot is None and len(act.slots):
        ad.action_slot = act.slots[0]
    n_fc = len(_fcurves(act, ad.action_slot))
    assert n_fc == len(S.BONE_NAMES) * 9, "%s: %d fcurves, expected %d" % (clip.name, n_fc, len(S.BONE_NAMES) * 9)
    # NLA (docs/creature.md)
    track = ad.nla_tracks.new()
    track.name = clip.name
    strip = track.strips.new(clip.name, 0, act)
    strip.action_frame_start = 0
    strip.action_frame_end = N
    track.mute = True
    ad.action = None
    return act, data
