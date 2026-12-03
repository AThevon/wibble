"""Tiggy's own play with its toys (docs/tiggy.md, "Its play"; docs/creature.md, "Own play"): its own clips with
its ball of yarn and its feather, and the play file the runtime reads them by (tiggy.play.json).

A cub plays like a kitten: the yarn is prey to ambush, to bat paw to paw, to wrestle on its back and kick with its
hind paws; the feather is a bird to chatter at, to leap and clap out of the air, to swat at in a flurry, and a
sneeze waiting to happen. Each act is authored with its toy: the `toy` bone (socket_toy) carries the toy's whole
path through the clip, baked once the body is final (after the floor keeper) from where its paws, its head, its
nose or its mouth are, so wherever it touches the toy the toy is truly there: on a paw's pad, between both paws,
between its paws and its hind feet, on its head, balanced on its nose, in its teeth. Between touches the toy flies
(an arc) or, a feather, flutters down swaying side to side.

Every act starts with the toy on the floor where the approach leaves it (S.TOY_REST: TOY_STAND from its middle,
the way it faces); a yarn act ends with the yarn sent rolling off (it goes after it again), a feather act with
the feather back down where it was, so the next one (and the finish, its trophy) picks it up there.
Blender space: X toward the toy (the way it faces), -Y toward the viewer, Z up.
"""

import json
import math

from mathutils import Vector

import creature_anim as CA
import tiggy_spec as S
from tiggy_clips import (COG_Z, WOBBLY, sit, to_body, CLOSED, FLAT, HAPPY, LASH, O, OPEN, OPEN_SMILE, POUT, PROUD, PUFFED, RELAXED, ROAR, SMILE,
                         SWISH, WIDE, arm_to, blink, decay, ear_flick, ears, floor_z, follow, fx, gaze, hands_on_hips,
                         head, hop, keen, leg, lids, mood, mouth, osc, own_clip, plant_both, puff, rest_face,
                         shoulder, smug, squash, squash_track, stand, tail_mood, tail_swish, whiskers)
from tiggy_clips import body as _body
from tiggy_clips_own import _tail_whip, _turned_feet

R = S.TOY_R
T0 = Vector(S.TOY_REST)
PAW_R = 0.054                # the paw's radius, about: a paw touches the toy at R + PAW_R between centres
TOUCH_TOL = 0.03             # how much farther apart on screen a touch may be (the fur is soft)
TOUCH_BEHIND = 0.05          # how far behind the toy a touching paw may be (never round its back)


# ================================================================ the toy's path
class Toy:
    """Where the toy is through a clip: fixed points, spans where it rides a part of Tiggy, and the way it goes
    from one to the next (an arc, a flutter, eased); the cues of the play file on the clip's frames."""

    def __init__(self, look):
        self.look = look
        self.keys = []       # (frame, world point)
        self.ons = []        # (f0, f1, parts, world offset)
        self.ways = {}       # frame a span starts -> ("arc", h) | ("flutter", sway, waves) | ("ease",)
        self.cues = []       # (frame, cue dict)
        self.touches = []    # (frame, part): the part touches the toy there (checked)
        self.path = None     # baked: the toy's centre each frame (Blender world)
        self.held = []       # frames the runtime holds it (drawn at the socket)

    def at(self, f, p):
        self.keys.append((f, Vector(p)))

    def on(self, f0, f1, *parts, off=(0.0, 0.0, 0.0)):
        self.ons.append((f0, f1, parts, Vector(off)))

    def arc(self, f, h=0.0):
        self.ways[f] = ("arc", h)

    def flutter(self, f, sway=0.08, waves=1.5):
        self.ways[f] = ("flutter", sway, waves)

    def ease(self, f):
        self.ways[f] = ("ease",)

    def touch(self, f, part):
        self.touches.append((f, part))

    def hold(self, f, spin=0.0):
        self.cues.append((f, {"hold": "socket_toy", "spin_rad_s": spin}))

    def release(self, f, v=(0.0, 0.0)):
        self.cues.append((f, {"release_m_s": [round(v[0], 3), round(v[1], 3)]}))


def _xf(info, out, bone, f, cache):
    return CA._pose_mats(info, out, bone, f, cache) @ info.rest[bone].inverted()


PAW_C = {"L": Vector(S._arm_point(1.0, S.HAND_C)), "R": Vector(S._arm_point(-1.0, S.HAND_C))}
FOOT_TOP = {"L": Vector((S.FOOT_C[0], S.FOOT_C[1], S.FOOT_C[2] + 0.02)),
            "R": Vector((-S.FOOT_C[0], S.FOOT_C[1], S.FOOT_C[2] + 0.02))}
# on the crown: the top of the head between its ears, the bridge of its nose, its teeth (a feather sits about
# 0.03 m under its centre, the yarn R)
CROWN_PTS = {
    "head": Vector((0.0, -0.03, S.HEAD_TOP + R - 0.016)),
    "nose": Vector((S.NOSE_C[0], S.NOSE_C[1] + 0.012, S.NOSE_C[2] + 0.050)),
    "mouth": Vector((0.0, S.SOCKETS[0][2][1] - 0.022, S.SOCKETS[0][2][2] + 0.022)),
}


def part_point(info, out, part, f, cache):
    if part in ("L", "R"):
        return _xf(info, out, "hand_" + part, f, cache) @ PAW_C[part]
    if part in ("footL", "footR"):
        s = part[-1]
        return _xf(info, out, "foot_" + s, f, cache) @ FOOT_TOP[s]
    return _xf(info, out, "crown", f, cache) @ CROWN_PTS[part]


def bake(c, info):
    """The toy's path through clip `c` (its body final), keyed on the toy bone every frame."""
    t = c.toy
    out = CA.evaluate(c, info)
    N = c.N
    known = {}
    for f, p in t.keys:
        known[f] = p.copy()
    for f0, f1, parts, off in t.ons:
        for f in range(f0, f1 + 1):
            cache = {}
            pts = [part_point(info, out, p, f, cache) for p in parts]
            known[f] = sum(pts, Vector()) / len(pts) + off
    fs = sorted(known)
    path = [None] * (N + 1)
    for f in range(N + 1):
        if f in known:
            path[f] = known[f]
            continue
        before = [k for k in fs if k < f]
        after = [k for k in fs if k > f]
        if not before or not after:
            path[f] = known[before[-1] if before else after[0]].copy()
            continue
        a, b = before[-1], after[0]
        p0, p1 = known[a], known[b]
        u = (f - a) / float(b - a)
        way = t.ways.get(a, ("arc", 0.0))
        if way[0] == "arc":
            p = p0.lerp(p1, u) + Vector((0.0, 0.0, 4.0 * way[1] * u * (1.0 - u)))
            # depth hardly shows (an orthographic camera): it comes forward early, goes back late, clear of the body
            uy = 1.0 - (1.0 - u) ** 2 if p1.y < p0.y else u * u
            p.y = p0.y + (p1.y - p0.y) * uy
        elif way[0] == "ease":
            p = p0.lerp(p1, 1.0 - (1.0 - u) ** 2)
        else:   # a feather floating down: it sways side to side, slows at each end of a swing, tips into it
            sway, waves = way[1], way[2]
            env = math.sin(math.pi * u)
            s = math.sin(2.0 * math.pi * waves * u)
            down = u + 0.12 * math.sin(4.0 * math.pi * waves * u) * env
            p = p0.lerp(p1, u)
            p.z = p0.z + (p1.z - p0.z) * down
            p.x += sway * s * env
            p.y += 0.3 * sway * math.cos(2.0 * math.pi * waves * u) * env
        path[f] = p
    for f in range(N + 1):
        hop_ = _xf(info, out, "root", f, {}).translation
        loc = path[f] - T0 - hop_
        c.k("toy", f, loc=tuple(loc), i="linear")
    t.path = path
    # where it touches the toy, it is there as seen (depth hardly shows): no farther than a paw's touch on
    # screen, and in front of it or beside it, never reaching round behind it
    bad = []
    for f, part in t.touches:
        p = part_point(info, out, part, f, {})
        d = p - path[f]
        gap = math.hypot(d.x, d.z) - (R + PAW_R)
        if gap > TOUCH_TOL or d.y > TOUCH_BEHIND:
            bad.append("%s f%d %s: %.3f m off the toy, %.3f m behind it" % (c.name, f, part, gap, d.y))
    # the frames the runtime holds it: from a hold to the next let go
    held, on = [], False
    marks = sorted(t.cues, key=lambda q: q[0])
    for f in range(N + 1):
        for fq, q in marks:
            if fq == f:
                on = "hold" in q
        if on:
            held.append(f)
    t.held = held
    return bad


def build(keep_on_floor):
    """Its play clips, built twice: the second time each paw aimed at a world point is aimed with the body where
    the floor keeper lifts it (a deep crouch, a pin), so it lands on the toy."""
    clips = []
    for fn in TOYS:
        c = fn()
        keep_on_floor(c, clearance=CLEARANCE.get(c.name, 0.003))
        lift = {int(f): v[2] for f, v, _ in c.tracks.get(("cog", "floor", "loc"), [])}
        LIFT[c.name] = lift
        c = fn()
        keep_on_floor(c, clearance=CLEARANCE.get(c.name, 0.003))
        clips.append(c)
    return clips


def even_turns(t, N):
    """The runtime turns a held toy about its up axis as each hold's spin says and keeps the turn from beat to
    beat: the last spinning hold's spin is set so a beat turns it half turns in all (a feather left lying face
    on, as it lay, or seen from behind, never edge on)."""
    marks = sorted(t.cues, key=lambda q: q[0])
    spans = []
    for k, (f, q) in enumerate(marks):
        if "hold" in q:
            end = marks[k + 1][0] if k + 1 < len(marks) else N
            spans.append((q, (end - f) / float(S.FPS)))
    spinning = [(q, d) for q, d in spans if abs(q["spin_rad_s"]) > 1e-6 and d > 0]
    if not spinning:
        return
    q_last, d_last = spinning[-1]
    other = sum(q["spin_rad_s"] * d for q, d in spans if q is not q_last)
    half = math.pi * round((other + q_last["spin_rad_s"] * d_last) / math.pi)
    q_last["spin_rad_s"] = round((half - other) / d_last, 4)


