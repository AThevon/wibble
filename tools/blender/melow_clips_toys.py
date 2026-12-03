"""Melow's own play with its toys (docs/melow.md, "Its play"; docs/creature.md, "Own play").

Its beach ball and its juice, played its own way, not the jelly's scripts: the ball flicked up off its toe onto
a fingertip and spun there, lazy headers, a backhand return, balanced on a foot as it lies back; its juice sipped
sitting by the tray, a box at a time.

The toy is not part of the creature: the engine draws it at `socket_toy`, a socket on the `toy` bone. Every clip
here keys that bone to where its toy is, frame by frame (`toy_pass`), from a script of segments: lying still, riding
a point of a bone (a fingertip, the toe, the forehead, the palm), or flying between two of them on a beach ball's
floaty arc. The cues of the play (taken into the hold, let go, a box drunk) fall on frames of those clips, and the
build writes them, with where the toy is at each, into `melow.play.json` (`play_book`).

Authored for the screen-right side as every clip (the toy on +X, its left hand's side); Blender space.
"""

import math

import numpy as np
from mathutils import Vector

import creature_anim as CA
import melow_clips as CL
import melow_spec as S
from melow_clips import (FLAT, HAPPY, O, OPEN, OPEN_SMILE, POUT, SMILE, arm_to, blink, body,
                         brows, fingers, floor_z, follow, fx, gaze, glasses, head, leg, legs, lens, lids, mouth, nod,
                         own_clip, plant_both, push_glasses, relaxed_arms, rest_face, shoulder, shoulder_at, squash,
                         squash_track, stance, stand, ting)

# ---------------------------------------------------------------- the toys as the engine draws them
BALL_R = 0.056            # the beach ball: the jelly's marble's 0.04 m times MARBLE_SCALE (src/creature/frame.rs)
DISH_SCALE = 1.3          # the tray and its boxes (src/creature/frame.rs)
BOX = (0.024 * DISH_SCALE, 0.016 * DISH_SCALE, 0.032 * DISH_SCALE)   # a juice box (melow_props.py), w d h
# the boxes' centres on the tray, from its bottom centre (src/motion/toys.rs BERRY_SPOTS, glTF to Blender), taken
# in DISH_TAKE_ORDER (2, 0, 1)
BOX_SPOTS = [(0.0, 0.032 * DISH_SCALE, 0.0367 * DISH_SCALE), (-0.0277 * DISH_SCALE, -0.016 * DISH_SCALE,
             0.0367 * DISH_SCALE), (0.0277 * DISH_SCALE, -0.016 * DISH_SCALE, 0.0367 * DISH_SCALE)]
TRAY_R = 0.096 * DISH_SCALE

# the engine's ball physics after a let go (src/creature/physics.rs, src/behavior/toys.rs), for the previews
G_ENGINE = 16.5
BOUNCE = 0.45
# in its own clips the ball floats a little, a beach ball: the arcs between two touches fall slower than a let go
G_FLOAT = 8.0

BALL_STAND = 0.25          # the ball's centre this far from its middle as it plays: by its left foot
JUICE_STAND = 0.37         # the tray's centre, sitting by it


# ================================================================ the toy's track
def toy(c, kind, stand):
    """Marks `c` as a clip of its own play with `kind` ("ball" or "box"), the toy lying `stand` from its middle."""
    c.toy = {"kind": kind, "stand": stand, "segs": [], "cues": []}
    return c


def at(c, f0, f1, p):
    """The toy still at a point from f0 to f1."""
    c.toy["segs"].append(("at", f0, f1, tuple(p)))


def on(c, f0, f1, bone, p_rest, off=(0.0, 0.0, 0.0)):
    """The toy riding `bone` from f0 to f1: at the point that is `p_rest` at rest (world, rigid with the bone),
    plus `off` (world)."""
    c.toy["segs"].append(("on", f0, f1, bone, tuple(p_rest), tuple(off)))


def fly(c, f0, f1, g=G_FLOAT, bow=(0.0, 0.0)):
    """The toy flying from where the segment before leaves it at f0 to where the next takes it at f1; `bow`
    (x, y) bows its path out that far at the middle of the flight: out from the rind and in front of it."""
    c.toy["segs"].append(("fly", f0, f1, g, tuple(bow)))


def free(c, f0, f1, v):
    """Let go at f0 with velocity v (x, z, m/s): the engine's ball physics from there (for the previews only: the
    engine flies it), its depth easing to the plane of the creature."""
    c.toy["segs"].append(("free", f0, f1, tuple(v)))


def cue(c, f, **what):
    """A cue of the play at frame f: hold=True (spin=rad/s), release=(vx, vy) or eat=True."""
    c.toy["cues"].append(dict(frame=f, **what))


def tip(name, side="L"):
    """A finger's tip at rest."""
    return S.finger_base_tip(1.0 if side == "L" else -1.0, name)[1]


def palm(side="L"):
    return S.palm_centre(1.0 if side == "L" else -1.0)


TOE_L = (S.FOOT_C[0], S.FOOT_C[1] - S.FOOT_R[1] + 0.012, S.FOOT_SOLE_Z + 0.012)   # the left shoe's toe, at rest
INSTEP_L = (S.FOOT_C[0], S.FOOT_C[1] - 0.018, S.FOOT_C[2] + S.FOOT_R[2] - 0.002)  # the top of the left shoe
SOLE_L = (S.FOOT_C[0], S.FOOT_C[1] - 0.020, S.FOOT_SOLE_Z)                      # under the left shoe
FOREHEAD = (0.0, -0.205, 0.668)                                                 # high on its brow, over the frame


def _bone_point(info, out, bone, p_rest, f, cache):
    M = CA._pose_mats(info, out, bone, f, cache)
    return M @ info.rest[bone].inverted() @ Vector(p_rest)


def _simulate(p0, v, n, depth0):
    """The engine's ball from p0 (its centre) let go at v (x, z), one point a frame: gravity, a bounce, rolling,
    its depth easing to the creature's plane (0.08 s)."""
    x, z = p0.x, p0.z - BALL_R
    vx, vz = v
    pts = []
    dt = 1.0 / 30.0
    for k in range(n + 1):
        y = depth0 * math.exp(-k * dt / 0.08)
        pts.append(Vector((x, y, z + BALL_R)))
        sub = 8
        for _ in range(sub):
            h = dt / sub
            if z > 0.0 or vz > 0.0:
                vz -= G_ENGINE * h
                z += vz * h
                if z <= 0.0:
                    z = 0.0
                    vz = -vz * BOUNCE if vz < -80.0 / 150.0 else 0.0
            else:
                vx = math.copysign(max(0.0, abs(vx) - 110.0 / 150.0 * h), vx)
            x += vx * h
    return pts


def toy_points(c, out=None):
    """Where the toy's centre is, each frame of `c` (Blender space)."""
    info = CL.RIG_INFO
    out = out or CA.evaluate(c, info)
    P = [None] * (c.N + 1)
    segs = sorted(c.toy["segs"], key=lambda s: s[1])
    for s in segs:
        kind, f0, f1 = s[0], s[1], s[2]
        for f in range(f0, f1 + 1):
            if kind == "at":
                P[f] = Vector(s[3])
            elif kind == "on":
                P[f] = _bone_point(info, out, s[3], s[4], f, {}) + Vector(s[5])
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
    return P


def fly_velocity(c, f):
    """The toy's velocity (x, z, m/s) leaving frame f on its track: what a let go there throws it at."""
    P = c.toy_at
    a, b = P[f], P[min(f + 1, c.N)]
    return ((b.x - a.x) * 30.0, (b.z - a.z) * 30.0)


