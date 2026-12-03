"""Sprig's own play with its toys (docs/sprig.md, "Its play"; docs/creature.md, "Own play").

Its watering can and its dandelion puff, played its own way, not the jelly's scripts: a little tray of three tiny
watering cans (the dish: a can a bite) it tips over its own leaves, pours into its soil to drink, and showers under
twirling; a fluffy dandelion puff (the marble) it blows on so it rolls away, pops up off its toe and catches on a
leaf, sneezes off that leaf, flicks up into the air.

The toy is not part of the creature: the engine draws it at `socket_toy`, a socket on the `toy` bone. Every clip
here keys that bone to where its toy is, frame by frame (`toy_pass`), from a script of segments: lying still,
riding a point of a bone (the mitten, the toe, the leaf; turning with it for a can that tips), or flying between
two of them on a puff's floaty arc. The cues of the play fall on frames of those clips, and the build writes them,
with where the toy is at each, into `sprig.play.json` (`play_book`).

Authored for the screen-right side as every clip (the toy on +X, its left mitten's side); Blender space.
"""

import math

from mathutils import Matrix, Vector

import creature_anim as CA
import sprig_clips as CL
import sprig_spec as S
from sprig_clips import (CLOSED, FLAT, HAPPY, O, OPEN, OPEN_SMILE, POUT, SMILE, WIDE, arm, arm_to, arms_up, blink,
                         bloom, body, bud, fingers, follow, fx, gaze, hands, hands_on_rim, head, jump, lean_light,
                         leaf, leaf_flap, leaf_pose, leaf_shiver, leg, legs, lids, look, mouth, nod, own_clip,
                         plant_both, relaxed_arms, rest_face, shoulder, shoulder_at, squash, squash_track, stand, stem,
                         sunny, tiptoe)

# ---------------------------------------------------------------- the toys as the engine draws them
PUFF_R = 0.056            # the dandelion puff: the jelly's marble's 0.04 m times MARBLE_SCALE (src/creature/frame.rs)
DISH_SCALE = 1.3          # the saucer and its cans (src/creature/frame.rs)
CAN = (0.030 * DISH_SCALE, 0.027 * DISH_SCALE, 0.044 * DISH_SCALE)   # a little can's body (sprig_props.py), w d h
SAUCER_R = 0.088 * DISH_SCALE

G_ENGINE = 16.5
BOUNCE = 0.45
G_FLOAT = 4.5             # a dandelion puff floats: its arcs in its own clips fall slowly

PUFF_STAND = 0.26         # the puff's centre this far from its middle as it plays: by its left foot
CAN_STAND = 0.33          # the saucer's centre as it plays: it bends to it


# ================================================================ the toy's track
def toy(c, kind, stand):
    """Marks `c` as a clip of its own play with `kind` ("puff" or "can"), the toy lying `stand` from its middle."""
    c.toy = {"kind": kind, "stand": stand, "segs": [], "cues": []}
    return c


def at(c, f0, f1, p):
    c.toy["segs"].append(("at", f0, f1, tuple(p), False))


def on(c, f0, f1, bone, p_rest, off=(0.0, 0.0, 0.0), turn=None):
    """The toy riding `bone` from f0 to f1 at the point that is `p_rest` at rest (rigid with the bone), plus `off`;
    `turn` (a 3x3: how the toy is turned when the bone is at rest): it turns with the bone too (a can held in the
    mitten, tipped as the mitten tips)."""
    c.toy["segs"].append(("on", f0, f1, bone, tuple(p_rest), tuple(off), turn))


def fly(c, f0, f1, g=G_FLOAT, bow=(0.0, 0.0)):
    c.toy["segs"].append(("fly", f0, f1, g, tuple(bow)))


def free(c, f0, f1, v):
    c.toy["segs"].append(("free", f0, f1, tuple(v)))


def shrink(c, f0, f1):
    """The toy shrinks away from f0 to nothing at f1 (a used-up can, in its mitten: the engine draws a held can at
    its toy bone's scale), eased in."""
    c.toy["shrink"] = (f0, f1)


def cue(c, f, **what):
    """A cue of the play at frame f: hold=True (spin=rad/s), release=(vx, vy) or eat=True."""
    c.toy["cues"].append(dict(frame=f, **what))


def _bone_mat(info, out, bone, f, cache):
    return CA._pose_mats(info, out, bone, f, cache) @ info.rest[bone].inverted()


PUFF_GRAVITY = 0.27       # a dandelion puff floats (src/behavior/toys.rs, float): this much of the engine's gravity,
PUFF_FALL = 0.4           # never falling faster (m/s), slowed across by the air over PUFF_DRAG seconds, and settling
PUFF_DRAG = 0.6           # where it lands, slowing PUFF_SETTLE times as fast as a marble rolls
PUFF_SETTLE = 4.0


def _simulate(p0, v, n, depth0):
    """The puff let go at p0 (its centre) at v (across, up; m/s), n frames on: it floats down as the engine flies it,
    its depth easing back to the floor's line."""
    x, z = p0.x, p0.z - PUFF_R
    vx, vz = v
    pts = []
    dt = 1.0 / 30.0
    for k in range(n + 1):
        y = depth0 * math.exp(-k * dt / 0.08)
        pts.append(Vector((x, y, z + PUFF_R)))
        for _ in range(8):
            h = dt / 8
            if z > 0.0 or vz > 0.0:
                vz = max(vz - G_ENGINE * PUFF_GRAVITY * h, -PUFF_FALL)
                z += vz * h
                vx *= math.exp(-h / PUFF_DRAG)
                if z <= 0.0:
                    z, vz = 0.0, 0.0
            else:
                vx = math.copysign(max(0.0, abs(vx) - PUFF_SETTLE * 110.0 / 150.0 * h), vx)
            x += vx * h
    return pts


def toy_track(c, out=None):
    """Where the toy's centre is each frame of `c` (Blender space), and how it is turned (a 3x3 or None)."""
    info = CL.RIG_INFO
    out = out or CA.evaluate(c, info)
    P = [None] * (c.N + 1)
    R = [None] * (c.N + 1)
    segs = sorted(c.toy["segs"], key=lambda s: s[1])
    for s in segs:
        kind, f0, f1 = s[0], s[1], s[2]
        for f in range(f0, f1 + 1):
            if kind == "at":
                P[f] = Vector(s[3])
            elif kind == "on":
                M = _bone_mat(info, out, s[3], f, {})
                P[f] = M @ Vector(s[4]) + Vector(s[5])
                if s[6] is not None:
                    R[f] = M.to_3x3().normalized() @ s[6]
    for s in segs:
        kind, f0, f1 = s[0], s[1], s[2]
        if kind == "fly":
            a, b = P[f0], P[f1]
            assert a is not None and b is not None, "%s: a flight from %d to %d needs both ends" % (c.name, f0, f1)
            T = (f1 - f0) / 30.0
            g = s[3]
            vz = (b.z - a.z) / T + 0.5 * g * T
            bx, by = s[4]
            for f in range(f0, f1 + 1):
                t = (f - f0) / 30.0
                u = (f - f0) / float(f1 - f0)
                w = math.sin(math.pi * u)
                P[f] = Vector((a.x + (b.x - a.x) * u + bx * w, a.y + (b.y - a.y) * u + by * w,
                               a.z + vz * t - 0.5 * g * t * t))
        elif kind == "free":
            a = P[f0]
            assert a is not None, "%s: let go at %d from nowhere" % (c.name, f0)
            for k, p in enumerate(_simulate(a, s[3], f1 - f0, a.y)):
                P[f0 + k] = p
    missing = [f for f, p in enumerate(P) if p is None]
    assert not missing, "%s: the toy is nowhere at frames %s" % (c.name, missing)
    return P, R