def bake_all(clips, info):
    bad = []
    for c in clips:
        if getattr(c, "toy", None) is not None:
            bad += bake(c, info)
            even_turns(c.toy, c.N)
    return bad


def at_m(p):
    """A Blender point as creature space (glTF: x, z, -y)."""
    return [round(p.x, 4), round(p.z, 4), round(-p.y, 4)]


# ================================================================ helpers
def body(c, f, i="ease", layer="main", **B):
    """The body's pose (tiggy_clips.body), every channel keyed on the main layer (a channel left out would drift
    toward its next key, and the paws aimed with the pose would miss)."""
    if layer == "main":
        B = dict(dict(lean=0.0, tilt=0.0, turn=0.0, x=0.0, y=0.0, z=0.0), **B)
    B.pop("hop", None)
    B.pop("sq", None)
    _body(c, f, i=i, layer=layer, **B)


def from_body(q, lean=0.0, tilt=0.0, turn=0.0, x=0.0, y=0.0, z=0.0, hop=0.0, sq=1.0, side=1.0):
    """A point of the body's rest frame where the body has this pose, in the world: to_body's inverse."""
    H = Vector((0.0, 0.0, COG_Z))
    Rm = CA.world_rot_matrix((lean, side * tilt, side * turn))
    sx = 1.0 / math.sqrt(sq)
    v = Vector(q) - H
    v = Vector((v.x * sx, v.y * sx, v.z * sq))
    return Rm @ v + H + Vector((side * x, y, z + hop))


REACH = (0.095, 0.205)       # a paw's centre from its shoulder: the little arm squashed to stretched (arm_to)
SLIDE_MAX = 0.14             # how far a shoulder may slide round the body toward a reach


LIFT = {}   # clip -> frame -> how far the floor keeper lifted the body there (the first build's)
# a clip whose legs roll over the floor (on its back and up again) kept a little higher off it
CLEARANCE = {}


def paw(c, side, f, world, B=None, curl=-30.0, bend=-15.0, root=None, i="ease"):
    """The paw's centre to a point: a world point with the body in pose B (to_body's words), else a point of the
    body's rest frame; given as seen for either paw. The shoulder slides round the body toward a point out of
    the little arm's reach (as far as SLIDE_MAX), away from one too close."""
    sg = 1.0 if side == "L" else -1.0
    p = Vector((sg * world[0], world[1], world[2]))
    if B is not None:
        # aimed with the body where the floor keeper will have lifted it
        B = dict(B, z=B.get("z", 0.0) + LIFT.get(c.name, {}).get(int(f), 0.0))
    q = Vector(to_body(tuple(p), side=sg, **B)) if B is not None else p
    r = Vector(root if root is not None else shoulder(0.04, 0.0, 0.0))
    d = q - r
    lo, hi = REACH
    if d.length > hi:
        r = r + d.normalized() * min(SLIDE_MAX, d.length - hi)
    elif d.length < lo:
        r = r - d.normalized() * min(SLIDE_MAX, lo - d.length)
    arm_to(c, side, f, tuple(q), root=tuple(r), bend=bend, curl=curl, i=i)


def low(**B):
    """A body pose as low as it goes: its lowest point just over the floor (where the floor keeper would lift
    it anyway), so the paws aimed with it land where they are aimed."""
    B["z"] = floor_z(B.get("lean", 0.0), B.get("tilt", 0.0), B.get("turn", 0.0)) + 0.004
    return B


def stance(c, f, turn=0.0, i="ease"):
    """Both feet planted, turned with the body `turn` degrees on the spot."""
    feet = _turned_feet(turn)
    c.plant("L", f, w=1.0, off=feet[0], i=i)
    c.plant("R", f, w=1.0, off=feet[1], i=i)


def start(c):
    """A play clip starts standing at rest, as the walk to the toy leaves it."""
    rest_face(c)
    stand(c)
    tail_mood(c, 0, "rest")
    c.k("cog", 0, rot=(0, 0, 0), loc=(0, 0, 0), layer="wiggle")
    c.k("crown", 0, rot=(0, 0, 0), layer="bob")


def finish_rest(c, f, i="ease"):
    """Back at rest by frame f (the walk after it picks up from there)."""
    body(c, f, lean=0.0, tilt=0.0, turn=0.0, x=0.0, y=0.0, z=0.0, i=i)
    head(c, f, down=0.0, tilt=0.0, turn=0.0, i=i)
    for side in ("L", "R"):
        c.k("arm_%s_01" % side, f, rot=(0, 0, 0), loc=(0, 0, 0), lscale=(1, 1, 1), i=i)
        c.k("hand_" + side, f, rot=(0, 0, 0), lscale=(1, 1, 1), i=i)
    stance(c, f, 0.0, i=i)


def track(c, f, p, i="ease"):
    """The eyes on a world point (the toy), seen from its head about 0.5 m up."""
    gx = max(-1.0, min(1.0, p[0] / 0.45))
    gy = max(-1.0, min(1.0, (p[2] - 0.52) / 0.40))
    gaze(c, f, gx, gy, i=i)


# ================================================================ the yarn
def yarn_notice():
    c = own_clip("yarn_notice", 36, False, 1, "S F",
                 "The yarn comes rolling: it freezes, ears snap forward, pupils huge, the head cocks as it tracks it "
                 "in; the rear gives two quick wiggles, the tail tip lashes, and a hop of excitement (mrrp)")
    start(c)
    body(c, 3, z=-0.03, lean=6.0, turn=18.0, i="snap")
    stance(c, 3, 18.0)
    squash_track(c, [(0, 1.0, "ease"), (3, 0.93, "snap"), (14, 0.92, "ease"), (18, 0.9, "in"), (21, 1.08, "out"),
                     (25, 0.95, "ease"), (30, 1.0, "ease"), (36, 1.0, "ease")])
    head(c, 3, down=8.0, tilt=14.0, turn=16.0, i="snap")
    head(c, 9, down=10.0, tilt=-10.0, turn=22.0)
    head(c, 15, down=12.0, tilt=12.0, turn=18.0)
    head(c, 30, down=4.0, tilt=0.0, turn=10.0)
    for f, x in ((3, 0.9), (9, 0.7), (15, 0.6)):
        gaze(c, f, x, -0.45, pupil=1.65, i="snap" if f == 3 else "ease")
    gaze(c, 30, 0.5, -0.3, pupil=1.3)
    lids(c, 3, shape=WIDE, up=0.0, low=0.0, brow=-4.0, i="const")
    lids(c, 26, shape=OPEN, up=0.1, low=0.1, brow=-6.0, i="const")
    ears(c, 3, "perk", k=1.3, i="snap")
    ears(c, 30, "perk", k=0.8)
    mouth(c, 3, shape=FLAT, open_=0.0, width=-0.2, i="const")
    mouth(c, 20, shape=O, open_=0.45, i="const")
    mouth(c, 26, shape=OPEN_SMILE, open_=0.25, width=0.4, i="const")
    whiskers(c, 3, up=8.0, fwd=14.0, i="snap")
    whiskers(c, 34, up=0.0, fwd=0.0)
    # two quick wiggles of the rear, then the hop
    osc(c, "cog", "rot", 2, 8.0, 5, f0=6, f1=16, layer="wiggle")
    c.k("cog", 17, rot=(0, 0, 0), layer="wiggle")
    hop(c, 0, 0.0)
    hop(c, 18, 0.0, i="out")
    hop(c, 22, 0.055, i="in")
    hop(c, 26, 0.0)
    plant_both(c, 18, w=1.0)
    plant_both(c, 19, w=0.0)
    plant_both(c, 25, w=0.0)
    plant_both(c, 26, w=1.0)
    stance(c, 26, 10.0)
    body(c, 26, z=0.0, lean=0.0, turn=10.0)
    body(c, 36, z=0.0, lean=0.0, turn=0.0)
    stance(c, 36, 0.0)
    head(c, 36, down=0.0, tilt=0.0, turn=0.0)
    tail_mood(c, 3, "question", i="snap")
    tail_mood(c, 22, "proud")
    _tail_whip(c, 0.8, 6)
    fx(c, 3, shine=0.7, i="snap")
    fx(c, 34, shine=0.3)
    mood(c, 3, mode=LASH, swish=0.6, i="const")
    mood(c, 26, mode=SWISH, swish=0.6, i="const")
    c.event("jump", 18)
    c.event("land", 26)
    follow(c, tail_gain=1.0, ear_gain=1.0, limb_gain=0.4)
    return c


# the ambush: crouched three quarters toward it, the pin with both paws on top of it
WIG = low(turn=40.0, lean=24.0)
AMBUSH_BACK = 0.05           # the ambush crouches this much farther back than it stood: the pounce crosses to it
PIN = low(turn=40.0, lean=26.0, tilt=14.0, x=0.06)


