"""Caillou's own play file, `caillou.play.json` (docs/creature.md, "Own play"; docs/caillou.md, "Its play"): for
each toy its beats, each one of its clips (caillou_clips_toys.py), and their cues, read from the clips (`c.cues`)
and placed by evaluating the built rig: each cue's `at_m` is where the toy's centre is at that frame, in creature
space (glTF axes: Blender (x, y, z) as (x, z, -y)), and a pebble taken into a mitten keeps the offset it had
from the palm when it was taken, so it is never pulled out of its place on the floor.
"""

import json

import bpy
from mathutils import Vector

import caillou_clips_toys as T

# per toy: the notice, how it stands to it, its acts (name, clip, weight, repeat, needs), its rounds, the
# finish and the give up
BOOK = {
    "pebble": {
        "notice": ("sees a little stone like itself, a shy wave", "pebble_notice"),
        "approach": {"stand_m": T.STAND, "face": "toward"},
        "acts": [
            ("a shy poke", "pebble_poke", 2.0, [1, 1], "free"),
            ("a careful roll", "pebble_roll", 2.0, [1, 1], "free"),
            ("polished", "pebble_polish", 1.5, [1, 1], "free"),
            ("a cuddle", "pebble_cuddle", 1.5, [1, 1], "free"),
        ],
        "rounds": [3, 4],
        "finish": ("a contented sigh, a wave to it", "pebble_bye"),
        "give_up": ("a sigh, a scuff of its foot", "toy_sigh"),
    },
    "crystals": {
        "notice": ("its crystals spring open, a hop of joy", "shards_notice"),
        "approach": {"stand_m": T.SLATE, "face": "toward"},
        "acts": [
            ("a shy nibble", "shard_nibble", 2.0, [1, 1], "any"),
            ("held up to the light", "shard_light", 2.0, [1, 1], "any"),
            ("a secret crunch", "shard_secret", 1.0, [1, 1], "any"),
        ],
        "rounds": [3, 3],
        "finish": ("a pat of its belly, its geode aglow", "shards_glow"),
        "give_up": ("a sigh, a scuff of its foot", "toy_sigh"),
    },
}


def gltf(v):
    return [v[0], v[2], -v[1]]


def _r(v):
    return [round(float(x), 4) for x in v]


class Probe:
    """The rig posed by a clip at a frame: its sockets' world places."""

    def __init__(self, rig, sockets):
        self.rig, self.sockets = rig, sockets

    def at(self, clip, f, names):
        ad = self.rig.animation_data
        act = bpy.data.actions[clip]
        ad.action = act
        if ad.action_slot is None and len(act.slots):
            ad.action_slot = act.slots[0]
        bpy.context.scene.frame_set(int(f))
        bpy.context.view_layer.update()
        p = Vector((0.0, 0.0, 0.0))
        for n in names:
            p += self.sockets[n].matrix_world.translation
        return p / len(names)


def _cues(clip, probe):
    out = []
    hold = None           # (sockets, offset glTF) in effect
    for spec in sorted(clip.cues, key=lambda s: s["frame"]):
        f = spec["frame"]
        cue = {"frame": f}
        if "hold" in spec:
            names = spec["hold"] if isinstance(spec["hold"], list) else [spec["hold"]]
            palm = Vector(gltf(probe.at(clip.name, f, names)))
            if spec.get("offset") == "pebble":
                off = Vector(gltf(T.PEBBLE)) - palm
            elif spec.get("offset") == "shard":
                off = Vector(gltf(T.SHARD_OFF))
            else:
                off = Vector(spec.get("offset", (0.0, 0.0, 0.0)))
            hold = (names, off)
            cue["hold"] = spec["hold"]
            cue["offset_m"] = _r(off)
            if spec.get("spin"):
                cue["spin_rad_s"] = spec["spin"]
            cue["at_m"] = _r(palm + off)
        else:
            if "release" in spec:
                cue["release_m_s"] = list(spec["release"])
            elif spec.get("eat"):
                cue["eat"] = True
            if spec.get("at") == "pebble":
                cue["at_m"] = _r(gltf(T.PEBBLE))
            elif hold is not None:
                names, off = hold
                cue["at_m"] = _r(Vector(gltf(probe.at(clip.name, f, names))) + off)
            if "release" in spec or spec.get("eat"):
                hold = None
        out.append(cue)
    return out


def _beat(name, clip_name, clips, probe):
    clip = clips[clip_name]
    beat = {"name": name, "clip": clip_name}
    cues = _cues(clip, probe) if getattr(clip, "cues", None) else []
    if cues:
        beat["cues"] = cues
    return beat


def write(path, rig, sockets, clips):
    clips = {c.name: c for c in clips}
    probe = Probe(rig, sockets)
    toys = {}
    for toy, book in BOOK.items():
        acts = []
        for name, clip, weight, repeat, needs in book["acts"]:
            act = _beat(name, clip, clips, probe)
            act.update({"weight": weight, "repeat": repeat, "needs": needs})
            acts.append(act)
        toys[toy] = {
            "notice": _beat(*book["notice"], clips, probe),
            "approach": book["approach"],
            "acts": acts,
            "rounds": book["rounds"],
            "finish": _beat(*book["finish"], clips, probe),
            "give_up": _beat(*book["give_up"], clips, probe),
        }
    rig.animation_data.action = None
    bpy.context.scene.frame_set(0)
    doc = {"about": "Caillou's own play with its pebble and its crystal shards (docs/caillou.md, Its play), "
                    "written by tools/blender/build_caillou.py",
           "toys": toys}
    with open(path, "w") as fh:
        json.dump(doc, fh, indent=1, ensure_ascii=False)
        fh.write("\n")
    return path