def fly_velocity(c, f):
    P = c.toy_at
    a, b = P[f], P[min(f + 1, c.N)]
    return ((b.x - a.x) * 30.0, (b.z - a.z) * 30.0)


def toy_pass(c):
    """Keys the `toy` bone to the toy's track, every frame (after the floor and hand keepers moved the body); a
    can held by a mitten turns with it (its tip, its pour)."""
    if getattr(c, "toy", None) is None:
        return
    info = CL.RIG_INFO
    out = CA.evaluate(c, info)
    P, R = toy_track(c, out)
    c.toy_at = P
    B = info.B["toy"]
    c.tracks = {k: v for k, v in c.tracks.items() if k[0] != "toy"}
    prev = None
    gone = c.toy.get("shrink")
    for f, p in enumerate(P):
        cache = {}
        parent = CA._pose_mats(info, out, "root", f, cache) @ info.rest_rel["toy"]
        loc = parent.inverted() @ p
        rot = (0.0, 0.0, 0.0)
        if R[f] is not None:
            e = R[f].to_euler("XYZ", prev) if prev is not None else R[f].to_euler("XYZ")
            prev = e
            rot = (math.degrees(e.x), math.degrees(e.y), math.degrees(e.z))
        else:
            prev = None
        size = 1.0
        if gone is not None and gone[0] <= f:
            u = min((f - gone[0]) / float(gone[1] - gone[0]), 1.0)
            size = max(1.0 - u * u * (3.0 - 2.0 * u), 0.001)
        c.k("toy", f, loc=tuple(B @ loc), rot=rot, lscale=(size, size, size) if gone else None, i="linear")


def play_cues(c):
    outs = []
    for q in sorted(c.toy["cues"], key=lambda q: q["frame"]):
        p = c.toy_at[q["frame"]]
        d = {"frame": q["frame"]}
        if q.get("hold"):
            d["hold"] = "socket_toy"
            if q.get("spin"):
                d["spin_rad_s"] = q["spin"]
        elif q.get("release") is not None:
            v = q["release"]
            if v == "track":
                v = fly_velocity(c, q["frame"])
            d["release_m_s"] = [round(v[0], 3), round(v[1], 3)]
        elif q.get("eat"):
            d["eat"] = True
        d["at_m"] = [round(p.x, 4), round(p.z, 4), round(-p.y, 4)]
        outs.append(d)
    return outs


# ================================================================ where its toys sit on it
def leaf_spot(nm="L", s=0.55, up=None):
    """A point resting on a leaf's top face at rest (the puff on it: its centre `up` over the face)."""
    import sprig_geo as G
    up = PUFF_R * 0.82 if up is None else up
    p, n, _ = G.leaf_frame(nm, s)
    return tuple(p + n * up)


ON_LEAF = None


def puff_on_leaf(c, f0, f1):
    global ON_LEAF
    if ON_LEAF is None:
        ON_LEAF = leaf_spot("L", 0.55)
    on(c, f0, f1, "leaf_L_02", ON_LEAF)


def leaf_carry(c, keys):
    """ctrl_light.z keyed (frame, held): while the puff rides its leaf the clip owns the leaves, so the engine's
    lean toward the pointer (and its night droop) never turns that leaf out from under the puff."""
    t = c.tracks.get(("ctrl_light", "main", "ctrl"), [])
    c.tracks[("ctrl_light", "main", "ctrl")] = [(f, (v[0], v[1], None), i) for f, v, i in t]
    for f, h in keys:
        c.ctrl("ctrl_light", f, (None, None, h))


TOE_L = (S.FOOT_C[0], S.FOOT_C[1] - S.FOOT_R[1] + 0.012, S.FOOT_SOLE_Z + 0.012)
GRIP_D = 0.092      # a can's centre this far over the palm's centre: it sits on its mitten held up flat under it (the
                    # mitten's half thickness, 0.030, and half the can's height as the engine draws it in the mitten)


def can_axes(heading, tip=0.0):
    """A can held with its spout toward `heading` (degrees round +Z from +X) and tipped `tip` degrees toward its
    spout: its spout's way (its +X as built) and its up."""
    h, t = math.radians(heading), math.radians(tip)
    s = Vector((math.cos(h) * math.cos(t), math.sin(h) * math.cos(t), -math.sin(t)))
    u = Vector((math.cos(h) * math.sin(t), math.sin(h) * math.sin(t), math.cos(t)))
    return s, u


def can_rest(side="L"):
    """A can on the mitten at rest (rigid with hand_<side>): GRIP_D off the palm, on its palm side."""
    sx = 1.0 if side == "L" else -1.0
    F0 = S.hand_frame(sx)
    return tuple(Vector(S.palm_centre(sx)) - F0.col[0] * GRIP_D)


def can_turn(side="L"):
    """How the can is turned (from as built) when the mitten that holds it is at rest: sitting up on the palm (its up
    out of the palm), its spout the way the fingers point (can_hold)."""
    sx = 1.0 if side == "L" else -1.0
    F0 = S.hand_frame(sx)
    return Matrix((F0.col[2], F0.col[1], -F0.col[0])).transposed()


def in_mitten(c, f0, f1, side="L"):
    on(c, f0, f1, "hand_" + side, can_rest(side), turn=can_turn(side))


def palm_for(target, off, hand, thumb):
    F = CL._frame(Vector(hand), Vector(thumb))
    return tuple(Vector(target) - F @ Vector(off))


# ================================================================ the dandelion puff
PUFF_AT = (PUFF_STAND, -0.02, PUFF_R)