def yarn_pounce():
    c = own_clip("yarn_pounce", 66, False, 1, "S Q F",
                 "The ambush: it drops into a crouch turned toward the yarn, wiggles its rear, the tail tip "
                 "lashing; the pounce (pounce), both paws come down on top of it and pin it (land); a grin at you "
                 "over it, the rear up and wiggling; then a flick of the near paw sends it rolling off (bat), and "
                 "it springs up to watch it go, ears forward")
    t = c.toy = Toy("yarn")
    start(c)
    T = WIG["turn"]
    # a little hop back first, away from it, landing low: the leap has room to cross
    WB = dict(WIG, x=-AMBUSH_BACK)
    plant_both(c, 1, w=1.0)
    plant_both(c, 2, w=0.0)
    hop(c, 2, 0.0, i="out")
    hop(c, 3, 0.03, i="in")
    hop(c, 5, 0.0)
    tail_mood(c, 1, "crouch")      # the tail tucked in for the hop back: it stays inside its window
    body(c, 5, i="out", **WB)
    back_feet = _turned_feet(T, dx=(-AMBUSH_BACK, -AMBUSH_BACK))
    c.plant("L", 5, w=1.0, off=back_feet[0])
    c.plant("R", 5, w=1.0, off=back_feet[1])
    squash_track(c, [(0, 1.0, "ease"), (5, 0.9, "out"), (19, 0.9, "ease"), (21, 0.88, "in"), (23, 1.12, "out"),
                     (27, 1.08, "ease"), (31, 0.94, "out"), (36, 1.0, "ease"), (66, 1.0, "ease")])
    head(c, 5, down=-26.0, tilt=0.0, turn=-6.0)
    # crouched: both paws on the floor in front of it, the yarn just past them
    crouch = {"L": (0.17 - AMBUSH_BACK, -0.24, 0.055), "R": (0.00 - AMBUSH_BACK, -0.30, 0.055)}
    W2 = dict(low(turn=WIG["turn"], lean=30.0), x=-AMBUSH_BACK)
    for side in ("L", "R"):
        paw(c, side, 5, crouch[side], dict(WB, sq=0.9), curl=-35.0, bend=-25.0)
        paw(c, side, 20, crouch[side], dict(W2, sq=0.88), curl=-35.0, bend=-25.0)
    keen(c, 5, 0.85, -0.45)
    gaze(c, 5, 0.85, -0.45, pupil=1.7)
    lids(c, 5, up=0.2, low=0.22, shape=OPEN, brow=-9.0)
    ears(c, 5, "flat", k=0.45)
    tail_mood(c, 5, "crouch")
    _tail_whip(c, 0.9, 6)
    osc(c, "cog", "rot", 2, 9.0, 6, f0=7, f1=19, layer="wiggle")
    osc(c, "cog", "loc", 0, 0.012, 6, f0=7, f1=19, phase=0.6, layer="wiggle")
    c.k("cog", 20, rot=(0, 0, 0), loc=(0, 0, 0), layer="wiggle")
    # the squeeze and the spring
    body(c, 20, i="in", **W2)
    plant_both(c, 21, w=1.0)
    plant_both(c, 23, w=0.0)
    hop(c, 0, 0.0)
    hop(c, 21, 0.0, i="out")
    hop(c, 26, 0.12, i="in")
    hop(c, 31, 0.0)
    B_air = dict(turn=40.0, lean=10.0, tilt=26.0, x=0.06, z=0.0)
    body(c, 25, i="out", **B_air)
    for side, p in (("L", (0.40, -0.14, 0.36)), ("R", (0.30, -0.24, 0.38))):
        paw(c, side, 26, p, dict(B_air, hop=0.12, sq=1.08), curl=-50.0, bend=-10.0)
    for side in ("L", "R"):
        c.k("leg_" + side, 0, rot=(0, 0, 0), loc=(0, 0, 0))
        c.k("foot_" + side, 0, rot=(0, 0, 0))
        c.k("leg_" + side, 22, rot=(0, 0, 0), loc=(0, 0, 0))
        c.k("foot_" + side, 22, rot=(0, 0, 0))
        leg(c, side, 25, kick=-30.0, lift=0.03, foot_up=-40.0)
        c.k("leg_" + side, 30, rot=(0, 0, 0), loc=(0, 0, 0))
        c.k("foot_" + side, 30, rot=(0, 0, 0))
    # the pin: both paws come down on top of it (the yarn stays put)
    top = {"L": (0.32, -0.10, 0.135), "R": (0.25, -0.17, 0.14)}
    body(c, 31, **PIN)
    body(c, 46, **PIN)
    feet = _turned_feet(PIN["turn"], dx=(0.06, 0.06))
    c.plant("L", 30, w=1.0, off=feet[0])
    c.plant("R", 30, w=1.0, off=feet[1])
    for side in ("L", "R"):
        paw(c, side, 31, top[side], dict(PIN, sq=0.94), curl=-45.0, bend=-20.0, i="snap")
        paw(c, side, 40, top[side], PIN, curl=-45.0, bend=-20.0)
        t.touch(31, side)
        t.touch(40, side)
    head(c, 31, down=14.0, tilt=-6.0, turn=0.0)
    gaze(c, 31, 0.5, -0.8, pupil=1.5, i="snap")
    # rear up wiggling over its catch; the grin at you
    osc(c, "cog", "rot", 1, 5.0, 8, f0=32, f1=40, layer="wiggle", env=decay(32, 10))
    c.k("cog", 41, rot=(0, 0, 0), loc=(0, 0, 0), layer="wiggle")
    head(c, 35, down=-12.0, tilt=6.0, turn=-24.0, i="snap")
    head(c, 40, down=-12.0, tilt=6.0, turn=-22.0)
    gaze(c, 35, -0.2, 0.1, pupil=1.1, i="snap")
    lids(c, 35, shape=OPEN, up=0.4, low=0.12, brow=-10.0, i="const")
    mouth(c, 31, shape=FLAT, open_=0.0, width=-0.2, i="const")
    mouth(c, 35, shape=OPEN_SMILE, open_=0.4, width=0.7, i="const")
    ears(c, 31, "perk", i="snap")
    ears(c, 36, "smug")
    tail_mood(c, 26, "stream")
    tail_mood(c, 31, "puffed", i="snap")
    tail_mood(c, 36, "proud")
    # the flick: the near paw cocks back on its near side and swipes through it: it rolls off
    paw(c, "R", 43, (0.15, -0.27, 0.16), PIN, curl=-60.0, bend=10.0)
    paw(c, "R", 45, (0.205, -0.17, 0.07), PIN, curl=-20.0, bend=-30.0, i="snap")
    paw(c, "R", 48, (0.30, -0.18, 0.10), PIN, curl=-20.0, bend=-30.0)
    t.touch(45, "R")
    paw(c, "L", 44, (0.37, -0.15, 0.19), PIN, curl=-40.0, bend=-10.0)
    t.at(0, T0)
    t.at(46, T0)
    t.release(46, (0.82, 0.0))
    c.event("pounce", 21)
    c.event("land", 31)
    c.event("dust_puff", 31)
    c.event("bat", 46)
    # it springs up to watch it go
    head(c, 46, down=0.0, tilt=0.0, turn=12.0)
    gaze(c, 46, 0.9, -0.45, pupil=1.5, i="snap")
    gaze(c, 58, 1.0, -0.4, pupil=1.4)
    lids(c, 46, shape=WIDE, up=0.0, low=0.0, brow=0.0, i="const")
    mouth(c, 46, shape=O, open_=0.3, i="const")
    mouth(c, 54, shape=OPEN_SMILE, open_=0.2, width=0.5, i="const")
    ears(c, 46, "perk", k=1.2, i="snap")
    U = dict(turn=24.0, lean=4.0, x=0.05, z=0.0)
    body(c, 52, i="out", **U)
    hop(c, 48, 0.0, i="out")
    hop(c, 52, 0.045, i="in")
    hop(c, 56, 0.0)
    for side in ("L", "R"):
        c.plant(side, 48, w=1.0, off=feet[0 if side == "L" else 1])
    plant_both(c, 49, w=0.0)
    plant_both(c, 55, w=0.0)
    plant_both(c, 56, w=1.0)
    stance(c, 56, 16.0)
    paw(c, "L", 53, (0.30, -0.20, 0.22), dict(U, hop=0.045), curl=-20.0, bend=-10.0)
    paw(c, "R", 53, (0.08, -0.27, 0.24), dict(U, hop=0.045), curl=-20.0, bend=-10.0)
    finish_rest(c, 66)
    head(c, 66, down=0.0, tilt=0.0, turn=10.0)
    tail_mood(c, 50, "question")
    tail_swish(c, 52, 66, amp=10.0, period=10)
    fx(c, 5, shine=0.6)
    fx(c, 31, shine=0.8, glint=0.0, i="snap")
    fx(c, 36, glint=0.5, blush=0.35)
    fx(c, 60, glint=0.0, shine=0.3, blush=0.25)
    mood(c, 5, mode=LASH, swish=0.0, i="const")
    mood(c, 36, mode=PROUD, swish=0.4, i="const")
    mood(c, 50, mode=SWISH, swish=0.6, i="const")
    follow(c, tail_gain=1.1, ear_gain=1.0, limb_gain=0.0)
    return c


# paw to paw: up on its toes turned a little toward it, the paws in front of its chest (the body's own frame),
# the yarn riding on top of a paw at each bat
JUG = dict(turn=14.0, lean=-6.0, z=0.02)
JPAW = {"L": (0.17, -0.31, 0.21), "R": (-0.17, -0.31, 0.21)}
ON_PAW = Vector((0.0, -0.01, R + PAW_R - 0.008))