def toy_pass(c):
    """Keys the `toy` bone to the toy's track, every frame (after the floor and hand keepers moved the body)."""
    if getattr(c, "toy", None) is None:
        return
    info = CL.RIG_INFO
    out = CA.evaluate(c, info)
    P = toy_points(c, out)
    c.toy_at = P
    B = info.B["toy"]
    c.tracks = {k: v for k, v in c.tracks.items() if k[0] != "toy"}
    for f, p in enumerate(P):
        cache = {}
        parent = CA._pose_mats(info, out, "root", f, cache) @ info.rest_rel["toy"]
        loc = parent.inverted() @ p
        c.k("toy", f, loc=tuple(B @ loc), rot=(0.0, 0.0, 0.0), i="linear")


def play_cues(c):
    """The clip's cues for melow.play.json: the frame, what, and where the toy's centre is then (glTF axes)."""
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




# ================================================================ hands placed by what they hold
FINGER_DIR = Vector(S.FINGERS["index"][1]).normalized()
TIP_OFF = CL.fingertip(None, "index")
BOX_GRIP = Vector((-0.026, 0.0, 0.012))       # a juice box's centre in the hand frame (back, thumb, along): in its palm
BACK_HIT = Vector((S.PALM_R[0] + BALL_R - 0.006, 0.0, 0.006))   # the ball against the back of the hand


def _mirror(p, side):
    return p if side == "L" else Vector((-p[0], p[1], p[2]))


def palm_for(target, off, hand, thumb):
    """The palm's centre that puts the hand point `off` (hand frame) at `target`, the hand along `hand`, its
    thumb toward `thumb` (left-side authoring, as arm_to takes them)."""
    F = CL._frame(Vector(hand), Vector(thumb))
    return tuple(Vector(target) - F @ Vector(off))


def ball_tip_off():
    return TIP_OFF + FINGER_DIR * (BALL_R - 0.004)


def finger_ball_rest():
    """The ball on the left index's tip, along the finger, at rest (rigid with index_L)."""
    F0 = S.hand_frame(1.0)
    return tuple(Vector(tip("index")) + (F0 @ FINGER_DIR) * (BALL_R - 0.004))


def box_rest(side="L"):
    """A juice box in the palm at rest (rigid with hand_<side>)."""
    sx = 1.0 if side == "L" else -1.0
    F0 = S.hand_frame(sx)
    off = Vector((BOX_GRIP.x, sx * BOX_GRIP.y, BOX_GRIP.z))
    return tuple(Vector(S.palm_centre(sx)) + F0 @ off)


def on_finger(c, f0, f1):
    on(c, f0, f1, "index_L", finger_ball_rest())


def in_palm(c, f0, f1, side="L"):
    on(c, f0, f1, "hand_" + side, box_rest(side))


CARRY = (0.300, -0.170, 0.668)               # the ball spun on its raised left index, beside its face
CARRY_HAND = dict(hand=(0.05, -0.05, 1.0), thumb=(-0.3, -1.0, 0.0))


def ball_on_finger(c, f, ball=CARRY, i="ease", body_=None, root=None):
    """Its left hand up beside its face, the index straight up, the ball on its tip: the way it carries it.
    `ball` the ball's centre (in the body's rest frame, or a world point with `body_`)."""
    target = palm_for(ball, ball_tip_off(), **CARRY_HAND)
    arm_to(c, "L", f, target, root=root or shoulder_at(20.0, 0.45), pole=(0.5, -0.2, -1.0), i=i, clamp=True,
           fingers_="point", body=body_, **CARRY_HAND)


def carry_stance(c, f, i="ease"):
    """Its pose with the ball spun on its finger: the weight on the right foot, the right hand on its hip, turned
    a touch to the ball, chin up to it."""
    body(c, f, tilt=-3.0, lean=-4.0, x=0.0, turn=10.0, i=i)
    head(c, f, down=-6.0, turn=16.0, tilt=-6.0, i=i)
    CL.hand_on_hip(c, "R", f, i=i)
    ball_on_finger(c, f, i=i)