def puff_notice():
    c = own_clip("puff_notice", 54, False, 2, "S B F",
                 "A dandelion puff drifts in: its eyes follow it down, the bud tipping after it, a delighted gasp, "
                 "the leaves fluttering up, a little hop of joy on the spot and both mittens clasped")
    idle_start = __import__("sprig_clips_core").idle_start
    idle_start(c)
    look(c, 2, 0.6, 0.5, turn=10.0, tilt=4.0)
    look(c, 16, 0.6, -0.5, turn=14.0, tilt=6.0)
    bud(c, 4, tilt=0.0, nod=0.0)
    bud(c, 18, tilt=12.0, nod=14.0)
    head(c, 18, down=8.0)
    lids(c, 20, up=0.0, low=0.0, shape=WIDE)
    mouth(c, 20, shape=O, open_=0.45)
    gaze(c, 20, pupil=1.2)
    jump(c, 28, 32, 36, 0.035)
    plant_both(c, 27, w=1.0)
    plant_both(c, 29, w=0.0)
    plant_both(c, 35, w=0.0)
    plant_both(c, 36, w=1.0, off=(0, 0, 0))
    squash_track(c, [(0, 1.0, "ease"), (26, 0.96, "ease"), (29, 1.05, "out"), (36, 0.96, "out"), (42, 1.0, "ease")])
    leaf_pose(c, 20, "rest")
    leaf_flap(c, 26, amp=1.1)
    CL.clasp(c, 30)
    CL.clasp(c, 44)
    relaxed_arms(c, 52)
    joy(c, 30)
    sunny(c, 50)
    head(c, 40, down=0.0)
    bud(c, 40, tilt=0.0, nod=0.0)
    look(c, 44, 0.5, -0.4, turn=8.0, tilt=0.0)
    fx(c, 30, blush=0.4)
    fx(c, 52, blush=0.15)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.3)
    return c


def puff_blow():
    c = own_clip("puff_blow", 66, False, 2, "S B F",
                 "The puff at its feet: it bends over it, purses its lips and blows (blow): the puff hops up and floats "
                 "off a little way, and it straightens to watch it settle, its leaves streaming after the breath, "
                 "delighted")
    toy(c, "puff", PUFF_STAND)
    __import__("sprig_clips_core").idle_start(c)
    body(c, 14, lean=8.0, tilt=12.0, turn=14.0)
    head(c, 14, down=16.0, turn=6.0)
    gaze(c, 10, 0.5, -0.8)
    mouth(c, 16, shape=POUT, open_=0.1, width=-0.4)
    mouth(c, 22, shape=POUT, open_=0.05, width=-0.5)
    squash_track(c, [(0, 1.0, "ease"), (18, 1.03, "ease"), (24, 0.96, "snap"), (30, 1.0, "ease")])
    lids(c, 16, up=0.4, low=0.2)
    body(c, 34, lean=0.0, tilt=0.0, turn=8.0)
    head(c, 34, down=0.0, turn=8.0)
    gaze(c, 34, 0.8, -0.4)
    gaze(c, 50, 0.9, -0.2)
    leaf_pose(c, 18, "rest")
    leaf_pose(c, 26, {"L": (6, 20, 10), "R": (2, 20, 10), "B": (4, 8, 0)}, i="out")
    leaf_pose(c, 44, "rest")
    joy(c, 36)
    sunny(c, 60)
    relaxed_arms(c, 14)
    arm(c, "L", 36, raise_=30.0, fwd=10.0, elbow=30.0, wrist=0.0)
    arm(c, "R", 36, raise_=24.0, fwd=8.0, elbow=30.0, wrist=0.0)
    relaxed_arms(c, 60)
    fx(c, 36, blush=0.35)
    fx(c, 62, blush=0.15)
    at(c, 0, 24, PUFF_AT)
    free(c, 24, 66, (0.35, 0.45))
    cue(c, 24, release=(0.35, 0.45))
    c.event("blow", 22)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.3)
    return c


def catch_leaf(c, f, i="ease", k=1.0):
    """Its left leaf held out flat and level like a little tray, its face up, to carry the puff."""
    leaf(c, "L", f, lift=-6.0 * k, swing=8.0 * k, roll=-10.0 * k, i=i)


def puff_toss_catch():
    c = own_clip("puff_toss_catch", 72, False, 2, "S Q F",
                 "The puff at its feet: it bends to it and scoops it up in its mitten (taken into the hold at 14), "
                 "straightens and tosses it up with a little hop; the puff floats up and settles on its left leaf "
                 "held out flat like a tray, a wobble of the leaf, and it admires it, beaming")
    toy(c, "puff", PUFF_STAND)
    __import__("sprig_clips_core").idle_start(c)
    scoop = dict(hand=(0.25, -0.2, -1.0), thumb=(-0.3, -1.0, 0.0))
    body(c, 8, **BEND)
    head(c, 8, down=12.0, tilt=-8.0, turn=6.0)
    gaze(c, 4, 0.6, -0.8)
    arm_to(c, "L", 10, palm_for(Vector(PUFF_AT) + Vector((0.0, 0.0, 0.03)), PUFF_IN_PALM, **scoop),
           root=shoulder_at(5.0, 0.30), pole=(0.6, 0.0, -0.8), clamp=True, fingers_="cup", body=BEND, **scoop)
    arm_to(c, "L", 14, palm_for(PUFF_AT, PUFF_IN_PALM, **scoop), root=shoulder_at(5.0, 0.30), pole=(0.6, 0.0, -0.8),
           clamp=True, fingers_="cup", body=BEND, i="in", **scoop)
    body(c, 22, tilt=0.0, lean=-2.0, turn=6.0)
    head(c, 22, down=-4.0, tilt=0.0, turn=8.0)
    up = dict(hand=(-0.2, -0.3, 1.0), thumb=(-0.6, -0.8, 0.0))
    arm_to(c, "L", 22, palm_for((0.30, -0.14, 0.34), PUFF_IN_PALM, **up), root=shoulder(0.0, 0.0, 0.0),
           pole=(0.7, 0.2, -0.7), clamp=True, fingers_="cup", **up)
    arm_to(c, "L", 26, palm_for((0.31, -0.14, 0.47), PUFF_IN_PALM, **up), root=shoulder_at(5.0, 0.38),
           pole=(0.7, 0.2, -0.7), clamp=True, fingers_="open", i="snap", **up)
    relaxed_arms(c, 38)
    jump(c, 24, 28, 32, 0.03)
    plant_both(c, 23, w=1.0)
    plant_both(c, 25, w=0.0)
    plant_both(c, 31, w=0.0)
    plant_both(c, 32, w=1.0, off=(0, 0, 0))
    squash_track(c, [(0, 1.0, "ease"), (8, 0.98, "ease"), (22, 1.0, "ease"), (24, 0.96, "ease"), (26, 1.04, "out"),
                     (32, 0.96, "out"), (38, 1.0, "ease")])
    gaze(c, 22, 0.5, 0.2)
    gaze(c, 30, 0.45, 0.7)
    gaze(c, 42, 0.55, 0.45)
    head(c, 32, down=-12.0, turn=10.0)
    head(c, 46, down=-4.0, turn=8.0, tilt=-4.0)
    leaf_pose(c, 26, "rest")
    catch_leaf(c, 36, i="out")
    leaf(c, "L", 42, lift=-14.0, swing=8.0, roll=-10.0)
    leaf(c, "L", 47, lift=-3.0, swing=8.0, roll=-10.0)
    catch_leaf(c, 52)
    catch_leaf(c, 72)
    lids(c, 30, up=0.0, shape=WIDE)
    joy(c, 46)
    mouth(c, 58, shape=SMILE, width=0.85)
    lids(c, 58, up=0.9, shape=HAPPY)
    lids(c, 68, up=0.08, shape=OPEN)
    fx(c, 46, blush=0.4)
    fx(c, 70, blush=0.2)
    at(c, 0, 14, PUFF_AT)
    on(c, 14, 26, "hand_L", puff_palm_rest())
    fly(c, 26, 40, bow=(-0.02, -0.04))
    puff_on_leaf(c, 40, 72)
    leaf_carry(c, [(0, 0.0), (28, 0.0), (38, 1.0), (72, 1.0)])
    cue(c, 14, hold=True)
    follow(c, plant=1.0, leaves_=0.6, limbs=0.3)
    return c