def yarn_bat():
    c = own_clip("yarn_bat", 84, False, 1, "S F",
                 "Paw to paw: it hooks the yarn up off the floor (scoop) and bats it from one paw to the other in "
                 "front of its chest, the head ticking after it, faster and faster; one bat too hard: it pops up "
                 "and lands on its head (bonk). Frozen, eyes rolled up at it, ears squashed; a shake and it tumbles "
                 "off, rolling away; a look at you, chin up: it meant that")
    t = c.toy = Toy("yarn")
    start(c)
    # the scoop: a lean to it, the left paw under its near side, a flick up and in
    SC = low(turn=34.0, lean=20.0)
    body(c, 5, **SC)
    stance(c, 5, SC["turn"])
    head(c, 5, down=18.0, turn=8.0)
    track(c, 2, T0)
    paw(c, "L", 3, (0.20, -0.16, 0.10), SC, curl=-10.0, bend=-35.0)
    paw(c, "L", 6, (0.24, -0.13, 0.045), SC, curl=10.0, bend=-40.0, i="snap")
    paw(c, "R", 6, (0.06, -0.26, 0.20), SC, curl=-20.0, bend=-10.0)
    t.touch(6, "L")
    t.at(0, T0)
    t.at(6, T0)
    t.hold(6, spin=5.0)
    c.event("scoop", 6)
    # up on its toes, the bats: (frame of the hit, paw), quicker each time
    body(c, 11, i="out", **JUG)
    stance(c, 11, JUG["turn"])
    squash_track(c, [(0, 1.0, "ease"), (5, 0.96, "ease"), (11, 1.0, "out"), (50, 1.0, "ease"), (55, 0.92, "snap"),
                     (60, 1.0, "ease"), (68, 0.97, "ease"), (74, 1.02, "out"), (84, 1.0, "ease")])
    hits = [(15, "L"), (23, "R"), (30, "L"), (36, "R"), (41, "L"), (45, "R")]
    t.arc(6, 0.03)
    for k, (f, side) in enumerate(hits):
        p = Vector(JPAW[side])
        cocked = p - Vector((0.0, 0.0, 0.06))
        # the paw cocks low, snaps up into it, follows through; the toy rides it for two frames
        paw(c, side, f - 3, cocked, curl=-10.0, bend=-20.0)
        paw(c, side, f, p, curl=-30.0, bend=-10.0, i="snap")
        paw(c, side, f + 2, p + Vector((0.0, 0.0, 0.03)), curl=-35.0, bend=-5.0)
        paw(c, side, f + 5, cocked + Vector((0.0, 0.0, 0.02)), curl=-15.0, bend=-15.0)
        t.on(f, f + 1, side, off=ON_PAW)
        t.touch(f, side)
        if k + 1 < len(hits):
            t.arc(f + 1, 0.065 - 0.006 * k)
        track(c, f - 2, (p.x * 1.2 + 0.03, -0.3, 0.44), i="snap")
        head(c, f, down=-2.0, tilt=10.0 if side == "L" else -10.0, turn=10.0 if side == "L" else -10.0, layer="bob")
    # the bat too hard: it flies up over its head and comes down on it
    paw(c, "L", 49, Vector(JPAW["L"]) + Vector((0.0, 0.0, 0.06)), curl=-30.0, bend=0.0)
    t.arc(46, 0.32)
    t.on(55, 64, "head", off=(0.0, -0.13, 0.02))
    t.hold(55, spin=0.0)
    c.event("bonk", 55)
    gaze(c, 48, 0.1, 0.9, pupil=1.4)
    head(c, 48, down=-22.0, tilt=0.0, turn=0.0, layer="bob")
    # the bonk: squashed, frozen, eyes rolled up at it, ears squashed out flat
    head(c, 55, down=4.0, tilt=0.0, turn=0.0, i="snap", layer="bob")
    head(c, 62, down=0.0, tilt=0.0, turn=0.0, layer="bob")
    gaze(c, 55, 0.0, 1.0, pupil=0.8, i="snap")
    lids(c, 55, shape=WIDE, up=0.0, low=0.15, brow=8.0, i="const")
    mouth(c, 55, shape=FLAT, open_=0.0, width=-0.5, i="const")
    ears(c, 54, "flat", k=0.9, i="snap")
    for side, sg in (("L", 1.0), ("R", -1.0)):
        paw(c, side, 56, (sg * 0.29, -0.20, 0.22), curl=-10.0, bend=10.0)
    body(c, 55, turn=8.0, lean=-2.0, z=-0.01, i="snap")
    stance(c, 55, 8.0)
    blink(c, 59, base=0.0, dur=4)
    # a shake: it tumbles off its head to the floor, rolling away
    osc(c, "crown", "rot", 1, 16.0, 4, f0=64, f1=72, layer="shake", env=decay(64, 10))
    c.k("crown", 0, rot=(0, 0, 0), layer="shake")
    c.k("crown", 73, rot=(0, 0, 0), layer="shake")
    ears(c, 64, "up")
    # off the front of its head and down in front of its face and chest, clear of them
    t.arc(64, 0.06)
    t.at(68, (0.30, -0.34, 0.42))
    t.arc(68, 0.0)
    t.at(72, T0 + Vector((0.06, 0.0, 0.0)))
    t.release(72, (0.42, 0.0))
    c.event("shake", 64)
    gaze(c, 66, 0.9, -0.5, i="snap")
    # chin up at you: it meant that
    smug(c, 74, side_glance=0.0)
    head(c, 74, down=-12.0, tilt=8.0, turn=-6.0)
    hands_on_hips(c, 74)
    body(c, 74, turn=0.0, lean=-4.0, z=0.0)
    stance(c, 74, 0.0)
    finish_rest(c, 84)
    head(c, 84, down=-6.0, tilt=4.0, turn=0.0)
    tail_mood(c, 11, "happy")
    tail_mood(c, 55, "puffed", i="snap")
    tail_mood(c, 66, "question")
    tail_mood(c, 76, "proud")
    tail_swish(c, 12, 48, amp=12.0, period=8)
    lids(c, 11, shape=OPEN, up=0.0, low=0.1, brow=-4.0, i="const")
    mouth(c, 11, shape=OPEN_SMILE, open_=0.3, width=0.5, i="const")
    fx(c, 11, shine=0.4, blush=0.3)
    fx(c, 55, shine=0.0, blush=0.55, i="snap")
    fx(c, 76, glint=0.6, blush=0.3)
    fx(c, 84, glint=0.0, blush=0.25)
    puff(c, 54, 0.0)
    puff(c, 55, 0.5, i="snap")
    puff(c, 66, 0.0)
    mood(c, 11, mode=SWISH, swish=0.7, i="const")
    mood(c, 55, mode=PUFFED, puff_=0.5, i="const")
    mood(c, 74, mode=PROUD, swish=0.4, puff_=0.0, i="const")
    whiskers(c, 11, up=6.0, fwd=10.0)
    whiskers(c, 80, up=0.0, fwd=0.0)
    follow(c, tail_gain=1.0, ear_gain=1.0, limb_gain=0.0)
    return c


# the wrestle: sat back on its bottom, leaning back, the yarn hugged to its tummy in its front paws and kicked by
# both hind feet stuck up in front of it
SITB = dict(turn=16.0, lean=-38.0)
HUG = {"L": (0.075, -0.33, 0.27), "R": (-0.075, -0.33, 0.27)}
PICK = dict(turn=30.0, lean=12.0, tilt=20.0)


def _pick_up(c, t, f, side="L"):
    """Bent down to it on the side it lies, a paw scoops it off the floor at frame f (both paws: a grab)."""
    B = low(**PICK)
    body(c, f - 4, **B)
    body(c, f, **B)
    stance(c, f - 4, PICK["turn"])
    head(c, f - 4, down=16.0, tilt=-6.0, turn=6.0)
    track(c, f - 6, T0)
    paw(c, "L", f - 3, (0.24, -0.15, 0.12), B, curl=-10.0, bend=-35.0)
    paw(c, "L", f, (0.245, -0.13, 0.05), B, curl=15.0, bend=-40.0, i="snap")
    t.touch(f, "L")
    if side == "LR":
        paw(c, "R", f - 3, (0.18, -0.24, 0.16), B, curl=-10.0, bend=-20.0)
        paw(c, "R", f, (0.21, -0.22, 0.12), B, curl=20.0, bend=-20.0, i="snap")
    t.at(0, T0)
    t.at(f, T0)
    return B


def yarn_kick():
    c = own_clip("yarn_kick", 90, False, 1, "S F",
                 "Wrestling it: it scoops the yarn up, plonks down on its bottom with it and leans back, hugging "
                 "it to its tummy, and bunny-kicks it with both hind feet, quicker and quicker, rocking, the tail "
                 "thrashing, a growl of a grin; a double kick sends it flying (kick); it hops up, shakes its fur "
                 "flat and glances at you, cool as anything")
    t = c.toy = Toy("yarn")
    start(c)
    _pick_up(c, t, 8, side="LR")
    t.hold(8, spin=0.0)
    # down on its bottom, leaning back, the yarn hugged in
    sit(c, 15, lean=SITB["lean"], turn=SITB["turn"], i="out")
    for side in ("L", "R"):
        paw(c, side, 14, HUG[side], curl=40.0, bend=-20.0)
        paw(c, side, 56, HUG[side], curl=40.0, bend=-20.0)
    t.ease(8)
    t.on(14, 57, "L", "R", "footL", "footR", off=(0.0, -0.10, 0.03))
    # the kicks: each hind foot in turn up into it, then both; it rocks back with them
    for side in ("L", "R"):
        leg(c, side, 0)
        leg(c, side, 15, kick=30.0, lift=0.02, foot_up=20.0)
    kicks = [20, 26, 31, 35, 39, 42, 45, 48, 51, 54]
    for k, f in enumerate(kicks):
        side = "L" if k % 2 == 0 else "R"
        other = "R" if side == "L" else "L"
        leg(c, side, f, kick=95.0, out=-12.0, lift=0.06, foot_up=55.0, i="snap")
        leg(c, other, f, kick=40.0, out=-4.0, lift=0.02, foot_up=20.0)
    plant_both(c, 15, w=1.0)
    plant_both(c, 18, w=0.0)
    plant_both(c, 62, w=0.0)
    plant_both(c, 70, w=1.0, off=(0, 0, 0))
    osc(c, "cog", "rot", 0, 5.0, 6, f0=20, f1=56, layer="wiggle")
    c.k("cog", 57, rot=(0, 0, 0), loc=(0, 0, 0), layer="wiggle")
    head(c, 15, down=22.0, tilt=8.0, turn=0.0)
    head(c, 55, down=22.0, tilt=8.0, turn=0.0)
    osc(c, "crown", "rot", 1, 5.0, 6, f0=20, f1=56, layer="bob")
    c.k("crown", 57, rot=(0, 0, 0), layer="bob")
    gaze(c, 15, 0.1, -0.85, pupil=1.6)
    lids(c, 15, shape=OPEN, up=0.0, low=0.15, brow=-8.0, i="const")
    mouth(c, 15, shape=OPEN_SMILE, open_=0.5, width=0.4, i="const")
    for f in (30, 44):
        mouth(c, f, shape=ROAR, open_=0.35, width=0.2, i="const")
        mouth(c, f + 4, shape=OPEN_SMILE, open_=0.5, width=0.4, i="const")
    ears(c, 15, "flat", k=0.5)
    # the double kick: off it goes (let go off its feet, flying up and away)
    for side in ("L", "R"):
        leg(c, side, 57, kick=20.0, out=-4.0, lift=0.0, foot_up=10.0, i="in")
        leg(c, side, 60, kick=110.0, out=-12.0, lift=0.07, foot_up=70.0, i="snap")
        leg(c, side, 67, kick=0.0, out=0.0, lift=0.0, foot_up=0.0)
    sit(c, 57, lean=-26.0, turn=SITB["turn"])
    sit(c, 60, lean=-44.0, turn=SITB["turn"], i="snap")
    t.on(59, 60, "footL", "footR", off=(0.07, -0.12, 0.08))
    t.release(60, (1.5, 2.9))
    c.event("kick", 60)
    paw(c, "L", 60, (0.20, -0.24, 0.30), curl=-20.0, bend=0.0, i="snap")
    paw(c, "R", 60, (-0.20, -0.24, 0.30), curl=-20.0, bend=0.0, i="snap")
    gaze(c, 60, 1.0, 0.0, pupil=1.4, i="snap")
    lids(c, 60, shape=WIDE, up=0.0, low=0.0, i="const")
    mouth(c, 60, shape=O, open_=0.4, i="const")
    head(c, 60, down=-6.0, tilt=0.0, turn=16.0)
    # it hops up, shakes, a cool glance
    hop(c, 0, 0.0)
    hop(c, 64, 0.0, i="out")
    hop(c, 67, 0.05, i="in")
    hop(c, 70, 0.0)
    body(c, 68, turn=0.0, lean=0.0, tilt=0.0, x=0.0, z=0.0, i="out")
    for side in ("L", "R"):
        c.k("foot_" + side, 64, rot=(-35.0, 0.0, 0.0))
        c.k("foot_" + side, 69, rot=(0.0, 0.0, 0.0))
    osc(c, "cog", "rot", 1, 7.0, 4, f0=72, f1=80, layer="shake", env=decay(72, 10))
    c.k("cog", 0, rot=(0, 0, 0), layer="shake")
    c.k("cog", 81, rot=(0, 0, 0), layer="shake")
    c.event("shake", 72)
    smug(c, 78, side_glance=-0.2)
    head(c, 78, down=-10.0, tilt=6.0, turn=-4.0)
    finish_rest(c, 90)
    head(c, 90, down=-4.0, tilt=0.0, turn=0.0)
    ears(c, 72, "up")
    ears(c, 80, "smug")
    tail_mood(c, 15, "low")
    tail_mood(c, 58, "low")
    tail_swish(c, 18, 58, amp=5.0, period=6)
    tail_mood(c, 72, "happy")
    tail_mood(c, 82, "proud")
    puff(c, 16, 0.0)
    puff(c, 18, 0.35)
    puff(c, 58, 0.35)
    puff(c, 68, 0.0)
    fx(c, 15, shine=0.6, blush=0.4)
    fx(c, 60, shine=0.0)
    fx(c, 80, glint=0.4, blush=0.25)
    fx(c, 90, glint=0.0)
    mood(c, 15, mode=LASH, swish=0.9, i="const")
    mood(c, 72, mode=PROUD, swish=0.4, puff_=0.0, i="const")
    follow(c, tail_gain=0.9, ear_gain=1.0, limb_gain=0.0)
    return c