# ================================================================ the beach ball
def ball_notice():
    c = own_clip("ball_notice", 54, False, 2, "S B F",
                 "Its beach ball rolls in: its head turns to it, slow; a finger draws its glasses down and it looks "
                 "at the ball over the frame, a brow up, a slow smirk; a crisp nod and a snap pointed at it: game on")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    head(c, 12, turn=20.0, down=4.0, tilt=-4.0)
    body(c, 12, turn=12.0, tilt=-3.0, lean=-3.0)
    gaze(c, 4, 0.7, -0.3)
    # the finger draws the glasses down
    push_glasses(c, "L", 8, 0.0, head_rot=(4.0, -4.0, 20.0), approach=(0.03, 0.03, 0.02))
    push_glasses(c, "L", 12, 0.0, head_rot=(4.0, -4.0, 20.0))
    push_glasses(c, "L", 18, 0.85, head_rot=(4.0, -4.0, 20.0))
    glasses(c, 12, 0.0)
    glasses(c, 18, 0.85)
    glasses(c, 44, 0.85)
    glasses(c, 50, 0.0, i="out")
    relaxed_arms(c, 24)
    brows(c, 14, up=-0.15, tilt=-4.0)
    brows(c, 20, up=1.0, tilt=-7.0, side="L")
    brows(c, 40, up=0.3, tilt=-4.0)
    lids(c, 18, up=0.4, low=0.12)
    mouth(c, 20, shape=SMILE, width=0.35)
    mouth(c, 30, shape=SMILE, width=0.85)
    # a crisp nod, and a snap pointed at it
    nod(c, 30, amp=8.0, dur=8)
    CL.snap_fingers(c, "R", 34, at=(0.30, -0.26, 0.47))
    CL.snap_fingers(c, "R", 40, at=(0.30, -0.26, 0.47))
    # (the snapping hand turns to point over five frames: no whirl of the wrist)
    arm_to(c, "R", 47, (0.36, -0.30, 0.42), root=shoulder(0.05, 0.04, 0.0), pole=(0.5, 0.3, -0.8),
           hand=(-0.7, -0.6, 0.1), thumb=(0.0, -0.2, 1.0), clamp=True, fingers_="point")
    push_glasses(c, "L", 44, 0.85, head_rot=(4.0, -4.0, 20.0), approach=(0.03, 0.03, 0.02))
    push_glasses(c, "L", 47, 0.85, head_rot=(4.0, -4.0, 20.0))
    push_glasses(c, "L", 50, 0.0, head_rot=(4.0, -4.0, 20.0), i="out")
    # (the left hand on its way down off its glasses as the clip ends: the engine's fade lowers it)
    arm_to(c, "L", 54, (0.24, -0.36, 0.34), root=CL.shoulder_at(40.0, 0.46), pole=(0.75, 0.0, -0.65),
           hand=(-0.42, 0.20, 1.0), thumb=(-1.0, -0.5, -0.2), clamp=True, fingers_="relaxed")
    CL.arm(c, "R", 54, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    CL.fingers(c, "R", 54, "relaxed")
    head(c, 54, turn=14.0, down=0.0, tilt=-2.0)
    c.event("finger_snap", 42)
    c.event("glasses_push", 50)
    follow(c, stem_gain=0.9, limb_gain=0.3)
    return c


def ball_flick_up():
    """Free: the ball at its left foot. It does not bend for it: the toe hooks under, a lazy flick and the ball
    pops up onto the fingertip of its raised left hand, where it spins."""
    c = own_clip("ball_flick_up", 72, False, 2, "S B F",
                 "The beach ball at its feet: it does not bend for it; the weight on its right foot, a hand on its "
                 "hip, its left toe hooks under the ball and flicks it up, lazy; the ball floats up over its hand, "
                 "which slides under it, and lands on the tip of its raised left index, spinning; a little hop on "
                 "the fingertip, a look at it over its glasses, a slow smirk")
    toy(c, "ball", BALL_STAND)
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    plant_both(c, 0, w=1.0)
    c.plant("L", 6, w=1.0)
    c.plant("L", 9, w=0.0)
    c.plant("L", 34, w=0.0)
    c.plant("L", 42, w=1.0, off=(0, 0, 0))
    body(c, 8, tilt=-5.0, lean=-3.0, x=-0.012, turn=6.0)
    # the toe out under the ball, the flick, the foot back down
    leg(c, "L", 0)
    leg(c, "L", 10, out=10.0, kick=4.0, foot_turn=70.0, foot_up=-10.0)
    leg(c, "L", 15, out=13.0, kick=4.0, foot_turn=80.0, foot_up=-12.0)
    leg(c, "L", 17, out=14.0, kick=4.0, foot_turn=80.0, foot_up=-8.0)
    leg(c, "L", 21, out=12.0, kick=14.0, lift=0.035, foot_turn=60.0, foot_up=30.0, i="out")
    leg(c, "L", 30, out=6.0, kick=4.0, lift=0.01, foot_turn=20.0, foot_up=4.0)
    leg(c, "L", 40, out=0.0, kick=0.0, foot_turn=0.0, foot_up=0.0)
    CL.hand_on_hip(c, "R", 12)
    # the left hand waits low, out of the ball's way, then slides up under it
    CL.arm(c, "L", 20, raise_=8.0, fwd=-2.0, elbow=16.0, wrist=8.0)
    fingers(c, "L", 20, "relaxed")
    arm_to(c, "L", 28, (0.33, -0.12, 0.40), root=shoulder_at(15.0, 0.44), pole=(0.5, -0.2, -1.0),
           hand=(0.05, -0.05, 1.0), thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="point")
    ball_on_finger(c, 36, ball=(CARRY[0], CARRY[1], CARRY[2] + 0.02))
    ball_on_finger(c, 39, ball=(CARRY[0], CARRY[1], CARRY[2] - 0.016), i="out")
    ball_on_finger(c, 44)
    body(c, 34, tilt=-2.0, lean=-4.0, x=-0.004, turn=10.0, z=-0.006)
    body(c, 44, tilt=-3.0, lean=-4.0, x=0.0, turn=10.0)
    squash(c, 37, 1.0)
    squash(c, 40, 0.975, i="out")
    squash(c, 46, 1.0)
    # a little hop on the fingertip
    ball_on_finger(c, 52)
    ball_on_finger(c, 54, ball=(CARRY[0], CARRY[1], CARRY[2] - 0.02), i="in")
    ball_on_finger(c, 56, ball=(CARRY[0], CARRY[1], CARRY[2] + 0.01), i="out")
    ball_on_finger(c, 62, ball=(CARRY[0], CARRY[1], CARRY[2] + 0.004))
    ball_on_finger(c, 64, ball=(CARRY[0], CARRY[1], CARRY[2] - 0.01), i="out")
    carry_stance(c, 72)
    # it watches the ball, not its foot: down, then up after it
    head(c, 6, down=12.0, turn=10.0, tilt=-3.0)
    head(c, 18, down=8.0, turn=12.0)
    head(c, 30, down=-12.0, turn=16.0, tilt=-4.0)
    head(c, 44, down=-6.0, turn=16.0, tilt=-6.0)
    gaze(c, 6, 0.45, -0.6)
    gaze(c, 22, 0.5, 0.3)
    gaze(c, 32, 0.55, 0.55)
    gaze(c, 44, 0.55, 0.3)
    glasses(c, 44, 0.0)
    glasses(c, 52, 0.5)
    glasses(c, 72, 0.5)
    brows(c, 44, up=-0.15, tilt=-4.0)
    brows(c, 52, up=0.8, tilt=-6.0, side="L")
    brows(c, 72, up=0.5, tilt=-5.0, side="L")
    mouth(c, 44, shape=SMILE, width=0.35)
    mouth(c, 56, shape=SMILE, width=0.8)
    lids(c, 48, up=0.45, low=0.12)
    # the ball: lying there, onto the toe, up, on the fingertip, a hop there
    at(c, 0, 12, (BALL_STAND, 0.0, BALL_R))
    fly(c, 12, 16)
    on(c, 16, 21, "foot_L", tuple(Vector(TOE_L) + Vector((0.0, 0.0, BALL_R - 0.006))))
    fly(c, 21, 39, bow=(0.13, -0.24))
    on_finger(c, 39, 54)
    fly(c, 54, 62)
    on_finger(c, 62, 72)
    cue(c, 12, hold=True, spin=9.0)
    follow(c, stem_gain=0.9, limb_gain=0.3)
    return c


def _header(c, h, chin=-14.0, push=1.0):
    """A lazy header at frame h: a little dip under the ball, the chin up, a push up off the knees."""
    body(c, h - 4, z=-0.002, lean=-5.0, tilt=-2.0)
    body(c, h, z=-0.022 * push, lean=-7.0, tilt=-2.0, i="in")
    body(c, h + 3, z=0.004, lean=-6.0, tilt=-2.0, i="out")
    head(c, h - 3, down=chin + 4.0)
    head(c, h, down=chin + 8.0, i="in")
    head(c, h + 3, down=chin - 6.0 * push, i="out")
    squash(c, h - 3, 1.0)
    squash(c, h, 0.965, i="in")
    squash(c, h + 4, 1.015, i="out")
    squash(c, h + 9, 1.0)


def ball_headers():
    """Held: lazy headers, hands on its hips, the glasses steady; the last one sends it off."""
    c = own_clip("ball_headers", 120, False, 2, "S B F",
                 "Out of its finger spin: a pop off the fingertip and the ball lands on its forehead, over its "
                 "glasses; lazy headers, its hands on its hips, chin up, a little dip under each touch, the glasses "
                 "steady and the leaf bobbing after; three of them, and the last one nods the ball off forward, out "
                 "to the side; it watches it go over its glasses, a slow nod: still got it")
    toy(c, "ball", BALL_STAND)
    stand(c)
    rest_face(c)
    glasses(c, 0, 0.5)
    carry_stance(c, 0)
    fingers(c, "R", 0, "relaxed")
    # the pop off the finger
    ball_on_finger(c, 6)
    ball_on_finger(c, 9, ball=(CARRY[0], CARRY[1], CARRY[2] - 0.03), i="in")
    ball_on_finger(c, 12, ball=(CARRY[0] - 0.02, CARRY[1], CARRY[2] + 0.02), i="out")
    CL.hand_on_hip(c, "L", 24)
    CL.hand_on_hip(c, "L", 100)
    CL.hand_on_hip(c, "R", 100)
    glasses(c, 10, 0.0)
    body(c, 14, turn=0.0, tilt=-1.0, lean=-5.0)
    head(c, 14, down=-12.0, turn=0.0, tilt=0.0)
    hits = (26, 46, 66)
    for h in hits:
        _header(c, h)
    last = 86
    _header(c, last, chin=-8.0, push=1.4)
    head(c, last + 6, down=6.0, turn=10.0, tilt=-4.0, i="out")
    gaze(c, 10, 0.1, 0.7)
    gaze(c, 84, 0.1, 0.6)
    gaze(c, 94, 0.7, 0.2)
    gaze(c, 108, 0.8, -0.2)
    lids(c, 16, up=0.45, low=0.1)
    for h in hits + (last,):
        blink(c, h - 1, base=0.45, dur=4)
    brows(c, 14, up=0.4, tilt=-2.0)
    brows(c, 90, up=-0.1, tilt=-4.0)
    brows(c, 100, up=0.9, tilt=-6.0, side="L")
    mouth(c, 14, shape=SMILE, width=0.5)
    mouth(c, last + 2, shape=POUT, open_=0.1)
    mouth(c, last + 10, shape=SMILE, width=0.8)
    body(c, 100, turn=14.0, tilt=-3.0, lean=-3.0, z=0.0)
    head(c, 102, down=2.0, turn=22.0, tilt=-4.0)
    glasses(c, 94, 0.0)
    glasses(c, 102, 0.6)
    glasses(c, 116, 0.6)
    nod(c, 106, amp=7.0, dur=10)
    c.k("leaf", 0, rot=(0, 0, 0))
    # the ball: popped off the finger, onto the forehead, up and down, off
    on_finger(c, 0, 12)
    fore = Vector(FOREHEAD) + Vector(tuple(S.body_normal(np.array(FOREHEAD)))) * (BALL_R + 0.004)
    prev = 12
    for h in hits + (last,):
        fly(c, prev, h)
        on(c, h, h + 2, "crown", tuple(fore))
        prev = h + 2
    free(c, last + 2, 120, (1.5, 1.7))
    cue(c, last + 2, release=(1.5, 1.7))
    follow(c, stem_gain=1.2, limb_gain=0.2)
    return c


def ball_backhand():
    """Held: it lets the ball roll off its finger and, not even looking, a lazy backhand sends it off."""
    c = own_clip("ball_backhand", 60, False, 2, "S B F",
                 "Out of its finger spin: it tips the ball off its fingertip and looks at you instead, bored; the "
                 "ball drops past its side and the back of its left hand swats it away, a lazy backhand, no look; "
                 "the hand follows through, a flick of the wrist; a brow up as it hears it land, a slow smile")
    toy(c, "ball", BALL_STAND)
    stand(c)
    rest_face(c)
    glasses(c, 0, 0.5)
    carry_stance(c, 0)
    fingers(c, "R", 0, "relaxed")
    # it looks at you, not at the ball
    head(c, 8, down=0.0, turn=0.0, tilt=3.0)
    gaze(c, 6, 0.0, 0.0)
    glasses(c, 10, 0.75)
    lids(c, 8, up=0.55, low=0.15)
    brows(c, 8, up=-0.3, tilt=-2.0)
    mouth(c, 8, shape=FLAT, width=0.2)
    # the tip off, the wind up across its belly, the swat: the arm sweeps out and the back of the hand is out at
    # full stretch where the ball comes down (a touch early: the engine's limbs lag the clip a frame or two), meets
    # it at the let go and follows through
    ball_on_finger(c, 6)
    ball_on_finger(c, 9, ball=(CARRY[0] + 0.03, CARRY[1], CARRY[2] - 0.02), i="out")
    hit = Vector((0.45, -0.15, 0.42))
    swat = dict(hand=(0.2, -0.6, -0.8), thumb=(0.0, -0.8, 0.6))
    wind = palm_for(Vector((0.29, -0.28, 0.385)), BACK_HIT, **swat)
    arm_to(c, "L", 12, (0.34, -0.20, 0.45), root=shoulder_at(30.0, 0.44), pole=(0.6, -0.2, -0.8), clamp=True,
           fingers_="relaxed", hand=(0.1, -0.5, -0.8), thumb=(-0.2, -0.8, 0.5))
    arm_to(c, "L", 14, wind, root=shoulder_at(55.0, 0.43), pole=(0.3, -0.6, -0.7), clamp=True, fingers_="relaxed",
           **swat)
    arm_to(c, "L", 16, palm_for(Vector((0.36, -0.22, 0.40)), BACK_HIT, **swat), root=shoulder_at(35.0, 0.43),
           pole=(0.5, -0.4, -0.7), clamp=True, fingers_="relaxed", i="in", **swat)
    meet = dict(hand=(0.45, -0.45, -0.55), thumb=(0.0, -0.5, 0.85))
    arm_to(c, "L", 19, palm_for(hit, BACK_HIT, **meet), root=shoulder_at(8.0, 0.44), pole=(0.6, 0.1, -0.7),
           clamp=True, fingers_="relaxed", i="linear", **meet)
    through = dict(hand=(0.5, -0.4, -0.3), thumb=(0.0, -0.3, 1.0))
    arm_to(c, "L", 23, (0.46, -0.14, 0.47), root=shoulder_at(8.0, 0.44), pole=(0.6, 0.2, -0.7), clamp=True,
           fingers_="spread", i="out", **through)
    arm_to(c, "L", 30, (0.44, -0.08, 0.38), root=shoulder_at(10.0, 0.44), pole=(0.6, 0.2, -0.7), clamp=True,
           fingers_="relaxed", **through)
    for f, a in ((30, 1.0), (33, -1.0), (36, 0.0)):
        c.k("hand_L", f, rot=(0.0, 0.0, 16.0 * a), i="smooth", layer="shake")
    c.k("hand_L", 0, rot=(0, 0, 0), layer="shake")
    # (the left hand down easy; the right one up to its glasses from where it hung, not from its side in two
    # frames)
    CL.arm(c, "L", 44, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    CL.fingers(c, "L", 44, "relaxed")
    CL.arm(c, "R", 38, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    body(c, 14, turn=4.0, tilt=-1.0, lean=-3.0)
    body(c, 21, turn=-6.0, tilt=2.0, lean=-2.0, i="in")
    body(c, 27, turn=6.0, tilt=-2.0, lean=-3.0, i="out")
    body(c, 46, turn=0.0, tilt=-3.0, lean=-3.0, x=0.006)
    squash(c, 19, 1.0)
    squash(c, 21, 0.975, i="in")
    squash(c, 26, 1.0)
    # it hears it land: a brow, a slow smile, the glasses back up
    brows(c, 36, up=-0.3, tilt=-2.0)
    brows(c, 42, up=0.9, tilt=-6.0, side="L")
    brows(c, 56, up=-0.15, tilt=-4.0)
    mouth(c, 38, shape=FLAT, width=0.2)
    mouth(c, 46, shape=SMILE, width=0.8)
    push_glasses(c, "R", 46, 0.75, approach=(0.03, 0.03, 0.02))
    push_glasses(c, "R", 49, 0.75)
    push_glasses(c, "R", 53, 0.0, i="out")
    glasses(c, 49, 0.75)
    glasses(c, 53, 0.0, i="out")
    CL.hand_on_hip(c, "R", 60)
    head(c, 46, down=-2.0, turn=4.0, tilt=4.0)
    c.event("glasses_push", 53)
    on_finger(c, 0, 9)
    fly(c, 9, 21)
    at(c, 21, 21, hit)
    free(c, 21, 60, (2.0, 1.2))
    cue(c, 21, release=(2.0, 1.2))
    follow(c, stem_gain=0.9, limb_gain=0.3)
    return c


FOOT_MID = (S.FOOT_C[0], S.FOOT_C[1] - 0.030, S.FOOT_C[2])    # the middle of the left shoe, toward its toe
FOOT_TOP = (0.0, 0.0, 0.030 + BALL_R)                          # the ball over it, whichever way the shoe turns
LOUNGE_BALL_LEG = dict(out=62.0, kick=6.0, foot_up=-50.0, foot_turn=0.0, foot_roll=0.0)
BACK = dict(lean=-6.0, tilt=-56.0, turn=12.0)    # on its back, reclined toward screen left: its bottom, and its legs, up to the right


def ball_foot_lounge():
    """Held: it lies back as on a deck chair and balances the ball on its raised foot, then kicks it away."""
    c = own_clip("ball_foot_lounge", 156, False, 2, "S B F",
                 "Out of its finger spin: it lies back as on a deck chair, the ball still spinning on its finger; "
                 "a foot comes up, sole to the sky, it drops the ball onto it and balances it there spinning, hands "
                 "behind its head, a few lazy corrections of the foot, eyes half shut, the rind gleaming; then a "
                 "lazy kick sends it off and it rocks back up onto its feet")
    toy(c, "ball", BALL_STAND)
    stand(c)
    rest_face(c)
    glasses(c, 0, 0.5)
    carry_stance(c, 0)
    fingers(c, "R", 0, "relaxed")
    # down onto its back, the ball kept on its finger
    plant_both(c, 0, w=1.0)
    plant_both(c, 14, w=1.0)
    plant_both(c, 22, w=0.0)
    LO = BACK
    z_lo = floor_z(LO["lean"], LO["tilt"], LO["turn"])
    lo = dict(lean=LO["lean"], tilt=LO["tilt"], turn=LO["turn"], z=z_lo, y=0.02, x=-0.075)
    body(c, 12, lean=-6.0, tilt=-6.0, turn=8.0, z=-0.012)
    body(c, 30, **lo)
    body(c, 118, **lo)
    head(c, 30, down=2.0, tilt=30.0)
    legs(c, 16)
    CL.lounge_legs(c, 28)
    ball_on_finger(c, 12, i="ease")
    ball_on_finger(c, 30)
    ball_on_finger(c, 44)
    CL.hands_behind_head(c, 30, side="R")
    # the foot up, sole to the sky; the ball dropped onto it
    leg(c, "L", 40, **LOUNGE_BALL_LEG)
    ball_on_finger(c, 47, ball=(CARRY[0], CARRY[1], CARRY[2] - 0.025), i="in")
    ball_on_finger(c, 50, ball=(CARRY[0] + 0.02, CARRY[1], CARRY[2] + 0.01), i="out")
    CL.hands_behind_head(c, 64, side="L")
    CL.hands_behind_head(c, 118, side="L")
    CL.hands_behind_head(c, 118, side="R")
    # balancing: lazy little corrections of the foot
    for f, (r, o) in ((66, (0.0, 0.0)), (76, (8.0, 3.0)), (86, (-7.0, -3.0)), (96, (5.0, 2.0)), (106, (0.0, 0.0))):
        kw = dict(LOUNGE_BALL_LEG)
        kw["foot_roll"] += r
        kw["out"] += o
        leg(c, "L", f, i="smooth", **kw)
    # the lazy kick
    kick = dict(LOUNGE_BALL_LEG)
    kick.update(out=50.0, kick=8.0, foot_up=-30.0)
    leg(c, "L", 112, **kick)
    kick2 = dict(LOUNGE_BALL_LEG)
    kick2.update(out=78.0, kick=8.0, foot_up=-70.0)
    leg(c, "L", 116, i="out", **kick2)
    CL.lounge_legs(c, 126)
    # up again: a rock up onto its feet
    body(c, 130, lean=-8.0, tilt=-26.0, turn=10.0, z=floor_z(-8.0, -26.0, 10.0) + 0.02, y=0.02, x=-0.05)
    body(c, 142, lean=6.0, tilt=-2.0, turn=4.0, z=-0.03)
    body(c, 150, lean=-3.0, tilt=-3.0, turn=0.0, z=0.0, x=0.006)
    # (out from behind its head down in front of its chest as it rocks up, not swung out round its sides)
    for side in ("L", "R"):
        # unlaced and lifted off the back of its head, then over its shoulder on the way down, never through it
        CL.arm_to(c, side, 120, (0.27, 0.05, 0.65), root=CL.shoulder_at(0.0, 0.50), pole=(1.0, 0.2, 0.6),
                  hand=(-0.6, 0.4, 0.3), thumb=(0.0, -0.3, 1.0), clamp=True, fingers_="relaxed")
        CL.hand_by_head(c, side, 123)
        arm_to(c, side, 127, (0.26, -0.30, 0.40), root=CL.shoulder_at(25.0, 0.45), pole=(0.75, 0.25, -0.6),
               clamp=True, fingers_="relaxed")
    relaxed_arms(c, 134)
    relaxed_arms(c, 156)
    legs(c, 140)
    plant_both(c, 136, w=0.0)
    plant_both(c, 142, w=1.0, off=(0, 0, 0))
    head(c, 118, down=2.0, tilt=30.0)
    head(c, 140, down=4.0, tilt=0.0)
    head(c, 156, down=0.0, tilt=4.0)
    squash(c, 140, 1.0)
    squash(c, 143, 0.97, i="out")
    squash(c, 150, 1.0)
    # its face: content, eyes half shut, the gleam
    gaze(c, 30, 0.6, 0.5)
    gaze(c, 66, 0.5, 0.6)
    lids(c, 66, up=0.35, low=0.08)
    lids(c, 74, up=0.7, low=0.2, shape=HAPPY)
    lids(c, 108, up=0.7, low=0.2, shape=HAPPY)
    lids(c, 112, up=0.35, low=0.08, shape=OPEN)
    fx(c, 66, blush=0.2, sheen=0.0)
    fx(c, 84, blush=0.4, sheen=0.7, i="smooth")
    fx(c, 110, blush=0.2, sheen=0.0)
    lens(c, 70, glint=0.0)
    lens(c, 84, glint=0.7, i="smooth")
    lens(c, 104, glint=0.0)
    mouth(c, 30, shape=SMILE, width=0.5)
    mouth(c, 76, shape=SMILE, width=0.85)
    mouth(c, 114, shape=POUT, open_=0.1)
    mouth(c, 124, shape=SMILE, width=0.6)
    brows(c, 30, up=0.2, tilt=0.0)
    brows(c, 76, up=0.3, tilt=2.0)
    brows(c, 120, up=-0.15, tilt=-4.0)
    glasses(c, 30, 0.5)
    glasses(c, 140, 0.5)
    glasses(c, 150, 0.0)
    # the ball: on the finger, dropped onto the sole, balanced, kicked off
    on_finger(c, 0, 50)
    fly(c, 50, 64)
    on(c, 64, 114, "foot_L", FOOT_MID, FOOT_TOP)
    free(c, 114, 156, (1.2, 2.2))
    cue(c, 114, release=(1.2, 2.2))
    follow(c, stem_gain=0.8, limb_gain=0.2)
    return c


def ball_done():
    c = own_clip("ball_done", 60, False, 2, "S B F",
                 "Done with the ball: a slow look after it over its glasses, it pushes them back up with one finger "
                 "(a ting), then a finger gun at you, a wink, pew; it blows on the fingertip: too easy")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    # a look after it over its glasses
    head(c, 10, turn=18.0, down=4.0, tilt=-4.0)
    gaze(c, 8, 0.7, -0.2)
    glasses(c, 6, 0.0)
    glasses(c, 12, 0.7)
    glasses(c, 22, 0.7)
    brows(c, 12, up=0.8, tilt=-6.0, side="L")
    mouth(c, 12, shape=SMILE, width=0.6)
    push_glasses(c, "L", 18, 0.7, head_rot=(4.0, -4.0, 18.0), approach=(0.03, 0.03, 0.02))
    push_glasses(c, "L", 21, 0.7, head_rot=(4.0, -4.0, 18.0))
    push_glasses(c, "L", 25, 0.0, head_rot=(0.0, 0.0, 0.0), i="out")
    glasses(c, 25, 0.0, i="out")
    head(c, 25, turn=0.0, down=-2.0, tilt=4.0)
    gaze(c, 24, 0.0, 0.0)
    ting(c, 25, 32)
    # the finger gun at you, a wink, pew
    aim = (0.45, -0.85, 0.15)
    CL.finger_gun(c, "R", 30, aim=aim, i="out")
    CL.finger_gun(c, "R", 34, aim=aim)
    CL.finger_gun(c, "R", 35, aim=aim, cock=34.0, i="snap")
    CL.finger_gun(c, "R", 41, aim=aim)
    # (the left hand down once the glasses are up, not snapped off them in a frame)
    CL.arm(c, "L", 32, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    CL.fingers(c, "L", 32, "relaxed")
    body(c, 30, turn=-8.0, lean=3.0, tilt=-2.0)
    squash_track(c, [(0, 1.0, "ease"), (34, 0.97, "ease"), (35, 1.03, "snap"), (40, 1.0, "ease")])
    lids(c, 33, up=1.0, side="R", shape=HAPPY)
    lids(c, 40, up=0.35, low=0.08, side="R", shape=OPEN)
    lens(c, 33, see=0.0)
    lens(c, 35, see=0.6, i="out")
    lens(c, 42, see=0.0)
    mouth(c, 30, shape=SMILE, width=0.85)
    mouth(c, 35, shape=POUT, open_=0.1, i="const")
    mouth(c, 38, shape=SMILE, width=0.85, i="const")
    # it blows on the fingertip and lets the hand fall
    arm_to(c, "R", 47, (0.10, -0.40, 0.40), root=shoulder_at(50.0, 0.46), pole=(0.6, 0.0, -0.8),
           hand=(-0.4, -0.2, 1.0), thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="gun")
    mouth(c, 47, shape=POUT, open_=0.3, i="const")
    mouth(c, 51, shape=SMILE, width=0.7, i="const")
    relaxed_arms(c, 56)
    CL.hand_on_hip(c, "L", 56)
    body(c, 52, turn=0.0, lean=-3.0, tilt=-3.0, x=0.006)
    head(c, 52, turn=0.0, tilt=4.0, down=-2.0)
    c.event("glasses_push", 25)
    c.event("ting", 25)
    c.event("pew", 35)
    follow(c, stem_gain=0.9, limb_gain=0.3)
    return c


# ================================================================ its juice
SIT = dict(lean=-9.0, tilt=2.0, turn=4.0)
SIT_Z = None


def _sit_z():
    return floor_z(SIT["lean"], SIT["tilt"], SIT["turn"]) + 0.004


def sit_body(c, f, i="ease", lean=0.0, tilt=0.0, turn=0.0):
    body(c, f, lean=SIT["lean"] + lean, tilt=SIT["tilt"] + tilt, turn=SIT["turn"] + turn,
         z=floor_z(SIT["lean"] + lean, SIT["tilt"] + tilt, SIT["turn"] + turn) + 0.004, y=0.02, i=i)


def sit_legs(c, f, i="ease"):
    leg(c, "L", f, kick=64.0, out=30.0, lift=0.015, foot_up=-22.0, foot_turn=18.0, i=i)
    leg(c, "R", f, kick=64.0, out=34.0, lift=0.015, foot_up=-22.0, foot_turn=22.0, i=i)


def prop_right(c, f, i="ease", lean=0.0):
    """Its right hand flat on the ground behind it, leaning on it."""
    arm_to(c, "R", f, (0.30, 0.14, 0.07), root=shoulder_at(-20.0, 0.42), pole=(0.8, 0.3, 0.4), hand=(0.1, 0.4, -1.0),
           thumb=(0.0, -1.0, 0.0), i=i, clamp=True, fingers_="open",
           body=dict(lean=SIT["lean"] + lean, tilt=-SIT["tilt"], turn=-SIT["turn"], z=_sit_z(), y=0.02))


def lap_left(c, f, i="ease"):
    """Its left hand resting easy on its lap."""
    arm_to(c, "L", f, (0.20, -0.26, 0.24), root=shoulder_at(25.0, 0.42), pole=(0.6, 0.1, -0.8),
           hand=(-0.4, -0.5, -0.6), thumb=(-0.2, -0.3, 1.0), i=i, clamp=True, fingers_="relaxed")


def sit_pose(c, f, i="ease"):
    sit_body(c, f, i=i)
    sit_legs(c, f, i=i)
    prop_right(c, f, i=i)
    lap_left(c, f, i=i)
    head(c, f, down=-3.0, tilt=4.0, turn=6.0, i=i)


GRAB = (JUICE_STAND - 0.006, -0.004, BOX[2] / 2 + 0.0207 * DISH_SCALE)   # over the tray's middle, a box's height
GRAB_HAND = dict(hand=(0.15, -0.15, -1.0), thumb=(-0.2, -1.0, 0.0))
LIFT_HAND = dict(hand=(-0.35, -0.25, 1.0), thumb=(-0.6, -0.8, 0.0))


def box_hand(c, f, centre, how, i="ease", root=None, fingers_="hold"):
    """Its left hand holding a box with its centre at `centre` (world)."""
    arm_to(c, "L", f, palm_for(centre, BOX_GRIP, **how), root=root or shoulder_at(58.0, 0.40),
           pole=(0.6, 0.0, -0.8), i=i, clamp=True, fingers_=fingers_, **how)


def mouth_point(down=0.0, tilt=0.0, turn=0.0, body_=None):
    """Where a box's centre goes for its straw to be at the mouth: under it and a little in front."""
    m = CL.crown_matrix(down, tilt, turn) @ Vector((-0.024, S.front_point(0.0, S.MOUTH_Z)[1] - 0.046, S.MOUTH_Z - 0.068))
    return m


def juice_notice():
    c = own_clip("juice_notice", 54, False, 2, "S B F",
                 "Its juice tray comes out: a cool glance at it and away, then a double take over its lowered "
                 "glasses, both brows up, 'oh yes'; a hair flick of the leaf and the glasses pushed back up")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    look_ = (18.0, 6.0)
    head(c, 6, turn=look_[0], down=look_[1])
    gaze(c, 4, 0.6, -0.5)
    head(c, 13, turn=-4.0, down=-2.0)
    gaze(c, 12, -0.1, 0.0)
    head(c, 18, turn=22.0, down=10.0, i="out")
    gaze(c, 17, 0.7, -0.6)
    glasses(c, 16, 0.0)
    glasses(c, 20, 1.0, i="out")
    glasses(c, 36, 1.0)
    brows(c, 16, up=-0.15, tilt=-4.0)
    brows(c, 20, up=1.0, tilt=2.0, i="out")
    brows(c, 34, up=0.4, tilt=-2.0)
    lids(c, 19, up=0.0, low=0.0)
    lids(c, 30, up=0.3, low=0.08)
    mouth(c, 20, shape=O, open_=0.3)
    mouth(c, 28, shape=SMILE, width=0.9)
    lens(c, 20, see=0.0)
    squash(c, 18, 1.0)
    squash(c, 20, 1.03, i="out")
    squash(c, 26, 1.0)
    CL.leaf_flick(c, 30)
    head(c, 30, turn=6.0, down=-6.0, tilt=6.0)
    push_glasses(c, "L", 36, 1.0, head_rot=(-6.0, 6.0, 6.0), approach=(0.03, 0.03, 0.02))
    push_glasses(c, "L", 39, 1.0, head_rot=(-6.0, 6.0, 6.0))
    push_glasses(c, "L", 44, 0.0, head_rot=(-6.0, 6.0, 6.0), i="out")
    push_glasses(c, "L", 47, 0.0, head_rot=(-6.0, 6.0, 6.0), approach=(0.03, 0.05, 0.03))
    glasses(c, 39, 1.0)
    glasses(c, 44, 0.0, i="out")
    relaxed_arms(c, 54)
    head(c, 54, turn=8.0, down=0.0, tilt=3.0)
    c.event("glasses_push", 44)
    follow(c, stem_gain=1.0, limb_gain=0.3)
    return c


def juice_settle():
    c = own_clip("juice_settle", 60, False, 2, "S B F",
                 "By its tray: a lazy look down at it, and it lowers itself onto the ground beside it, a soft plop "
                 "and a little bounce, legs stretched out and crossed at the ankles, leaning back on its right hand; "
                 "a long contented sigh")
    toy(c, "box", JUICE_STAND)
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    plant_both(c, 0, w=1.0)
    plant_both(c, 12, w=1.0)
    plant_both(c, 22, w=0.0)
    head(c, 8, down=12.0, turn=12.0)
    gaze(c, 6, 0.5, -0.6)
    body(c, 14, lean=4.0, z=-0.015)
    body(c, 24, lean=-4.0, tilt=1.0, turn=2.0, z=_sit_z() + 0.01, y=0.01, i="in")
    sit_body(c, 30, i="out", lean=2.0)
    sit_body(c, 36)
    legs(c, 16)
    sit_legs(c, 26)
    prop_right(c, 26)
    lap_left(c, 30)
    head(c, 30, down=-6.0, tilt=4.0, turn=6.0)
    squash(c, 24, 1.0)
    squash(c, 26, 0.95, i="out")
    squash(c, 34, 1.0)
    squash_track(c, [(0, 1.0, "ease"), (34, 1.0, "ease"), (44, 1.03, "smooth"), (56, 1.0, "smooth")])
    sit_pose(c, 60)
    mouth(c, 36, shape=O, open_=0.2)
    mouth(c, 50, shape=SMILE, width=0.75)
    lids(c, 38, up=0.8, low=0.1, shape=HAPPY)
    lids(c, 54, up=0.35, low=0.08, shape=OPEN)
    brows(c, 38, up=0.3, tilt=2.0)
    brows(c, 56, up=-0.15, tilt=-4.0)
    at(c, 0, 60, Vector((JUICE_STAND, 0.0, 0.0)) + Vector(BOX_SPOTS[2]))
    follow(c, stem_gain=0.9, limb_gain=0.3)
    return c


def _take_box(c, f_reach, f_take, f_up):
    """From its sitting pose: the left hand to the tray, a box taken (the hold), brought up."""
    sit_body(c, f_reach, tilt=10.0, lean=2.0)
    head(c, f_reach, down=10.0, turn=16.0, tilt=-2.0)
    box_hand(c, f_take - 4, Vector(GRAB) + Vector((0.0, 0.0, 0.03)), GRAB_HAND, fingers_="open",
             root=shoulder_at(10.0, 0.40))
    box_hand(c, f_take, GRAB, GRAB_HAND, fingers_="open", root=shoulder_at(10.0, 0.40), i="in")
    box_hand(c, f_take + 3, GRAB, GRAB_HAND, root=shoulder_at(10.0, 0.40))
    sit_body(c, f_up)
    cue(c, f_take, hold=True)
    at(c, 0, f_take, GRAB)


def juice_sip():
    c = own_clip("juice_sip", 112, False, 2, "S B F",
                 "Sitting by its tray: it takes a juice box without looking, sips it through the straw, the cheeks "
                 "working (sip); lowers it with a long satisfied 'ahh', head back, eyes shut, the rind gleaming; one "
                 "more pull: empty, a long slurp, the cheeks sucked in (sip_2); it peers at the box over its "
                 "glasses, crumples it in its fist and opens its hand: gone; leans back on its hand again")
    toy(c, "box", JUICE_STAND)
    stand(c, w=0.0)
    rest_face(c)
    sit_pose(c, 0)
    glasses(c, 0, 0.0)
    _take_box(c, 8, 18, 26)
    # to its mouth
    hr = (8.0, 2.0, 4.0)
    m = mouth_point(*hr)
    box_hand(c, 30, m, LIFT_HAND)
    box_hand(c, 44, m, LIFT_HAND)
    head(c, 30, down=hr[0], tilt=hr[1], turn=hr[2])
    head(c, 44, down=hr[0], tilt=hr[1], turn=hr[2])
    mouth(c, 30, shape=POUT, open_=0.15, i="const")
    for f in range(33, 43, 4):
        squash(c, f, 0.985, i="smooth")
        squash(c, f + 2, 1.0, i="smooth")
    lids(c, 32, up=0.6, low=0.1)
    # 'ahh'
    box_hand(c, 52, Vector((0.24, -0.30, 0.22)), LIFT_HAND)
    head(c, 52, down=-14.0, tilt=6.0, turn=2.0)
    mouth(c, 50, shape=OPEN_SMILE, open_=0.45, width=0.6)
    lids(c, 50, up=1.0, shape=HAPPY)
    fx(c, 48, blush=0.15, sheen=0.0)
    fx(c, 56, blush=0.4, sheen=0.85, i="smooth")
    fx(c, 70, blush=0.2, sheen=0.0)
    lens(c, 50, glint=0.0)
    lens(c, 56, glint=0.7)
    lens(c, 66, glint=0.0)
    squash_track(c, [(0, 1.0, "ease"), (46, 1.0, "ease"), (54, 1.035, "smooth"), (60, 1.0, "smooth"),
                     (66, 1.0, "ease"), (69, 1.03, "smooth"), (71, 0.99, "smooth"), (73, 1.03, "smooth"),
                     (76, 1.0, "ease")])
    # one more pull: the slurp
    box_hand(c, 62, m, LIFT_HAND)
    box_hand(c, 76, m, LIFT_HAND)
    head(c, 62, down=hr[0], tilt=hr[1], turn=hr[2])
    head(c, 76, down=hr[0], tilt=hr[1], turn=hr[2])
    mouth(c, 62, shape=POUT, open_=0.05, width=-0.4, i="const")
    lids(c, 62, up=0.35, low=0.08, shape=OPEN, i="const")
    # peered at over the glasses, empty; crumpled in its fist; the hand opens: gone
    out_ = Vector((0.30, -0.36, 0.30))
    box_hand(c, 84, out_, LIFT_HAND)
    head(c, 84, down=12.0, tilt=-6.0, turn=12.0)
    glasses(c, 78, 0.0)
    glasses(c, 84, 1.0)
    glasses(c, 100, 1.0)
    glasses(c, 106, 0.0, i="out")
    gaze(c, 84, 0.4, -0.5)
    brows(c, 84, up=0.9, tilt=-6.0, side="L")
    mouth(c, 84, shape=FLAT, width=0.2, i="const")
    box_hand(c, 90, out_ + Vector((0.0, 0.0, 0.006)), LIFT_HAND, fingers_="hold")
    box_hand(c, 92, out_, LIFT_HAND, fingers_="fist", i="snap")
    box_hand(c, 98, out_ + Vector((0.01, -0.02, 0.02)), dict(hand=(0.1, -0.5, 1.0), thumb=(-0.9, -0.3, 0.0)),
             fingers_="spread", i="out")
    mouth(c, 98, shape=SMILE, width=0.85)
    brows(c, 100, up=0.6, tilt=-4.0)
    gaze(c, 100, 0.0, 0.0)
    head(c, 100, down=0.0, tilt=6.0, turn=4.0)
    sit_pose(c, 112)
    c.event("sip", 34)
    c.event("sip_2", 68)
    in_palm(c, 22, 92)
    fly(c, 18, 22, g=0.0)
    at(c, 92, 112, (JUICE_STAND, 0.0, -0.2))
    cue(c, 92, eat=True)
    follow(c, stem_gain=0.8, limb_gain=0.2)
    return c


def juice_toast():
    c = own_clip("juice_toast", 112, False, 2, "S B F",
                 "Sitting by its tray: it takes a box and raises it to you, cheers, a nod and a wink; then it leans "
                 "back on its elbow, face to the sun, and drinks it in one long pull, eyes shut, the lenses glinting; "
                 "the last slurp, a crumple in its fist, and it sits up again, smiling")
    toy(c, "box", JUICE_STAND)
    stand(c, w=0.0)
    rest_face(c)
    sit_pose(c, 0)
    glasses(c, 0, 0.0)
    _take_box(c, 8, 18, 26)
    # cheers
    cheers = Vector((0.26, -0.40, 0.42))
    box_hand(c, 32, cheers, LIFT_HAND)
    box_hand(c, 36, cheers + Vector((0.0, -0.01, 0.025)), LIFT_HAND, i="out")
    box_hand(c, 42, cheers, LIFT_HAND)
    head(c, 32, down=-4.0, tilt=6.0, turn=0.0)
    nod(c, 34, amp=8.0, dur=8)
    gaze(c, 30, 0.0, 0.0)
    lids(c, 36, up=1.0, side="R", shape=HAPPY)
    lids(c, 42, up=0.35, low=0.08, side="R", shape=OPEN)
    lens(c, 34, see=0.0)
    lens(c, 37, see=0.6, i="out")
    lens(c, 44, see=0.0)
    mouth(c, 32, shape=SMILE, width=0.9)
    brows(c, 34, up=0.8, tilt=-4.0, side="L")
    ting(c, 35, 42)
    # back on its elbow, one long pull, face to the sun
    sit_body(c, 52, lean=-10.0)
    sit_body(c, 80, lean=-10.0)
    prop_right(c, 52, lean=-10.0)
    prop_right(c, 80, lean=-10.0)
    hr = (-10.0, 4.0, 2.0)
    m = mouth_point(*hr)
    box_hand(c, 52, m, LIFT_HAND)
    box_hand(c, 80, m, LIFT_HAND)
    head(c, 52, down=hr[0], tilt=hr[1], turn=hr[2])
    head(c, 80, down=hr[0], tilt=hr[1], turn=hr[2])
    mouth(c, 52, shape=POUT, open_=0.15, i="const")
    lids(c, 54, up=1.0, shape=HAPPY)
    lids(c, 82, up=0.35, low=0.08, shape=OPEN)
    fx(c, 52, blush=0.15, sheen=0.0)
    fx(c, 66, blush=0.35, sheen=0.8, i="smooth")
    fx(c, 84, blush=0.15, sheen=0.0)
    lens(c, 56, glint=0.0)
    lens(c, 66, glint=0.75, i="smooth")
    lens(c, 80, glint=0.0)
    for f in range(56, 72, 5):
        squash(c, f, 0.985, i="smooth")
        squash(c, f + 2, 1.0, i="smooth")
    squash_track(c, [(0, 1.0, "ease"), (73, 1.0, "ease"), (76, 1.03, "smooth"), (78, 0.99, "smooth"),
                     (80, 1.03, "smooth"), (83, 1.0, "ease")])
    mouth(c, 74, shape=POUT, open_=0.05, width=-0.4, i="const")
    # crumpled, the hand opens: gone
    out_ = Vector((0.28, -0.34, 0.30))
    sit_body(c, 90)
    prop_right(c, 90)
    box_hand(c, 88, out_, LIFT_HAND)
    box_hand(c, 91, out_, LIFT_HAND, fingers_="fist", i="snap")
    box_hand(c, 97, out_ + Vector((0.01, -0.02, 0.02)), dict(hand=(0.1, -0.5, 1.0), thumb=(-0.9, -0.3, 0.0)),
             fingers_="spread", i="out")
    head(c, 90, down=4.0, tilt=2.0, turn=8.0)
    mouth(c, 88, shape=SMILE, width=0.85)
    sit_pose(c, 112)
    c.event("sip", 56)
    c.event("sip_2", 76)
    c.event("ting", 35)
    in_palm(c, 22, 91)
    fly(c, 18, 22, g=0.0)
    at(c, 91, 112, (JUICE_STAND, 0.0, -0.2))
    cue(c, 91, eat=True)
    follow(c, stem_gain=0.8, limb_gain=0.2)
    return c


def juice_done():
    c = own_clip("juice_done", 84, False, 2, "S B F",
                 "The tray empty: two pats on its belly, a long contented sigh; it rocks up onto its feet, pushes "
                 "its glasses up with one finger (a ting) and a shaka at you")
    toy(c, "box", JUICE_STAND)
    stand(c, w=0.0)
    rest_face(c)
    sit_pose(c, 0)
    glasses(c, 0, 0.0)
    pat = dict(hand=(-0.6, -0.5, -0.4), thumb=(-0.2, -0.3, 1.0))
    for f, z in ((8, 0.30), (11, 0.27), (14, 0.30), (17, 0.27), (22, 0.29)):
        arm_to(c, "L", f, (0.17, -0.31, z), root=shoulder_at(30.0, 0.40), pole=(0.6, 0.1, -0.8), clamp=True,
               fingers_="open", i="smooth", **pat)
    squash_track(c, [(0, 1.0, "ease"), (22, 1.0, "ease"), (30, 1.035, "smooth"), (40, 1.0, "smooth")])
    mouth(c, 10, shape=SMILE, width=0.8)
    mouth(c, 26, shape=O, open_=0.2)
    mouth(c, 40, shape=SMILE, width=0.75)
    lids(c, 24, up=1.0, shape=HAPPY)
    lids(c, 40, up=0.35, low=0.08, shape=OPEN)
    fx(c, 24, blush=0.4)
    fx(c, 44, blush=0.15)
    # a rock up onto its feet
    sit_body(c, 40)
    lap_left(c, 30)
    prop_right(c, 40)
    sit_legs(c, 40)
    body(c, 48, lean=-14.0, tilt=0.0, turn=4.0, z=_sit_z() + 0.02, y=0.02)
    body(c, 56, lean=8.0, tilt=-1.0, turn=2.0, z=-0.04)
    body(c, 62, lean=-3.0, tilt=-3.0, turn=0.0, z=0.0, x=0.006)
    legs(c, 54)
    plant_both(c, 0, w=0.0)
    plant_both(c, 50, w=0.0)
    plant_both(c, 56, w=1.0, off=(0, 0, 0))
    relaxed_arms(c, 50)
    relaxed_arms(c, 60)
    head(c, 48, down=6.0, tilt=0.0)
    head(c, 60, down=0.0, tilt=4.0)
    squash(c, 55, 1.0)
    squash(c, 58, 0.97, i="out")
    squash(c, 64, 1.0)
    push_glasses(c, "L", 60, 0.0, approach=(0.03, 0.03, 0.02))
    push_glasses(c, "L", 63, 0.0, press=0.006)
    push_glasses(c, "L", 67, 0.0)
    ting(c, 63, 70)
    relaxed_arms(c, 72)
    arm_to(c, "R", 72, (0.30, -0.28, 0.46), root=shoulder(0.05, 0.05, 0.0), pole=(0.5, 0.2, -0.8),
           hand=(0.2, -0.3, 1.0), thumb=(-0.9, -0.3, 0.0), clamp=True, fingers_="shaka")
    for f, a in ((74, 1.0), (77, -1.0), (80, 0.0)):
        c.k("hand_R", f, rot=(0.0, 14.0 * a, 0.0), i="smooth", layer="shake")
    c.k("hand_R", 0, rot=(0, 0, 0), layer="shake")
    relaxed_arms(c, 84)
    nod(c, 74, amp=7.0, dur=9)
    c.event("glasses_push", 63)
    c.event("ting", 63)
    at(c, 0, 84, (JUICE_STAND, 0.0, -0.2))
    follow(c, stem_gain=0.9, limb_gain=0.3)
    return c


TOYS = [ball_notice, ball_flick_up, ball_headers, ball_backhand, ball_foot_lounge, ball_done, juice_notice,
        juice_settle, juice_sip, juice_toast, juice_done]


# ================================================================ its play book (melow.play.json)
BOOK = {
    "beach_ball": {
        "notice": ("ball_notice", "a look at it over its glasses, a snap at it"),
        "approach": {"stand_m": BALL_STAND, "face": "toward"},
        # the flick puts the ball on its finger (free to held); each act after it sends it off (held to free):
        # an even number of rounds ends with it loose, for the finish
        "acts": [("ball_flick_up", "flicked up off its toe onto its fingertip, spun", 1.0, "free"),
                 ("ball_headers", "lazy headers, hands on its hips", 1.2, "held"),
                 ("ball_backhand", "a no-look backhand", 1.0, "held"),
                 ("ball_foot_lounge", "lying back, balanced on its foot, kicked off", 0.8, "held")],
        "rounds": [4, 4],
        "finish": ("ball_done", "a look after it, a ting, a finger gun at you"),
        "give_up": ("hands_behind_head", "not worth it: it kicks back, hands behind its head"),
    },
    "juice": {
        "notice": ("juice_notice", "a double take over its glasses"),
        "approach": {"stand_m": JUICE_STAND, "face": "toward"},
        "settle": ("juice_settle", "sits down by its tray"),
        "acts": [("juice_sip", "a sip, an 'ahh', a slurp, crumpled", 1.0, "free"),
                 ("juice_toast", "cheers to you, one long pull lying back", 1.0, "free")],
        "rounds": [3, 3],
        "finish": ("juice_done", "two pats on its belly, up, a shaka"),
    },
}


def play_book(clips):
    """melow.play.json from the built clips: each beat its clip, each cue where the clip has the toy."""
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
    return {"about": "Melow's own play with its toys (docs/melow.md, \"Its play\"), written by its build "
                     "(tools/blender/melow_clips_toys.py): each cue's at_m is where the clip has the toy then",
            "toys": toys}