PUFF_IN_PALM = Vector((-PUFF_R * 0.85, 0.0, 0.010))   # the puff's centre in the hand frame: cupped in its mitten


def puff_palm_rest(side="L"):
    sx = 1.0 if side == "L" else -1.0
    F0 = S.hand_frame(sx)
    return tuple(Vector(S.palm_centre(sx)) + F0 @ Vector((PUFF_IN_PALM.x, sx * PUFF_IN_PALM.y, PUFF_IN_PALM.z)))


def puff_sneeze():
    c = own_clip("puff_sneeze", 66, False, 2, "S B",
                 "The puff on its leaf: it lifts it close to admire it, the fluff tickles, ah... ah... CHOO: it sneezes "
                 "it off the leaf (let go at 28) in a little cloud of pollen; a giggle and a rub of its cheek")
    toy(c, "puff", PUFF_STAND)
    __import__("sprig_clips_core").idle_start(c)
    catch_leaf(c, 0)
    catch_leaf(c, 6)
    leaf(c, "L", 16, lift=14.0, swing=-6.0, roll=-20.0)
    leaf(c, "L", 24, lift=16.0, swing=-10.0, roll=-22.0)
    head(c, 12, down=-4.0, turn=10.0)
    head(c, 24, down=-12.0, turn=10.0)
    gaze(c, 8, 0.6, 0.5)
    gaze(c, 20, 0.5, 0.7, pupil=0.9)
    lids(c, 16, up=0.3, low=0.3, tilt=-5.0)
    lids(c, 24, up=0.6, low=0.4, tilt=-6.0)
    mouth(c, 16, shape=O, open_=0.25)
    mouth(c, 24, shape=O, open_=0.45)
    squash_track(c, [(0, 1.0, "ease"), (24, 1.04, "ease"), (28, 0.93, "snap"), (34, 1.02, "ease"), (42, 1.0, "ease")])
    head(c, 28, down=14.0, turn=4.0, i="snap")
    body(c, 28, lean=6.0, i="snap")
    leaf(c, "L", 28, lift=30.0, swing=10.0, roll=-6.0, i="snap")
    lids(c, 27, up=1.0, shape=CLOSED, tilt=6.0)
    mouth(c, 28, shape=OPEN_SMILE, open_=0.8)
    stem(c, 26)
    stem(c, 29, lean=14.0, i="snap")
    stem(c, 38)
    c.ctrl("ctrl_bloom", 26, (0.0, 0.0, None))
    c.ctrl("ctrl_bloom", 29, (0.0, 0.9, None), i="out")
    c.ctrl("ctrl_bloom", 44, (0.0, 0.0, None))
    leaf_pose(c, 40, "rest")
    head(c, 40, down=0.0, turn=6.0)
    body(c, 40, lean=0.0)
    gaze(c, 34, 0.8, -0.1)
    lids(c, 38, up=0.9, shape=HAPPY)
    mouth(c, 40, shape=OPEN_SMILE, open_=0.25, width=0.6)
    CL.hand_to_cheek(c, "R", 44)
    for f, a in ((47, 1.0), (50, -1.0), (53, 0.0)):
        c.k("hand_R", f, rot=(0.0, 0.0, 12.0 * a), i="smooth", layer="rub")
    c.k("hand_R", 0, rot=(0, 0, 0), layer="rub")
    relaxed_arms(c, 62)
    lids(c, 60, up=0.08, shape=OPEN)
    sunny(c, 62)
    fx(c, 30, blush=0.5)
    fx(c, 64, blush=0.15)
    puff_on_leaf(c, 0, 28)
    leaf_carry(c, [(0, 1.0), (28, 1.0), (40, 0.0)])
    free(c, 28, 66, (0.75, 0.7))
    cue(c, 28, release="track")
    c.event("sneeze", 28)
    c.event("pollen", 29)
    follow(c, plant=1.1, leaves_=0.7, limbs=0.3)
    return c


def puff_flick():
    c = own_clip("puff_flick", 54, False, 2, "S B F",
                 "The puff on its leaf: a little dip of the leaf and a flick sends it floating up (let go at 20), and "
                 "it drifts slowly down by its feet; it watches it with its mittens clasped and its bud turned after "
                 "it")
    toy(c, "puff", PUFF_STAND)
    __import__("sprig_clips_core").idle_start(c)
    catch_leaf(c, 0)
    catch_leaf(c, 8)
    leaf(c, "L", 16, lift=-14.0, swing=8.0, roll=-30.0)
    leaf(c, "L", 20, lift=34.0, swing=6.0, roll=-6.0, i="snap")
    leaf(c, "L", 28, lift=10.0, swing=0.0, roll=0.0)
    leaf_pose(c, 38, "rest")
    squash_track(c, [(0, 1.0, "ease"), (16, 0.97, "ease"), (20, 1.04, "snap"), (28, 1.0, "ease")])
    body(c, 16, tilt=4.0, lean=2.0)
    body(c, 20, tilt=-3.0, lean=-2.0, i="snap")
    body(c, 30, tilt=0.0, lean=0.0)
    head(c, 20, down=-10.0, turn=10.0)
    head(c, 40, down=-6.0, turn=16.0)
    gaze(c, 14, 0.6, 0.3)
    gaze(c, 24, 0.7, 0.8)
    gaze(c, 44, 0.9, 0.3)
    bud(c, 20, tilt=0.0, turn=0.0)
    bud(c, 34, tilt=14.0, turn=16.0)
    CL.clasp(c, 30)
    relaxed_arms(c, 50)
    joy(c, 22)
    mouth(c, 34, shape=O, open_=0.3)
    mouth(c, 44, shape=SMILE, width=0.8)
    puff_on_leaf(c, 0, 20)
    leaf_carry(c, [(0, 1.0), (20, 1.0), (30, 0.0)])
    free(c, 20, 54, (0.8, 0.9))
    cue(c, 20, release="track")
    follow(c, plant=1.0, leaves_=0.7, limbs=0.3)
    return c