def yarn_done():
    c = own_clip("yarn_done", 54, False, 2, "S F",
                 "Too easy: it sits back, licks a paw twice (lick), chin up, eyes half shut, a slow satisfied blink "
                 "and a smug look at you, the tail curled proud and flicking")
    rest_face(c)
    stand(c)
    tail_mood(c, 0, "rest")
    body(c, 8, lean=-8.0, z=-0.015)
    lick = (0.03, -0.34, 0.47)
    arm_to(c, "L", 8, lick, root=shoulder(0.09, 0.04, 0.06), curl=40.0, i="out")
    arm_to(c, "L", 26, lick, root=shoulder(0.09, 0.04, 0.06), curl=40.0)
    c.k("arm_L_01", 0, rot=(0, 0, 0), loc=(0, 0, 0), lscale=(1, 1, 1))
    c.k("hand_L", 0, rot=(0, 0, 0), lscale=(1, 1, 1))
    hands_on_hips(c, 34)
    c.k("arm_R_01", 0, rot=(0, 0, 0), loc=(0, 0, 0), lscale=(1, 1, 1))
    c.k("hand_R", 0, rot=(0, 0, 0), lscale=(1, 1, 1))
    arm_to(c, "R", 10, (0.292, -0.110, 0.238), root=shoulder(0.0, 0.0, 0.0), bend=30.0, curl=-40.0)
    for f in (11, 18):
        mouth(c, f, shape=OPEN_SMILE, open_=0.3, i="const")
        mouth(c, f + 3, shape=FLAT, open_=0.0, i="const")
        head(c, f, down=8.0, layer="lick")
        head(c, f + 3, down=0.0, layer="lick")
    head(c, 0, down=0.0, layer="lick")
    head(c, 8, down=-14.0, tilt=-8.0, turn=-12.0)
    head(c, 30, down=-16.0, tilt=8.0, turn=-6.0)
    head(c, 54, down=-6.0, tilt=0.0, turn=0.0)
    gaze(c, 8, -0.5, 0.2, pupil=0.85)
    lids(c, 8, shape=OPEN, up=0.55, low=0.1, brow=-8.0, i="const")
    lids(c, 30, up=0.45, low=0.15, i="ease")
    lids(c, 36, up=1.0, shape=OPEN)
    lids(c, 37, up=1.0, shape=HAPPY, i="const")
    lids(c, 44, up=0.4, low=0.12, shape=OPEN, brow=-9.0, i="const")
    smug(c, 46, side_glance=0.0)
    body(c, 30, lean=-10.0, z=0.0)
    body(c, 54, lean=0.0, z=0.0)
    arm_to(c, "L", 38, (0.292, -0.110, 0.238), root=shoulder(0.0, 0.0, 0.0), bend=30.0, curl=-40.0)
    finish_rest(c, 54)
    ears(c, 8, "smug")
    tail_mood(c, 8, "proud")
    osc(c, "tail_05", "rot", 0, 12.0, 10, f0=30, f1=52, layer="tip")
    c.k("tail_05", 0, rot=(0, 0, 0), layer="tip")
    fx(c, 30, glint=0.6, blush=0.35)
    fx(c, 54, glint=0.0, blush=0.25)
    mood(c, 8, mode=PROUD, swish=0.4, i="const")
    c.event("lick", 11)
    follow(c, tail_gain=0.8, ear_gain=1.0, limb_gain=0.3)
    return c


# ================================================================ the feather
def feather_notice():
    c = own_clip("feather_notice", 42, False, 1, "S F",
                 "A bird! It drops low and still, the head craned out toward the feather, eyes huge, whiskers "
                 "forward, and chatters at it (its jaw quivering open and shut), the tail tip twitching; a wiggle, "
                 "then up again, keen")
    start(c)
    L_ = dict(turn=26.0, lean=18.0, z=-0.07)
    body(c, 4, **L_)
    stance(c, 4, L_["turn"])
    squash_track(c, [(0, 1.0, "ease"), (4, 0.9, "snap"), (30, 0.9, "ease"), (36, 1.03, "out"), (42, 1.0, "ease")])
    head(c, 4, down=-8.0, tilt=6.0, turn=10.0, i="snap")
    head(c, 30, down=-10.0, tilt=-6.0, turn=12.0)
    keen(c, 4, 0.85, -0.3)
    gaze(c, 4, 0.9, -0.3, pupil=1.75, i="snap")
    lids(c, 4, shape=WIDE, up=0.0, low=0.1, brow=-6.0, i="const")
    whiskers(c, 4, up=10.0, fwd=20.0, i="snap")
    # the chatter
    for k, f in enumerate(range(9, 28, 2)):
        mouth(c, f, shape=OPEN_SMILE, open_=0.35 if k % 2 == 0 else 0.1, width=0.0, i="const")
    mouth(c, 28, shape=FLAT, open_=0.0, width=-0.3, i="const")
    osc(c, "crown", "rot", 0, 2.0, 2, f0=9, f1=27, layer="chatter")
    c.k("crown", 0, rot=(0, 0, 0), layer="chatter")
    c.k("crown", 28, rot=(0, 0, 0), layer="chatter")
    ears(c, 4, "perk", k=1.2, i="snap")
    osc(c, "cog", "rot", 2, 7.0, 6, f0=28, f1=34, layer="wiggle")
    c.k("cog", 35, rot=(0, 0, 0), layer="wiggle")
    finish_rest(c, 42)
    head(c, 42, down=0.0, tilt=0.0, turn=8.0)
    gaze(c, 42, 0.6, -0.3, pupil=1.3)
    tail_mood(c, 4, "crouch")
    _tail_whip(c, 0.7, 4)
    fx(c, 4, shine=0.8, i="snap")
    fx(c, 40, shine=0.3)
    mood(c, 4, mode=LASH, swish=0.3, i="const")
    c.event("chatter", 9)
    follow(c, tail_gain=1.0, ear_gain=1.0, limb_gain=0.3)
    return c


def _flick_up(c, t, f, B):
    """The left paw slips under the feather's near side and flicks it up (frame f)."""
    paw(c, "L", f - 3, (0.20, -0.16, 0.10), B, curl=-10.0, bend=-35.0)
    paw(c, "L", f, (0.24, -0.13, 0.045), B, curl=15.0, bend=-40.0, i="snap")
    t.touch(f, "L")
    t.at(0, T0)
    t.at(f, T0)


def feather_leap():
    c = own_clip("feather_leap", 96, False, 1, "S Q F",
                 "The catch: it flicks the feather up off the floor (flick); it floats up and drifts down swaying, "
                 "the head following it side to side, a wiggle, then a leap straight up (jump) and both paws clap "
                 "it out of the air (clap); down with it held between its paws, a peek inside: got it! A grin at "
                 "you, then it lets it go and it floats back down to the floor")
    t = c.toy = Toy("feather")
    start(c)
    F = low(turn=34.0, lean=20.0)
    body(c, 5, **F)
    body(c, 8, **F)
    stance(c, 5, F["turn"])
    head(c, 5, down=16.0, turn=6.0)
    track(c, 3, T0)
    _flick_up(c, t, 8, F)
    t.hold(8, spin=2.2)
    c.event("flick", 8)
    # up it goes and drifts down: it sits up to watch it, the head following each sway
    top = Vector((0.26, -0.20, 0.86))
    catch = Vector((0.06, -0.36, 0.66))
    t.ease(8)
    t.at(22, top)
    t.flutter(22, sway=0.09, waves=1.5)
    W = dict(turn=12.0, lean=-8.0, z=-0.02)
    body(c, 13, i="out", **W)
    stance(c, 13, W["turn"])
    for f in range(12, 46, 4):
        u = min(1.0, max(0.0, (f - 22) / 26.0))
        x = top.x + (catch.x - top.x) * u + 0.09 * math.sin(2 * math.pi * 1.5 * u) * math.sin(math.pi * u)
        z = top.z + (catch.z - top.z) * u if f >= 22 else T0.z + (top.z - T0.z) * (f - 8) / 14.0
        track(c, f, (x, -0.2, z))
        head(c, f, down=-22.0, turn=24.0 * x / 0.3 - 6.0, tilt=10.0 * x / 0.3, layer="bob")
    c.k("crown", 46, rot=(0, 0, 0), layer="bob")
    lids(c, 12, shape=WIDE, up=0.0, low=0.0, brow=-4.0, i="const")
    mouth(c, 12, shape=O, open_=0.25, i="const")
    for side in ("L", "R"):
        c.k("arm_%s_01" % side, 0, rot=(0, 0, 0), loc=(0, 0, 0), lscale=(1, 1, 1))
        c.k("hand_" + side, 0, rot=(0, 0, 0), lscale=(1, 1, 1))
    paw(c, "L", 14, (0.30, -0.24, 0.28), W, curl=-30.0, bend=10.0)
    paw(c, "R", 14, (0.04, -0.30, 0.28), W, curl=-30.0, bend=10.0)
    paw(c, "L", 36, (0.28, -0.26, 0.26), W, curl=-30.0, bend=10.0)
    paw(c, "R", 36, (0.04, -0.30, 0.26), W, curl=-30.0, bend=10.0)
    # coiled, a wiggle; the leap and the clap
    body(c, 38, turn=10.0, lean=4.0, z=-0.09)
    squash_track(c, [(0, 1.0, "ease"), (5, 0.94, "ease"), (13, 1.03, "out"), (34, 1.0, "ease"), (39, 0.87, "ease"),
                     (42, 0.87, "in"), (44, 1.13, "out"), (50, 1.08, "ease"), (55, 0.88, "out"), (60, 1.02, "ease"),
                     (70, 1.0, "ease"), (96, 1.0, "ease")])
    osc(c, "cog", "rot", 2, 7.0, 4, f0=37, f1=41, layer="wiggle")
    c.k("cog", 42, rot=(0, 0, 0), loc=(0, 0, 0), layer="wiggle")
    plant_both(c, 42, w=1.0)
    plant_both(c, 44, w=0.0)
    plant_both(c, 54, w=0.0)
    plant_both(c, 55, w=1.0)
    stance(c, 55, 8.0)
    hop(c, 0, 0.0)
    hop(c, 42, 0.0, i="out")
    hop(c, 48, 0.16, i="in")
    hop(c, 55, 0.0)
    J = dict(turn=8.0, lean=-6.0, z=0.0, hop=0.16)
    body(c, 47, turn=8.0, lean=-6.0, z=0.0, i="out")
    legs_kw = dict(kick=-12.0, lift=0.02, foot_up=-35.0)
    leg(c, "L", 47, **legs_kw)
    leg(c, "R", 47, **legs_kw)
    for side in ("L", "R"):
        c.k("leg_" + side, 0, rot=(0, 0, 0), loc=(0, 0, 0))
        c.k("foot_" + side, 0, rot=(0, 0, 0))
        c.k("leg_" + side, 43, rot=(0, 0, 0), loc=(0, 0, 0))
        c.k("foot_" + side, 43, rot=(0, 0, 0))
        c.k("leg_" + side, 54, rot=(0, 0, 0), loc=(0, 0, 0))
        c.k("foot_" + side, 54, rot=(0, 0, 0))
    # the clap, in front of its face (the body's own frame): wide, then together on it
    for side, sg in (("L", 1.0), ("R", -1.0)):
        paw(c, side, 45, (sg * 0.21, -0.30, 0.42), curl=-20.0, bend=30.0)
        paw(c, side, 48, (sg * 0.075, -0.36, 0.47), curl=0.0, bend=40.0, i="snap")
        t.touch(48, side)
    t.on(48, 76, "L", "R", off=(0.0, -0.01, 0.02))
    t.hold(48, spin=0.0)
    c.event("jump", 42)
    c.event("clap", 48)
    gaze(c, 44, 0.2, 0.7, pupil=1.6, i="snap")
    lids(c, 44, shape=OPEN, up=0.0, low=0.2, brow=-8.0, i="const")
    mouth(c, 44, shape=FLAT, open_=0.0, width=-0.3, i="const")
    head(c, 44, down=-24.0, turn=4.0, tilt=0.0)
    ears(c, 44, "back", k=0.6, i="snap")
    # down with it held between its paws in front of its chest, a peek inside: got it
    hold_at = {"L": Vector((0.075, -0.35, 0.36)), "R": Vector((-0.075, -0.35, 0.36))}
    D = dict(turn=8.0, lean=6.0, z=-0.03)
    body(c, 55, i="out", **D)
    for f in (56, 66):
        for side in ("L", "R"):
            paw(c, side, f, hold_at[side], curl=0.0, bend=40.0)
    paw(c, "L", 69, hold_at["L"] + Vector((0.03, 0.0, 0.02)), curl=10.0, bend=30.0)
    paw(c, "L", 76, hold_at["L"] + Vector((0.03, 0.0, 0.02)), curl=10.0, bend=30.0)
    paw(c, "R", 76, hold_at["R"], curl=0.0, bend=40.0)
    head(c, 58, down=12.0, tilt=-8.0, turn=0.0)
    gaze(c, 58, 0.15, -0.9, pupil=1.2)
    head(c, 68, down=-10.0, tilt=10.0, turn=-16.0, i="snap")
    gaze(c, 68, -0.2, 0.1, pupil=1.0, i="snap")
    lids(c, 58, shape=OPEN, up=0.0, low=0.2, brow=0.0, i="const")
    lids(c, 68, shape=HAPPY, up=0.0, low=0.0, i="const")
    lids(c, 74, shape=OPEN, up=0.4, low=0.12, brow=-10.0, i="const")
    mouth(c, 58, shape=O, open_=0.2, i="const")
    mouth(c, 68, shape=OPEN_SMILE, open_=0.5, width=0.7, i="const")
    mouth(c, 74, shape=SMILE, open_=0.0, width=0.9, i="const")
    ears(c, 58, "perk")
    ears(c, 70, "smug")
    # let go: the paws open, it floats down to where it was
    t.hold(76, spin=1.6)
    paw(c, "L", 80, hold_at["L"] + Vector((0.08, 0.0, -0.04)), curl=-20.0, bend=20.0)
    paw(c, "R", 80, hold_at["R"] + Vector((-0.08, 0.0, -0.04)), curl=-20.0, bend=20.0)
    t.flutter(76, sway=0.06, waves=1.0)
    t.at(92, T0)
    t.release(92)
    gaze(c, 80, 0.4, -0.6)
    gaze(c, 90, 0.8, -0.7)
    finish_rest(c, 96)
    head(c, 96, down=6.0, tilt=0.0, turn=10.0)
    tail_mood(c, 13, "question")
    tail_mood(c, 40, "crouch")
    tail_mood(c, 46, "puffed")
    tail_mood(c, 58, "proud")
    _tail_whip(c, 0.6, 8)
    fx(c, 13, shine=0.5)
    fx(c, 48, shine=0.8, i="snap")
    fx(c, 68, glint=1.0, blush=0.4, shine=0.2, i="snap")
    fx(c, 78, glint=0.3, i="linear")
    fx(c, 96, glint=0.0, blush=0.25, shine=0.0)
    mood(c, 13, mode=SWISH, swish=0.4, i="const")
    mood(c, 40, mode=LASH, swish=0.0, i="const")
    mood(c, 58, mode=PROUD, swish=0.5, i="const")
    c.event("sparkle", 68)
    follow(c, tail_gain=1.0, ear_gain=1.0, limb_gain=0.0)
    return c