def puff_done():
    c = own_clip("puff_done", 100, False, 2, "S B F",
                 "Done with the puff: if it still has it on its leaf it lifts the leaf and lets it go gently (let go "
                 "at 12), and watches it float down, its mittens clasped under its smile, until it lands softly by "
                 "its feet (about frame 74): a little happy bounce on its toes, a contented sigh, and a fond look at "
                 "it lying there")
    toy(c, "puff", PUFF_STAND)
    __import__("sprig_clips_core").idle_start(c)
    catch_leaf(c, 0)
    catch_leaf(c, 6)
    leaf(c, "L", 12, lift=14.0, swing=6.0, roll=-8.0, i="out")
    leaf(c, "L", 24, lift=0.0, swing=0.0, roll=0.0)
    leaf_pose(c, 34, "rest")
    head(c, 6, down=-6.0, turn=8.0)
    head(c, 18, down=-10.0, turn=10.0)
    head(c, 50, down=4.0, turn=10.0)
    head(c, 72, down=10.0, turn=8.0)
    gaze(c, 6, 0.6, 0.5)
    gaze(c, 18, 0.5, 0.8)
    gaze(c, 44, 0.6, 0.0)
    gaze(c, 70, 0.7, -0.6)
    mouth(c, 14, shape=O, open_=0.3)
    lids(c, 14, up=0.0, low=0.0, shape=WIDE)
    CL.clasp(c, 22)
    CL.clasp(c, 66)
    mouth(c, 40, shape=SMILE, width=0.7)
    lids(c, 40, up=0.08, shape=OPEN)
    # it lands: a happy little bounce on its toes, a sigh
    tiptoe(c, 72, 0.0)
    tiptoe(c, 77, 12.0, i="out")
    tiptoe(c, 84, 0.0)
    squash_track(c, [(0, 1.0, "ease"), (72, 1.0, "ease"), (77, 1.035, "out"), (84, 0.98, "ease"),
                     (90, 1.0, "ease")])
    joy(c, 77)
    lids(c, 86, up=0.9, shape=HAPPY)
    mouth(c, 88, shape=SMILE, width=0.9)
    relaxed_arms(c, 86)
    fx(c, 76, blush=0.4)
    fx(c, 98, blush=0.2)
    bud(c, 70, nod=0.0)
    bud(c, 78, nod=12.0)
    bud(c, 90, nod=4.0)
    sunny(c, 98)
    puff_on_leaf(c, 0, 12)
    leaf_carry(c, [(0, 1.0), (12, 1.0), (22, 0.0)])
    free(c, 12, 100, (0.6, 0.5))
    cue(c, 12, release="track")
    follow(c, plant=1.0, leaves_=0.7, limbs=0.3)
    return c


# ================================================================ the watering cans
SAUCER_TOP = 0.016 * DISH_SCALE
GRAB = (CAN_STAND - 0.030, -0.150, 0.128)   # a can hops up onto its mitten, held palm up before the saucer
BEND = dict(tilt=26.0, lean=6.0, turn=8.0)


def can_hold(c, f, centre, heading=190.0, tip=0.0, root=None, pole=(0.9, 0.3, -0.3), i="ease", fingers_="cup",
             body=None):
    """Its left mitten holding a can up with its centre at `centre` (world), its spout toward `heading`, tipped `tip`
    toward it (can_axes): the can sits up on the palm held flat under it, the fingers cupped along its spout's way;
    the can rides the mitten (in_mitten), so wherever the arm gets to, the can is on its hand. With `body` (to_body's
    pose words) the point and the can's turn are where the body is so posed."""
    s, u = can_axes(heading, tip)
    palm = Vector(centre) - u * GRIP_D
    if body is not None:
        R = CA.world_rot_matrix((body.get("lean", 0.0), body.get("tilt", 0.0), body.get("turn", 0.0))).inverted()
        s, u = R @ s, R @ u
    arm_to(c, "L", f, tuple(palm), root=root or shoulder_at(30.0, 0.40), pole=pole, hand=tuple(s),
           thumb=tuple(u.cross(s)), i=i, clamp=True, fingers_=fingers_, body=body)


def take_can(c, f_reach, f_take, f_up):
    """It bends sideways to the saucer, its mitten down flat by it, palm up, and a can hops up onto it (taken into the
    hold at f_take: the engine glides it there from the saucer); it straightens with it."""
    body(c, f_reach, **BEND)
    head(c, f_reach, down=10.0, tilt=-8.0, turn=6.0)
    gaze(c, f_reach - 4, 0.6, -0.8)
    reach = dict(root=shoulder_at(5.0, 0.30), pole=(0.6, 0.0, -0.8), body=BEND)
    can_hold(c, f_take - 4, Vector(GRAB) + Vector((0.0, 0.0, 0.03)), heading=TAKE_HEADING, fingers_="open", **reach)
    can_hold(c, f_take, GRAB, heading=TAKE_HEADING, i="in", **reach)
    can_hold(c, f_take + 4, Vector(GRAB) + Vector((-0.01, 0.0, 0.05)), heading=TAKE_HEADING, **reach)
    body(c, f_up, tilt=0.0, lean=0.0, turn=0.0)
    head(c, f_up, down=0.0, tilt=0.0, turn=0.0)
    cue(c, f_take, hold=True)
    at(c, 0, f_take, GRAB)


def set_aside(c, f_down, f_eat):
    """The empty can lowered to its side, shrinking away in its mitten as it goes (gone by f_eat, when it is eaten),
    the mitten opening."""
    can_hold(c, f_down, Vector((0.33, -0.14, 0.36)), heading=120.0, tip=0.0, root=shoulder_at(20.0, 0.36))
    can_hold(c, f_eat, Vector((0.36, -0.10, 0.17)), heading=TAKE_HEADING, fingers_="open", root=shoulder(0.0, 0.0, 0.0),
             pole=(0.6, 0.0, -0.8))
    shrink(c, f_down - 4, f_eat - 2)
    cue(c, f_eat, eat=True)


TAKE_HEADING = 60.0     # the can as it takes it: its spout back and out, the mitten on its near side
POUR_HEADING = 188.0    # held up at its side, its spout in over its head (toward the viewer a touch)
HIGH = shoulder_at(14.0, 0.48)     # the shoulder slid up its side to its neck: the short arm reaches up high
HIGH_POLE = (1.0, 0.2, -0.1)


def pour_drops(c, f0, f1, step=2):
    """A stream from its spout: a pour event every `step` frames (the engine sends a few drops from socket_spout each
    time, along the spout and arcing down)."""
    for k, f in enumerate(range(f0, f1 + 1, step)):
        c.event("pour" if k == 0 else "pour_%d" % (k + 1), f)