def feather_swats():
    c = own_clip("feather_swats", 100, False, 1, "S F",
                 "A volley: it flicks the feather up and rears up on its toes to swat it back up each time it "
                 "comes down by its head, left (tap), over its head, right, left, right, the head following it "
                 "over; the last one too soft: it drifts down and it pounces flat on it with both paws (pin), a "
                 "smug look at you")
    t = c.toy = Toy("feather")
    start(c)
    F = low(turn=34.0, lean=20.0)
    body(c, 5, **F)
    body(c, 8, **F)
    stance(c, 5, F["turn"])
    head(c, 5, down=16.0, turn=6.0)
    track(c, 3, T0)
    _flick_up(c, t, 8, F)
    t.hold(8, spin=3.0)
    c.event("flick", 8)
    # flicked up and out in front of it, clear of its head
    t.arc(8, 0.04)
    t.at(11, (0.40, -0.30, 0.26))
    # up on its toes; each swat comes up from under it beside its head (the body's own frame), the feather on
    # top of the paw's outer edge for two frames, then up over its head to the other side
    UP = dict(turn=0.0, lean=-8.0, z=0.03)
    body(c, 14, i="out", **UP)
    body(c, 50, **UP)
    stance(c, 14, UP["turn"])
    squash_track(c, [(0, 1.0, "ease"), (5, 0.94, "ease"), (14, 1.07, "out"), (56, 1.06, "ease"), (60, 0.98, "ease"),
                     (66, 0.87, "out"), (70, 0.9, "ease"), (78, 1.0, "out"), (100, 1.0, "ease")])
    swats = [(21, "L"), (31, "R"), (40, "L"), (48, "R")]
    hit = {"L": Vector((0.33, -0.25, 0.48)), "R": Vector((-0.33, -0.25, 0.48))}
    t.arc(11, 0.20)
    for k, (f, side) in enumerate(swats):
        sg = 1.0 if side == "L" else -1.0
        p = hit[side]
        paw(c, side, f - 4, p + Vector((-sg * 0.04, -0.03, -0.12)), curl=-30.0, bend=10.0)
        paw(c, side, f, p, curl=-60.0, bend=20.0, i="snap")
        paw(c, side, f + 3, p + Vector((sg * 0.01, 0.0, 0.03)), curl=-70.0, bend=20.0)
        paw(c, side, f + 8, p + Vector((-sg * 0.05, -0.05, -0.16)), curl=-30.0, bend=0.0)
        t.on(f, f + 1, side, off=(sg * 0.05, -0.045, R + 0.04))
        t.touch(f, side)
        track(c, f - 3, (p.x * 1.3, p.y, 0.62), i="snap")
        head(c, f, down=-14.0, tilt=10.0 * sg, turn=12.0 * sg, layer="bob")
        if k + 1 < len(swats):
            t.arc(f + 1, 0.38)
            track(c, f + 5, (0.0, -0.2, 1.05))
            head(c, f + 5, down=-30.0, tilt=0.0, turn=0.0, layer="bob")
        c.event("tap" if k == 0 else "tap_%d" % (k + 1), f)
    c.k("crown", 0, rot=(0, 0, 0), layer="bob")
    c.k("crown", 56, rot=(0, 0, 0), layer="bob")
    # the last one too soft: it pops up over the front of its head and floats down in front of it, on the near
    # side, where it pounces
    t.arc(49, 0.08)
    t.at(53, (0.06, -0.42, 0.96))
    t.flutter(53, sway=0.07, waves=1.0)
    t.at(64, (0.33, -0.30, 0.10))
    t.ease(64)
    t.at(66, T0)
    for side in ("L", "R"):
        c.k("arm_%s_01" % side, 0, rot=(0, 0, 0), loc=(0, 0, 0), lscale=(1, 1, 1))
        c.k("hand_" + side, 0, rot=(0, 0, 0), lscale=(1, 1, 1))
    for f in (54, 58, 62):
        track(c, f, (0.40 - (62 - f) * 0.02, -0.15, 0.40 - (f - 54) * 0.04))
    body(c, 58, turn=20.0, lean=8.0, z=-0.04)
    stance(c, 58, 20.0)
    # the pin: flat on it with both paws as it lands
    P = low(turn=40.0, lean=26.0, tilt=14.0, x=0.08)
    body(c, 66, i="snap", **P)
    body(c, 80, **P)
    feet = _turned_feet(P["turn"], dx=(0.08, 0.08))
    c.plant("L", 64, w=1.0, off=feet[0])
    c.plant("R", 64, w=1.0, off=feet[1])
    top = {"L": (0.32, -0.10, 0.11), "R": (0.25, -0.17, 0.11)}
    for side in ("L", "R"):
        paw(c, side, 66, top[side], dict(P, sq=0.87), curl=-45.0, bend=-20.0, i="snap")
        paw(c, side, 80, top[side], P, curl=-45.0, bend=-20.0)
        t.touch(66, side)
    t.release(66)
    c.event("pin", 66)
    head(c, 66, down=16.0, tilt=-6.0, turn=0.0)
    gaze(c, 66, 0.6, -0.85, pupil=1.4, i="snap")
    head(c, 74, down=-10.0, tilt=8.0, turn=-22.0, i="snap")
    gaze(c, 74, -0.2, 0.1, pupil=0.9, i="snap")
    smug(c, 74, side_glance=-0.1)
    mouth(c, 74, shape=SMILE, open_=0.0, width=0.9, i="const")
    osc(c, "cog", "rot", 1, 4.0, 8, f0=68, f1=78, layer="wiggle", env=decay(68, 12))
    c.k("cog", 0, rot=(0, 0, 0), loc=(0, 0, 0), layer="wiggle")
    c.k("cog", 79, rot=(0, 0, 0), loc=(0, 0, 0), layer="wiggle")
    finish_rest(c, 100)
    stance(c, 88, P["turn"] * 0.5)
    head(c, 100, down=-4.0, tilt=0.0, turn=8.0)
    lids(c, 14, shape=WIDE, up=0.0, low=0.05, brow=-6.0, i="const")
    mouth(c, 14, shape=OPEN_SMILE, open_=0.4, width=0.3, i="const")
    ears(c, 14, "perk")
    ears(c, 60, "flat", k=0.4)
    ears(c, 74, "smug")
    tail_mood(c, 14, "question")
    tail_mood(c, 60, "crouch")
    tail_mood(c, 74, "proud")
    tail_swish(c, 16, 52, amp=14.0, period=9)
    fx(c, 14, shine=0.6)
    fx(c, 66, shine=0.8, i="snap")
    fx(c, 76, glint=0.5, shine=0.2, blush=0.35)
    fx(c, 100, glint=0.0, shine=0.0, blush=0.25)
    mood(c, 14, mode=LASH, swish=0.6, i="const")
    mood(c, 74, mode=PROUD, swish=0.4, i="const")
    follow(c, tail_gain=1.0, ear_gain=1.0, limb_gain=0.0)
    return c


def feather_sneeze():
    c = own_clip("feather_sneeze", 112, False, 1, "S F",
                 "A sniff too close: it picks the feather up and holds it to its nose, sniff sniff, its eyes on "
                 "it, the whiskers twitching; ah... ah... CHOO (sneeze): the feather shoots up, it jumps, everything "
                 "bristling; it watches it float down... and land on its nose again. Eyes rolled down at it, braced, "
                 "ah... nothing; it slips off, and a sheepish grin")
    t = c.toy = Toy("feather")
    start(c)
    _pick_up(c, t, 8)
    t.hold(8, spin=0.0)
    c.event("pick", 8)
    # up to its nose, held in the paw
    S_ = dict(turn=8.0, lean=-4.0, z=0.0)
    body(c, 16, i="out", **S_)
    stance(c, 16, S_["turn"])
    nose = (0.06, -0.37, 0.43)
    paw(c, "L", 16, nose, curl=30.0, bend=-30.0)
    paw(c, "L", 38, nose, curl=30.0, bend=-30.0)
    paw(c, "R", 16, (-0.24, -0.20, 0.22), curl=-10.0, bend=10.0)
    t.ease(8)
    t.on(15, 39, "L", off=(-0.03, -0.02, R + 0.03))
    for f in (19, 23, 27):
        head(c, f, down=4.0, layer="bob")
        head(c, f + 2, down=0.0, layer="bob")
    c.k("crown", 0, rot=(0, 0, 0), layer="bob")
    c.k("crown", 30, rot=(0, 0, 0), layer="bob")
    c.event("sniff", 19)
    head(c, 16, down=0.0, tilt=0.0, turn=0.0)
    gaze(c, 16, 0.05, -0.85, pupil=0.8)
    lids(c, 16, shape=OPEN, up=0.1, low=0.3, brow=6.0, i="const")
    mouth(c, 16, shape=FLAT, open_=0.0, width=-0.4, i="const")
    osc(c, "whisker_L", "rot", 1, 6.0, 4, f0=18, f1=36, layer="twitch")
    osc(c, "whisker_R", "rot", 1, -6.0, 4, f0=18, f1=36, layer="twitch")
    for side in ("L", "R"):
        c.k("whisker_" + side, 0, rot=(0, 0, 0), layer="twitch")
        c.k("whisker_" + side, 37, rot=(0, 0, 0), layer="twitch")
    # ah... ah...
    head(c, 32, down=-14.0)
    head(c, 35, down=-8.0)
    head(c, 38, down=-22.0)
    mouth(c, 31, shape=O, open_=0.3, i="const")
    mouth(c, 35, shape=O, open_=0.5, i="const")
    lids(c, 31, shape=OPEN, up=0.5, low=0.3, brow=10.0, i="const")
    lids(c, 35, shape=CLOSED, up=1.0, low=0.0, i="const")
    # CHOO: it shoots up out of its paw
    head(c, 40, down=16.0, i="snap")
    body(c, 40, turn=8.0, lean=10.0, z=-0.03, x=0.03, i="snap")
    mouth(c, 40, shape=OPEN_SMILE, open_=0.9, width=0.3, i="const")
    lids(c, 40, shape=CLOSED, up=1.0, i="const")
    c.event("sneeze", 40)
    t.hold(40, spin=4.0)
    t.ease(39)
    t.at(52, Vector((0.12, -0.30, 1.0)))
    t.flutter(52, sway=0.08, waves=1.5)
    squash_track(c, [(0, 1.0, "ease"), (8, 0.94, "ease"), (16, 1.02, "ease"), (39, 1.04, "ease"), (40, 0.88, "snap"),
                     (43, 1.12, "out"), (49, 0.9, "out"), (57, 1.0, "ease"), (112, 1.0, "ease")])
    hop(c, 0, 0.0)
    hop(c, 41, 0.0, i="out")
    hop(c, 45, 0.07, i="in")
    hop(c, 49, 0.0)
    plant_both(c, 41, w=1.0)
    plant_both(c, 42, w=0.0)
    plant_both(c, 48, w=0.0)
    plant_both(c, 49, w=1.0)
    stance(c, 49, 0.0)
    body(c, 49, turn=0.0, lean=4.0, z=-0.05, x=0.05)
    for side in ("L", "R"):
        arm_to(c, side, 45, (0.38, -0.16, 0.48), root=shoulder(0.0, 0.07, 0.0), curl=-70.0, bend=20.0)
        arm_to(c, side, 55, (0.36, -0.18, 0.44), root=shoulder(0.0, 0.06, 0.0), curl=-70.0, bend=20.0)
    puff(c, 40, 0.0)
    puff(c, 43, 0.45, i="snap")
    puff(c, 62, 0.0)
    tail_mood(c, 43, "question", i="snap")
    ears(c, 43, "flat", i="snap")
    lids(c, 44, shape=WIDE, up=0.0, low=0.0, brow=-12.0, i="const")
    mouth(c, 44, shape=ROAR, open_=0.6, i="const")
    head(c, 45, down=-6.0, turn=-20.0)
    head(c, 50, down=-6.0, turn=20.0)
    gaze(c, 45, -0.8, 0.0, pupil=0.7, i="snap")
    gaze(c, 50, 0.8, 0.0, i="snap")
    # it watches it float down: the head up, following it
    for f in range(56, 78, 4):
        u = (f - 52) / 26.0
        track(c, f, (0.12 + 0.08 * math.sin(2 * math.pi * 1.5 * u), -0.3, 1.0 - 0.45 * u))
    head(c, 57, down=-24.0, turn=0.0)
    head(c, 74, down=-8.0, turn=0.0)
    lids(c, 57, shape=OPEN, up=0.0, low=0.1, brow=6.0, i="const")
    mouth(c, 57, shape=FLAT, open_=0.0, width=-0.2, i="const")
    ears(c, 57, "back", k=0.5)
    body(c, 60, turn=0.0, lean=-2.0, z=0.0)
    for side in ("L", "R"):
        arm_to(c, side, 64, (0.30, -0.16, 0.24), root=shoulder(0.0, 0.0, 0.0), curl=-10.0, bend=10.0)
    # ... onto its nose again: braced, cross, ah... nothing
    t.on(78, 92, "nose")
    t.hold(78, spin=0.0)
    head(c, 78, down=-4.0, tilt=0.0, turn=0.0, i="snap")
    head(c, 88, down=-10.0)
    gaze(c, 78, 0.0, -0.5, pupil=0.7, i="snap")
    lids(c, 78, shape=OPEN, up=0.0, low=0.35, brow=10.0, i="const")
    mouth(c, 78, shape=WOBBLY, open_=0.1, width=-0.4, i="const")
    lids(c, 83, shape=OPEN, up=0.45, low=0.3, brow=12.0, i="const")
    mouth(c, 83, shape=O, open_=0.3, i="const")
    lids(c, 89, shape=OPEN, up=0.1, low=0.2, brow=4.0, i="const")
    mouth(c, 89, shape=FLAT, open_=0.0, width=-0.2, i="const")
    ears(c, 78, "back", k=0.8)
    squash(c, 82, 0.97)
    squash(c, 86, 1.03)
    # it slips off to the floor where it was; a sheepish grin
    t.hold(92, spin=2.0)
    t.flutter(92, sway=0.05, waves=0.75)
    t.at(106, T0)
    t.release(106)
    head(c, 96, down=4.0, tilt=0.0, turn=8.0)
    gaze(c, 96, 0.6, -0.6)
    lids(c, 96, shape=HAPPY, up=0.0, low=0.0, i="const")
    mouth(c, 96, shape=OPEN_SMILE, open_=0.25, width=0.6, i="const")
    fx(c, 96, blush=0.7)
    finish_rest(c, 112)
    head(c, 112, down=-4.0, tilt=4.0, turn=0.0)
    ears(c, 96, "back", k=0.4)
    ears(c, 108, "up")
    tail_mood(c, 16, "question")
    tail_mood(c, 66, "low")
    tail_mood(c, 98, "happy")
    fx(c, 16, blush=0.3)
    fx(c, 43, blush=0.7, shine=0.0, i="snap")
    fx(c, 80, blush=0.5)
    fx(c, 112, blush=0.25)
    mood(c, 16, mode=RELAXED, swish=0.3, i="const")
    mood(c, 43, mode=PUFFED, swish=0.0, puff_=0.45, i="const")
    mood(c, 62, mode=RELAXED, swish=0.2, puff_=0.0, i="const")
    follow(c, tail_gain=0.4, ear_gain=1.0, limb_gain=0.0)
    return c


def feather_trophy():
    c = own_clip("feather_trophy", 84, False, 2, "S F",
                 "The trophy: it scoops the feather up and holds it up high beside its head in one paw, the other "
                 "paw on its hip, chin up, eyes half shut, a glint sweeping its fur (sparkle); it waves it twice, "
                 "the tail curled proud, then lets it go up there and it floats down")
    t = c.toy = Toy("feather")
    start(c)
    _pick_up(c, t, 8)
    t.hold(8, spin=0.0)
    # up it goes, held high
    P = dict(turn=0.0, lean=-10.0, z=0.0)
    body(c, 18, i="out", **P)
    stance(c, 18, 0.0)
    head(c, 18, down=-22.0, tilt=-8.0, turn=-6.0)
    up = (0.37, -0.13, 0.52)
    paw(c, "L", 18, up, curl=-60.0, bend=10.0, i="out")
    for k, f in enumerate((26, 32, 38, 44)):
        dx = 0.03 if k % 2 == 0 else -0.02
        paw(c, "L", f, (up[0] + dx, up[1], up[2] + 0.02 * (k % 2)), curl=-60.0, bend=10.0, i="smooth")
    paw(c, "L", 52, up, curl=-60.0, bend=10.0)
    hands_on_hips(c, 20)
    hands_on_hips(c, 56)
    c.k("arm_R_01", 0, rot=(0, 0, 0), loc=(0, 0, 0), lscale=(1, 1, 1))
    c.k("hand_R", 0, rot=(0, 0, 0), lscale=(1, 1, 1))
    t.ease(8)
    t.on(18, 56, "L", off=(0.08, -0.02, R + 0.03))
    squash_track(c, [(0, 1.0, "ease"), (8, 0.94, "ease"), (18, 1.07, "out"), (50, 1.05, "ease"), (60, 1.0, "ease"),
                     (84, 1.0, "ease")])
    lids(c, 18, shape=OPEN, up=0.5, low=0.1, brow=-10.0, i="const")
    gaze(c, 18, 0.5, 0.3, pupil=0.75)
    gaze(c, 34, -0.1, 0.0, pupil=0.75)
    lids(c, 40, side="L", up=0.0, shape=HAPPY, i="const")
    lids(c, 45, side="L", up=0.5, low=0.1, shape=OPEN, i="const")
    mouth(c, 18, shape=OPEN_SMILE, open_=0.3, width=0.7, i="const")
    mouth(c, 30, shape=SMILE, open_=0.0, width=0.9, i="const")
    c.event("sparkle", 30)
    # it lets it go up there: it floats down beside it
    t.hold(56, spin=2.0)
    t.flutter(56, sway=0.06, waves=1.0)
    t.at(74, T0 + Vector((0.04, 0.0, 0.0)))
    t.release(74)
    c.event("let_go", 56)
    paw(c, "L", 60, (0.37, -0.15, 0.46), curl=-10.0, bend=30.0)
    gaze(c, 58, 0.6, 0.0)
    gaze(c, 70, 0.7, -0.6)
    smug(c, 76, side_glance=0.0)
    finish_rest(c, 84)
    head(c, 84, down=-6.0, tilt=0.0, turn=0.0)
    ears(c, 18, "smug")
    tail_mood(c, 18, "proud")
    tail_mood(c, 60, "happy")
    osc(c, "tail_05", "rot", 0, 12.0, 10, f0=20, f1=54, layer="tip")
    c.k("tail_05", 0, rot=(0, 0, 0), layer="tip")
    fx(c, 18, glint=0.4)
    fx(c, 30, glint=1.0, i="snap")
    fx(c, 42, glint=1.9, i="linear")
    fx(c, 43, glint=0.3, i="const")
    fx(c, 84, glint=0.0, blush=0.25)
    mood(c, 18, mode=PROUD, swish=0.5, i="const")
    follow(c, tail_gain=0.9, ear_gain=1.0, limb_gain=0.0)
    return c


TOYS = [yarn_notice, yarn_pounce, yarn_bat, yarn_kick, yarn_done, feather_notice, feather_leap, feather_swats,
        feather_sneeze, feather_trophy]


# ================================================================ the play file
PLAY = {
    "yarn": {
        "notice": ("it spots it rolling in: ears up, a wiggle, a hop", "yarn_notice"),
        "acts": [
            ("the ambush: wiggle, pounce, pin it, flick it off", "yarn_pounce", 3.0, (1, 1)),
            ("paw to paw, then a bonk on the head", "yarn_bat", 3.0, (1, 1)),
            ("on its back, hugging it and bunny-kicking it", "yarn_kick", 2.0, (1, 1)),
        ],
        "rounds": (3, 4),
        "finish": ("too easy: a lick of its paw, a smug blink", "yarn_done"),
        "give_up": ("it was not worth it: a groom", "groom_paw"),
    },
    "feather": {
        "notice": ("a bird! it chatters at it", "feather_notice"),
        "acts": [
            ("flicked up, clapped out of the air", "feather_leap", 3.0, (1, 1)),
            ("a flurry of swats, pinned as it lands", "feather_swats", 2.0, (1, 1)),
            ("sniffed onto its nose, sneezed off, onto its head", "feather_sneeze", 2.0, (1, 1)),
        ],
        "rounds": (3, 3),
        "finish": ("its trophy, held in its teeth", "feather_trophy"),
        "give_up": ("it was not worth it: a groom", "groom_paw"),
    },
}


def play_json(clips):
    """tiggy.play.json from the baked clips: each cue at its frame, at_m where the toy's centre is then."""
    by = {c.name: c for c in clips}

    def beat(name, clip):
        b = {"name": name, "clip": clip}
        c = by[clip]
        t = getattr(c, "toy", None)
        if t is not None and t.cues:
            cues = []
            for f, q in sorted(t.cues, key=lambda q: q[0]):
                cue = {"frame": f}
                cue.update(q)
                cue["at_m"] = at_m(t.path[f])
                cues.append(cue)
            b["cues"] = cues
        return b

    toys = {}
    for toy, book in PLAY.items():
        out = {"notice": beat(*book["notice"]),
               "approach": {"stand_m": S.TOY_STAND, "face": "toward"},
               "acts": [], "rounds": list(book["rounds"]),
               "finish": beat(*book["finish"]), "give_up": beat(*book["give_up"])}
        for name, clip, weight, repeat in book["acts"]:
            a = beat(name, clip)
            a.update({"weight": weight, "repeat": list(repeat), "needs": "free"})
            out["acts"].append(a)
        toys[toy] = out
    return {"about": "Tiggy's own play with its yarn and its feather (docs/tiggy.md, Its play), written by its build "
                     "(tools/blender/tiggy_clips_toys.py): every act starts with the toy on the floor stand_m "
                     "ahead; at_m is socket_toy's place at the cue's frame",
            "toys": toys}


def write_play(path, clips):
    with open(path, "w") as fh:
        json.dump(play_json(clips), fh, indent=1)
        fh.write("\n")