def can_notice():
    c = own_clip("can_notice", 54, False, 2, "S B F",
                 "Its watering cans come out: a look, a double take, its leaves perking straight up, eyes wide and "
                 "shining, a happy wriggle and an eager bounce on its toes, its mittens clapping")
    __import__("sprig_clips_core").idle_start(c)
    look(c, 4, 0.6, -0.5, turn=12.0)
    look(c, 12, -0.1, 0.0, turn=-2.0)
    look(c, 18, 0.7, -0.6, turn=16.0, tilt=4.0)
    lids(c, 18, up=0.0, low=0.0, shape=CL.SPARKLE)
    mouth(c, 18, shape=OPEN_SMILE, open_=0.5)
    leaf_pose(c, 16, "rest")
    leaf_pose(c, 20, "perky", k=1.6, i="out")
    leaf_pose(c, 44, "perky", k=0.6)
    tiptoe(c, 0, 0.0)
    for f0 in (24, 32):
        tiptoe(c, f0, 0.0)
        tiptoe(c, f0 + 4, 16.0, i="out")
    tiptoe(c, 40, 0.0)
    squash_track(c, [(0, 1.0, "ease"), (24, 1.0, "ease"), (28, 1.04, "out"), (32, 1.0, "ease"), (36, 1.04, "out"),
                     (40, 1.0, "ease")])
    for f, a in ((26, 1.0), (30, -1.0), (34, 1.0), (38, 0.0)):
        body(c, f, tilt=3.0 * a, i="smooth", layer="wriggle")
    body(c, 0, tilt=0.0, layer="wriggle")
    for f, gap in ((26, 0.05), (29, 0.0), (32, 0.05), (35, 0.0), (40, 0.04)):
        CL.clasp(c, f, i="smooth", gap=gap, fingers_="open")
    relaxed_arms(c, 50)
    joy(c, 26)
    sunny(c, 50)
    fx(c, 22, blush=0.45)
    fx(c, 52, blush=0.15)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.3)
    return c



def stem_grow(c, f0, f_up, f_hold, f_end, k=1.10):
    """Its stem grows a little taller (k at f_up, eased back to halfway by f_hold), and is its size again by f_end."""
    for bn in ("stem_01", "stem_02", "stem_03"):
        c.k(bn, 0, lscale=(1, 1, 1), layer="grow")
        c.k(bn, f0, lscale=(1, 1, 1), layer="grow")
        c.k(bn, f_up, lscale=(1, k, 1), i="out", layer="grow")
        c.k(bn, f_hold, lscale=(1, 1.0 + (k - 1.0) * 0.6, 1), layer="grow")
        c.k(bn, f_end, lscale=(1, 1.0, 1), layer="grow")


def catch_leaves(c, f, k=1.0, i="ease"):
    """Its leaves held up to the water: the left one (under the can) swung up and back out of its way, its face up,
    the right and the back ones opened up toward the stream arcing over its bud."""
    leaf(c, "L", f, lift=34.0 * k, swing=-34.0 * k, roll=-16.0 * k, i=i)
    leaf(c, "R", f, lift=-8.0 * k, swing=2.0 * k, roll=10.0 * k, i=i)
    leaf(c, "B", f, lift=8.0 * k, swing=-6.0 * k, roll=0.0, i=i)


def can_water():
    c = own_clip("can_water", 100, False, 2, "S B F",
                 "It takes a can (into the hold at 16), lifts it high at its side up on its toes, the pot leaning "
                 "back away from it, its left leaf swung up out of the way, and tips it: the long spout sends a "
                 "stream of water arcing up over its bud (pour, from socket_spout), raining on its bud and its "
                 "leaves; eyes closed in bliss, its bud lifted into the shower, it shivers happily, its leaves "
                 "perk up and its stem grows a little; the can empty, it lowers it, the used-up can shrinking away in its mitten (eaten at 84), "
                 "then shakes the droplets off its leaves (drops)")
    toy(c, "can", CAN_STAND)
    __import__("sprig_clips_core").idle_start(c)
    take_can(c, 8, 16, 26)
    # up high at its side, on its toes, the pot leaning back away from it: then tipped, the spout up over its bud
    up = Vector((0.30, -0.08, 0.60))
    can_hold(c, 24, Vector((0.33, -0.12, 0.40)), heading=120.0, root=shoulder_at(25.0, 0.42), pole=HIGH_POLE)
    can_hold(c, 32, up, heading=POUR_HEADING, tip=-6.0, root=HIGH, pole=HIGH_POLE)
    can_hold(c, 37, up + Vector((-0.01, 0.0, 0.01)), heading=POUR_HEADING, tip=14.0, root=HIGH, pole=HIGH_POLE)
    for f, a in ((44, 1.0), (50, -1.0), (56, 1.0), (62, 0.0)):
        can_hold(c, f, up + Vector((-0.01, 0.0, 0.01)), heading=POUR_HEADING, tip=14.0 + 4.0 * a, root=HIGH,
                 pole=HIGH_POLE, i="smooth")
    can_hold(c, 66, up + Vector((0.0, 0.0, -0.01)), heading=POUR_HEADING, tip=-10.0, root=HIGH, pole=HIGH_POLE)
    set_aside(c, 74, 84)
    relaxed_arms(c, 90)
    tiptoe(c, 24, 0.0)
    tiptoe(c, 32, 14.0, i="out")
    tiptoe(c, 64, 14.0)
    tiptoe(c, 72, 0.0)
    body(c, 26, tilt=0.0)
    body(c, 34, tilt=-7.0)
    body(c, 64, tilt=-6.0)
    body(c, 74, tilt=0.0)
    head(c, 30, down=-14.0, tilt=0.0, turn=8.0)
    head(c, 40, down=-18.0, turn=4.0)
    head(c, 62, down=-12.0, turn=2.0)
    head(c, 74, down=8.0, turn=10.0)
    head(c, 84, down=0.0, turn=0.0)
    gaze(c, 28, 0.6, 0.8)
    gaze(c, 36, 0.3, 0.9)
    lids(c, 30, up=0.0, shape=WIDE)
    lids(c, 39, up=1.0, shape=CLOSED)
    lids(c, 62, up=0.9, shape=HAPPY)
    lids(c, 72, up=0.08, shape=OPEN)
    mouth(c, 32, shape=O, open_=0.35)
    mouth(c, 39, shape=OPEN_SMILE, open_=0.45, width=0.7)
    mouth(c, 66, shape=SMILE, width=0.9)
    gaze(c, 72, 0.5, -0.3)
    mouth(c, 76, shape=O, open_=0.2)
    leaf_pose(c, 22, "rest")
    catch_leaves(c, 32, i="out")
    catch_leaves(c, 62, k=0.85)
    leaf_shiver(c, 40, 62, amp=6.0, period=4, layer="drip")
    leaf_pose(c, 70, "perky", k=1.4, i="out")
    leaf_pose(c, 82, "perky", k=0.5)
    # its bud lifted up into the shower, then a happy shiver up its stem and it grows a little
    bud(c, 32, tilt=0.0, nod=0.0)
    bud(c, 40, tilt=10.0, nod=-18.0)
    bud(c, 60, tilt=8.0, nod=-14.0)
    bud(c, 70, tilt=0.0, nod=0.0)
    stem(c, 36)
    stem(c, 44, tilt=6.0)
    stem(c, 62, tilt=4.0)
    stem(c, 74)
    for k, f in enumerate(range(58, 72, 2)):
        a = (1 if k % 2 == 0 else -1) * (1.0 - (f - 58) / 16.0)
        body(c, f, turn=5.0 * a, tilt=1.5 * a, i="smooth", layer="shiver")
    body(c, 0, turn=0.0, tilt=0.0, layer="shiver")
    body(c, 74, turn=0.0, tilt=0.0, layer="shiver")
    stem_grow(c, 60, 70, 90, 100)
    fx(c, 36, blush=0.15, wet=0.0, glow=0.0)
    fx(c, 56, blush=0.45, wet=1.0, glow=0.6)
    fx(c, 98, blush=0.2, wet=0.6, glow=0.0)
    # the shake-off
    for k, f in enumerate(range(86, 98, 3)):
        a = (1 if k % 2 == 0 else -1) * (1.0 - (f - 86) / 14.0)
        body(c, f, turn=10.0 * a, i="smooth", layer="shake")
    body(c, 0, turn=0.0, layer="shake")
    body(c, 98, turn=0.0, layer="shake")
    leaf_shiver(c, 86, 98, amp=10.0, period=3)
    lids(c, 86, up=1.0, shape=CLOSED)
    joy(c, 96)
    in_mitten(c, 16, 84)
    at(c, 84, 100, (CAN_STAND, 0.0, -0.2))
    pour_drops(c, 37, 61)
    c.event("drops", 88)
    follow(c, plant=0.9, leaves_=0.8, limbs=0.3)
    return c


def can_drink():
    c = own_clip("can_drink", 96, False, 2, "S B F",
                 "It takes a can (into the hold at 16), lifts it to its rim and tips it, the spout over its soil, and "
                 "pours it in (pour, from socket_spout): the soil drinks it in and darkens, its pot swells with each "
                 "gulp, a happy shiver runs up its stem to its leaves and it perks up taller, growing a little; it "
                 "lowers the empty can, shrinking away in its mitten (eaten at 80), a satisfied sigh")
    toy(c, "can", CAN_STAND)
    __import__("sprig_clips_core").idle_start(c)
    take_can(c, 8, 16, 26)
    # at its rim, the spout in over its soil and tipped down into it
    rim = Vector((0.30, -0.14, 0.56))
    root = shoulder_at(30.0, 0.46)
    can_hold(c, 24, Vector((0.33, -0.12, 0.40)), heading=120.0, root=shoulder_at(25.0, 0.42), pole=HIGH_POLE)
    can_hold(c, 30, rim, heading=200.0, tip=0.0, root=root, pole=HIGH_POLE)
    can_hold(c, 36, rim + Vector((-0.01, 0.0, 0.0)), heading=200.0, tip=50.0, root=root, pole=HIGH_POLE)
    can_hold(c, 56, rim + Vector((-0.015, 0.0, 0.01)), heading=200.0, tip=58.0, root=root, pole=HIGH_POLE)
    can_hold(c, 62, rim + Vector((0.01, 0.0, 0.0)), heading=200.0, tip=0.0, root=root, pole=HIGH_POLE)
    set_aside(c, 72, 80)
    relaxed_arms(c, 86)
    head(c, 30, down=10.0, turn=6.0)
    gaze(c, 30, 0.3, -0.4)
    lids(c, 40, up=0.5, low=0.2)
    for f in range(40, 58, 6):
        squash(c, f, 1.0, i="smooth")
        squash(c, f + 3, 1.035, i="smooth")
    squash(c, 60, 1.0)
    # the shiver of joy up its stem, and it grows a little
    head(c, 60, down=-6.0, turn=0.0)
    stem_grow(c, 58, 66, 88, 96)
    leaf_shiver(c, 58, 70, amp=7.0, period=3)
    leaf_pose(c, 30, "rest")
    leaf(c, "L", 34, lift=30.0, swing=-30.0, roll=-10.0)
    leaf(c, "L", 58, lift=26.0, swing=-26.0, roll=-8.0)
    leaf_pose(c, 66, "perky", k=1.5, i="out")
    leaf_pose(c, 90, "perky", k=0.6)
    leaf_pose(c, 96, "rest")
    joy(c, 64)
    mouth(c, 84, shape=O, open_=0.2, width=-0.2)
    mouth(c, 92, shape=SMILE, width=0.8)
    lids(c, 88, up=0.9, shape=HAPPY)
    fx(c, 36, wet=0.0, blush=0.15, glow=0.0)
    fx(c, 56, wet=1.0, blush=0.3, glow=0.2)
    fx(c, 68, wet=0.9, blush=0.5, glow=0.6, i="out")
    fx(c, 94, wet=0.6, blush=0.2, glow=0.0)
    in_mitten(c, 16, 80)
    at(c, 80, 96, (CAN_STAND, 0.0, -0.2))
    pour_drops(c, 38, 56)
    follow(c, plant=0.9, leaves_=0.8, limbs=0.3)
    return c


def can_shower():
    c = own_clip("can_shower", 96, False, 2, "S B F",
                 "It takes a can (into the hold at 16), holds it up high at its side and tips it, the stream arcing "
                 "over its head (pour, from socket_spout), and turns this way and that under the shower on its toes, "
                 "its leaves spread up to catch the drops, its face up in delight; the can empty, it lowers it, "
                 "shrinking away in its mitten (eaten at 82), and gives a little bow")
    toy(c, "can", CAN_STAND)
    __import__("sprig_clips_core").idle_start(c)
    take_can(c, 8, 16, 26)
    up = Vector((0.30, -0.08, 0.60))
    can_hold(c, 24, Vector((0.33, -0.12, 0.40)), heading=120.0, root=shoulder_at(25.0, 0.42), pole=HIGH_POLE)
    can_hold(c, 32, up, heading=POUR_HEADING, tip=-6.0, root=HIGH, pole=HIGH_POLE)
    can_hold(c, 37, up, heading=POUR_HEADING, tip=16.0, root=HIGH, pole=HIGH_POLE)
    can_hold(c, 68, up, heading=POUR_HEADING, tip=16.0, root=HIGH, pole=HIGH_POLE)
    can_hold(c, 72, up + Vector((0.0, 0.0, -0.01)), heading=POUR_HEADING, tip=-10.0, root=HIGH, pole=HIGH_POLE)
    set_aside(c, 76, 82)
    relaxed_arms(c, 88)
    tiptoe(c, 0, 0.0)
    tiptoe(c, 32, 12.0)
    tiptoe(c, 70, 12.0)
    tiptoe(c, 76, 0.0)
    body(c, 34, tilt=-6.0)
    body(c, 70, tilt=-5.0)
    body(c, 76, tilt=0.0)
    for f, t in ((36, 0.0), (46, 16.0), (56, -14.0), (66, 8.0), (72, 0.0)):
        body(c, f, turn=t, i="smooth", layer="twirl")
    body(c, 0, turn=0.0, layer="twirl")
    head(c, 34, down=-16.0)
    head(c, 70, down=-12.0)
    head(c, 78, down=0.0)
    gaze(c, 32, 0.2, 0.9)
    lids(c, 40, up=0.9, shape=HAPPY)
    mouth(c, 40, shape=OPEN_SMILE, open_=0.5, width=0.7)
    leaf_pose(c, 26, "rest")
    catch_leaves(c, 34, i="out")
    catch_leaves(c, 68, k=0.85)
    leaf_shiver(c, 40, 70, amp=5.0, period=4, layer="drip")
    leaf_pose(c, 80, "rest")
    bud(c, 34, tilt=0.0, nod=0.0)
    bud(c, 42, tilt=8.0, nod=-16.0)
    bud(c, 68, tilt=6.0, nod=-12.0)
    fx(c, 36, wet=0.0, blush=0.2, glow=0.0)
    fx(c, 58, wet=1.0, blush=0.45, glow=0.4)
    fx(c, 94, wet=0.7, blush=0.2, glow=0.0)
    # a little bow
    head(c, 84, down=0.0)
    head(c, 88, down=14.0)
    head(c, 94, down=0.0)
    bud(c, 76, tilt=0.0, nod=0.0)
    bud(c, 84, nod=0.0)
    bud(c, 89, nod=20.0)
    bud(c, 95, nod=0.0)
    lids(c, 80, up=0.08, shape=OPEN)
    sunny(c, 92)
    in_mitten(c, 16, 82)
    at(c, 82, 96, (CAN_STAND, 0.0, -0.2))
    pour_drops(c, 38, 68)
    follow(c, plant=0.9, leaves_=0.8, limbs=0.3)
    return c


def can_done():
    c = own_clip("can_done", 66, False, 2, "S B F",
                 "All watered: it shakes the last droplets off its leaves (drops), pats its soil with a mitten, and "
                 "its bud opens halfway in a happy little sigh of a bloom and closes again; a bright smile at you")
    toy(c, "can", CAN_STAND)
    __import__("sprig_clips_core").idle_start(c)
    for k, f in enumerate(range(4, 18, 3)):
        a = (1 if k % 2 == 0 else -1) * (1.0 - (f - 4) / 16.0)
        body(c, f, turn=10.0 * a, i="smooth", layer="shake")
    body(c, 0, turn=0.0, layer="shake")
    body(c, 20, turn=0.0, layer="shake")
    leaf_shiver(c, 4, 20, amp=10.0, period=3)
    hands_on_rim(c, 22, side="L")
    for f, z in ((25, 0.0), (27, 0.012), (29, 0.0), (31, 0.012), (33, 0.0)):
        c.k("hand_L", f, loc=(0.0, 0.0, z), i="smooth", layer="pat")
    c.k("hand_L", 0, loc=(0, 0, 0), layer="pat")
    relaxed_arms(c, 40)
    head(c, 22, down=10.0)
    head(c, 36, down=-4.0)
    head(c, 50, down=0.0)
    bloom(c, 34, 0.0, pollen=0.0)
    bloom(c, 42, 0.5, pollen=0.4, i="out")
    bloom(c, 50, 0.45, pollen=0.3)
    bloom(c, 60, 0.0, pollen=0.0)
    leaf_pose(c, 34, "rest")
    leaf_pose(c, 42, "spread", k=0.7)
    leaf_pose(c, 58, "rest")
    lids(c, 6, up=1.0, shape=CLOSED)
    lids(c, 20, up=0.08, shape=OPEN)
    lids(c, 42, up=0.9, shape=HAPPY)
    lids(c, 58, up=0.08, shape=OPEN)
    mouth(c, 42, shape=SMILE, width=0.95)
    fx(c, 0, wet=0.6, blush=0.2)
    fx(c, 42, wet=0.4, blush=0.5, glow=0.4)
    fx(c, 64, wet=0.2, blush=0.15, glow=0.0)
    at(c, 0, 66, (CAN_STAND, 0.0, -0.2))
    c.event("drops", 6)
    c.event("pat", 27)
    follow(c, plant=1.0, leaves_=0.9, limbs=0.3)
    return c


def joy(c, f, i="ease", open_=0.45):
    CL.joy(c, f, i=i, open_=open_)


TOYS = [puff_notice, puff_blow, puff_toss_catch, puff_sneeze, puff_flick, puff_done, can_notice, can_water, can_drink,
        can_shower, can_done]


# ================================================================ its play book (sprig.play.json)
BOOK = {
    "dandelion": {
        "notice": ("puff_notice", "it follows the puff drifting in, a gasp, a hop of joy"),
        "approach": {"stand_m": PUFF_STAND, "face": "toward"},
        "acts": [("puff_blow", "blown on, it floats off a little way", 1.0, "free"),
                 ("puff_toss_catch", "scooped up, tossed and caught on a leaf", 1.2, "free"),
                 ("puff_sneeze", "it tickles: sneezed off the leaf", 1.0, "held"),
                 ("puff_flick", "flicked up off the leaf, it floats down by its feet", 1.0, "held")],
        "rounds": [4, 4],
        "finish": ("puff_done", "let go gently, watched floating down to land by its feet, a happy sigh"),
        "give_up": ("idle_lookaround", "where did it go? a look round"),
    },
    "watering_can": {
        "notice": ("can_notice", "a double take, the leaves straight up, an eager bounce"),
        "approach": {"stand_m": CAN_STAND, "face": "toward"},
        "acts": [("can_water", "tipped over its leaves, then shaken off", 1.0, "free"),
                 ("can_drink", "poured into its soil: it drinks and grows a little", 1.0, "free"),
                 ("can_shower", "a shower over its head, twirling", 0.8, "free")],
        "rounds": [3, 3],
        "finish": ("can_done", "the last drops shaken off, a pat of its soil, a half bloom"),
        "give_up": ("droop", "it wilts a little"),
    },
}


def play_book(clips):
    """sprig.play.json from the built clips: each beat its clip, each cue where the clip has the toy."""
    by = {c.name: c for c in clips}

    def beat(clip, name, **kw):
        d = {"name": name, "clip": clip}
        d.update(kw)
        c = by.get(clip)
        assert c is not None, "the play names a clip it lacks: %s" % clip
        if getattr(c, "toy", None) is not None and c.toy["cues"]:
            d["cues"] = play_cues(c)
        return d

    toys = {}
    for toy_name, b in BOOK.items():
        out = {}
        if "notice" in b:
            out["notice"] = beat(*b["notice"])
        out["approach"] = b["approach"]
        if "settle" in b:
            out["settle"] = beat(*b["settle"])
        out["acts"] = [beat(clip, name, weight=w, repeat=[1, 1], needs=needs) for clip, name, w, needs in b["acts"]]
        out["rounds"] = b["rounds"]
        out["finish"] = beat(*b["finish"])
        if "give_up" in b:
            out["give_up"] = beat(*b["give_up"])
        toys[toy_name] = out
    return {"about": "Sprig's own play with its toys (docs/sprig.md, \"Its play\"), written by its build "
                     "(tools/blender/sprig_clips_toys.py): each cue's at_m is where the clip has the toy then (the "
                     "toy names, dandelion and watering_can, are the ToyLook names the integration adds)",
            "toys": toys}
