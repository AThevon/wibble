"""Melow's idle scenes among the fidgets (docs/melow.md, "Its idle scenes"): little acts it plays now and then while
it rests, each played once out of its rest pose (idle_breathe's: the weight on its right hip, the right hand flat on
it, the left arm hanging easy) and back into it, in place, so the mixer's crossfades in and out never pop."""

import math

import numpy as np
from mathutils import Vector

import creature_anim as CA
import melow_clips as CL
import melow_spec as S
from melow_clips import (CLOSED, FLAT, HAPPY, O, OPEN, OPEN_SMILE, POUT, SMILE, WIDE,  # noqa: F401
                         _frame, arm, arm_to, attach, body, bridge_point, brow_raise, brows, chill, fingers,
                         crown_matrix, fingertip, follow, fx, gaze, glasses, glasses_matrix, hand_on_hip, head, leaf,
                         lens, lids, mouth,
                         nod, own_clip, push_glasses, rest_face, shoulder, shoulder_at, squash, squash_track, stance,
                         stand, stem, ting, toe_tap)


# ================================================================ its rest, in and out
def idle_arms(c, f, i="ease", side="both"):
    """idle_breathe's arms: the right hand flat on its hip, the left hanging easy."""
    if side in ("both", "R"):
        hand_on_hip(c, "R", f, i=i)
    if side in ("both", "L"):
        arm(c, "L", f, raise_=8.0, fwd=-6.0, elbow=16.0, wrist=10.0, i=i)
        fingers(c, "L", f, "relaxed", i=i)


def idle_pose(c, f, i="ease"):
    """idle_breathe's frame 0: its stance, its arms, its everyday face, the glasses on."""
    stance(c, f, i=i)
    body(c, f, turn=0.0, y=0.0, z=0.0, i=i)
    head(c, f, turn=0.0, i=i)
    idle_arms(c, f, i=i)
    glasses(c, f, 0.0, i=i)


def start(c):
    stand(c)
    rest_face(c)
    idle_pose(c, 0)
    chill(c, 0)
    gaze(c, 0, 0.05, 0.0)


def finish(c, f):
    """Back in its rest pose from frame f to the end, held, its face its everyday one."""
    idle_pose(c, f)
    idle_pose(c, c.N)
    chill(c, f)
    gaze(c, f, 0.05, 0.0)
    fx(c, f, blush=0.15, sheen=0.0)
    lens(c, f, glint=0.0, see=0.0)


# ================================================================ the glasses carried in its left hand
HEAD_STANCE = (-2.0, 4.0, 0.0)    # stance's head (down, tilt, turn): where the glasses are when it takes them


def _grab(head_rot=HEAD_STANCE):
    """push_glasses' left hand on the bridge (down 0): the fingertip, the palm, the hand's way and its thumb's."""
    tip = Vector(bridge_point(0.0, head_rot, off=(0.0, -0.006, -0.006)))
    hd = Vector(CL.PUSH_HAND).normalized()
    thumb = Vector(CL.PUSH_THUMB).normalized()
    palm = tip - _frame(hd, thumb) @ fingertip(None, "index")
    return tip, palm, hd, thumb


def carry(c, f, to, rot=(0.0, 0.0, 0.0), root=None, pole=CL.PUSH_POLE, i="ease", fingers_="pinch"):
    """The left hand holding the glasses by the bridge, the glasses moved rigidly from where they sit on its face:
    the bridge (the fingertip) to `to` in the body's rest frame, turned `rot` (lean, tilt, turn) about it."""
    tip, palm, hd, thumb = _grab()
    Q = CA.world_rot_matrix(rot)
    p = Vector(to) + Q @ (palm - tip)
    arm_to(c, "L", f, tuple(p), root=root if root is not None else CL.PUSH_ROOT, pole=pole,
           hand=tuple(Q @ hd), thumb=tuple(Q @ thumb), i=i, fingers_=fingers_)


# ================================================================ the scenes
def _held(to, rot, uv):
    """A point of its glasses' left lens, its back surface (x, z at rest), as carry(to, rot) holds them."""
    tip, _, _, _ = _grab()
    x, z = uv
    p = Vector((x, S.glasses_back_y(x, z), z))
    p = Vector(crown_matrix(*HEAD_STANCE) @ glasses_matrix(0.0) @ p)
    return Vector(to) + CA.world_rot_matrix(rot) @ (p - tip)


def _wipe_hand(c, f, p, approach=0.0, i="ease", fingers_="open"):
    """The right hand's fingertips on a point p of the lens it holds turned round (its back toward you), the palm
    to it, the fingers up; `approach` holds them that far off it toward you."""
    hd = Vector((-0.3, 0.8, 1.0)).normalized()        # the fingers turned back to the lens: the palm well before it
    thumb = Vector((1.0, 0.2, 0.0))
    tip = Vector((-p.x, p.y - 0.022 - approach, p.z))
    palm = tip - _frame(hd, thumb) @ fingertip(None, "middle")
    arm_to(c, "R", f, tuple(palm), root=shoulder_at(50.0, 0.44, 0.016), pole=(0.3, -0.85, -0.45), hand=tuple(hd),
           thumb=tuple(thumb), i=i, clamp=True, fingers_=fingers_)


def blink(c, f, base=0.35, dur=5):
    lids(c, f, up=base, i="in")
    lids(c, f + 2, up=1.0, i="out")
    lids(c, f + dur, up=base)


def shades_polish():
    c = own_clip("shades_polish", 152, False, 2, "S B F",
                 "Takes its shades off by the bridge, turning them round in its hand (its eyes show, blinking at "
                 "the light), huffs on the lenses and wipes them clean with the fingertips of its other hand in slow "
                 "circles; holds them out at arm's length to look them "
                 "over, a glint and a ting: spotless; slides them back on and a finger pushes them home "
                 "(glasses_push), a smug little nod")
    start(c)
    tip0, _, _, _ = _grab()
    off_face = tuple(tip0 + Vector((0.0, -0.045, -0.03)))
    # turned over in its hand as they come off, the temples swung up over its head (clear of the melon) and on round
    # until they point at you; upside down, their front turned to it: what it huffs on and wipes
    flip = 180.0
    huff = (0.05, -0.39, 0.40)
    huff_rot = (flip - 6.0, 0.0, 0.0)
    wipe = (0.05, -0.39, 0.38)
    wipe_rot = (flip, 0.0, 0.0)
    look_at = (0.10, -0.34, 0.45)
    look_rot = (flip + 6.0, 4.0, -5.0)
    out = dict(root=shoulder_at(40.0, 0.46, 0.016), pole=(0.8, -0.2, -0.6))
    # the left hand comes up, a finger and thumb on the bridge
    push_glasses(c, "L", 9, 0.0, head_rot=HEAD_STANCE, approach=(0.04, 0.05, 0.04))
    push_glasses(c, "L", 14, 0.0, head_rot=HEAD_STANCE)
    fingers(c, "L", 14, "pinch")
    # off: forward off its nose, turned round, down in front of its mouth: a huff
    carry(c, 19, off_face, i="in")
    carry(c, 23, tuple(Vector(off_face) + Vector((0.03, -0.05, 0.0))), rot=(90.0, 0.0, 0.0))
    carry(c, 28, huff, rot=huff_rot)
    carry(c, 40, huff, rot=huff_rot)
    carry(c, 44, tuple(Vector(huff) + Vector((0.0, 0.0, 0.015))), rot=huff_rot)
    # held low before its chest, wiped clean by the other hand's fingertips in slow circles
    carry(c, 52, wipe, rot=wipe_rot)
    carry(c, 92, wipe, rot=wipe_rot)
    lc = _held(wipe, wipe_rot, (S.LENS_X, S.GL_Z - 0.028))      # (upside down: over the lens's middle)
    _wipe_hand(c, 48, lc, approach=0.04, fingers_="relaxed")
    _wipe_hand(c, 54, lc)
    for k, f in enumerate(range(58, 84, 5)):
        a = k * math.pi * 2.0 / 3.0
        _wipe_hand(c, f, lc + Vector((0.022 * math.cos(a), 0.0, 0.016 * math.sin(a))), i="smooth")
    _wipe_hand(c, 87, lc)
    _wipe_hand(c, 91, lc, approach=0.06)
    arm_to(c, "R", 96, (0.36, -0.20, 0.33), root=shoulder(0.03, 0.0, 0.0), pole=(0.7, 0.2, -0.7), fingers_="relaxed")
    hand_on_hip(c, "R", 102)
    # held out at arm's length, looked over
    carry(c, 102, look_at, rot=look_rot, i="ease", **out)
    carry(c, 113, look_at, rot=(flip + 4.0, 2.0, -8.0), **out)
    # back on in one smooth move, turned back round, and the finger pushes them home
    carry(c, 116, (0.07, -0.41, 0.48), rot=(flip, 0.0, 0.0))
    carry(c, 119, tuple(Vector(off_face) + Vector((0.03, -0.05, 0.0))), rot=(90.0, 0.0, 0.0))
    carry(c, 122, off_face)
    push_glasses(c, "L", 125, 0.0, head_rot=HEAD_STANCE)
    fingers(c, "L", 125, "pinch")
    push_glasses(c, "L", 128, 0.0, head_rot=HEAD_STANCE, press=0.005)
    push_glasses(c, "L", 132, 0.0, head_rot=HEAD_STANCE, approach=(0.03, 0.04, 0.03))
    glasses(c, 14, 0.0)
    glasses(c, 125, 0.0)
    attach(c, "glasses", "L", 14, 125, blend_out=4)
    finish(c, 146)
    # the head and the body
    head(c, 14, down=-2.0, tilt=4.0)
    head(c, 28, down=6.0, tilt=2.0, turn=-3.0)
    head(c, 46, down=8.0, tilt=0.0)
    head(c, 58, down=16.0, tilt=-6.0, turn=4.0)
    head(c, 92, down=16.0, tilt=-4.0, turn=4.0)
    head(c, 104, down=-2.0, tilt=8.0, turn=16.0)
    head(c, 113, down=-2.0, tilt=6.0, turn=12.0)
    head(c, 117, down=-2.0, tilt=5.0, turn=2.0)
    head(c, 124, down=-2.0, tilt=4.0)
    body(c, 44, tilt=-2.0, lean=2.0, x=0.004)
    body(c, 58, tilt=-1.0, lean=5.0, turn=4.0, x=0.002)
    body(c, 92, tilt=-1.0, lean=5.0, turn=4.0, x=0.002)
    body(c, 104, tilt=-5.0, lean=-5.0, turn=6.0, x=0.008)
    body(c, 113, tilt=-5.0, lean=-5.0, turn=5.0, x=0.008)
    body(c, 117, tilt=-4.0, lean=-4.0, turn=1.0, x=0.007)
    body(c, 126, tilt=-3.0, lean=-3.0, x=0.006)
    # its face: bare eyes once the glasses are off, a blink at the light; the huff; the look over
    gaze(c, 20, 0.0, -0.3)
    lids(c, 20, up=0.3, low=0.08)
    blink(c, 23, 0.3)
    gaze(c, 30, 0.0, -0.55)
    lids(c, 40, up=0.45, low=0.1)
    gaze(c, 56, -0.1, -0.85)
    lids(c, 56, up=0.5, low=0.1)
    blink(c, 76, 0.5)
    gaze(c, 100, 0.75, -0.05)
    lids(c, 100, up=0.25, low=0.05)
    blink(c, 111, 0.25)
    gaze(c, 120, 0.05, 0.0)
    squash_track(c, [(0, 1.0, "ease"), (34, 1.0, "ease"), (41, 1.045, "ease"), (46, 0.97, "out"), (54, 1.0, "ease"),
                     (126, 1.0, "ease"), (128, 0.985, "out"), (134, 1.0, "ease")])
    mouth(c, 30, shape=SMILE, width=0.3)
    mouth(c, 40, shape=O, open_=0.1, width=-0.2)
    mouth(c, 44, shape=O, open_=0.6, width=0.2, i="out")
    mouth(c, 52, shape=POUT, open_=0.05, width=0.0)
    mouth(c, 92, shape=POUT, open_=0.05, width=0.0)
    mouth(c, 104, shape=SMILE, width=0.55)
    mouth(c, 112, shape=SMILE, width=0.85, i="smooth")
    brows(c, 20, up=0.4, tilt=-2.0)
    brows(c, 56, up=0.1, tilt=-6.0)
    brows(c, 108, up=1.0, tilt=-8.0, side="L")
    brows(c, 108, up=0.2, tilt=-4.0, side="R")
    brows(c, 124, up=-0.15, tilt=-4.0)
    lens(c, 100, glint=0.0)
    lens(c, 108, glint=1.0, i="out")
    lens(c, 118, glint=0.0)
    ting(c, 128, 134)
    nod(c, 131, amp=6.0, dur=9)
    fx(c, 108, blush=0.25, sheen=0.4)
    fx(c, 124, blush=0.15, sheen=0.0)
    c.event("ting", 108)
    c.event("glasses_push", 128)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def _belly(x, z, out=0.02, lift=0.0):
    """A palm on (out > 0.019: over) the front of its belly at (x, z), authored for the left side: the palm's centre
    and the rind's outward normal there."""
    p = Vector(S.front_point(x, z))
    n = Vector(tuple(S.body_normal(np.array(tuple(p)))))
    return p + n * out + Vector((0.0, 0.0, lift)), n


def belly_bongos():
    c = own_clip("belly_bongos", 120, False, 2, "S B F",
                 "Plays bongos on its own belly, eyes shut, to a beat only it hears: lazy slaps one hand then the "
                 "other, the melon jiggling under each, the head bobbing, a toe tapping; a quick fill, ba-dum, and "
                 "a cymbal flick of the right hand up by its head (finger_snap): tss. One eye opens: you heard that")
    start(c)
    beats = [(20, "L"), (30, "R"), (35, "L"), (45, "R"), (55, "L"), (60, "R"),
             (68, "L"), (71, "R"), (74, "L"), (77, "R"), (82, "L"), (86, "R")]
    spot = (0.105, 0.30)
    hit_pose = dict(pole=(0.6, 0.1, -0.8), hand=(-1.0, -0.3, -0.45), thumb=(0.0, -0.3, 1.0), fingers_="open")
    up_pose = dict(pole=(0.6, 0.1, -0.8), hand=(-0.7, -0.6, 0.35), thumb=(0.0, -0.3, 1.0), fingers_="open")
    lo_pose = dict(pole=(0.6, 0.1, -0.8), hand=(-0.9, -0.45, -0.1), thumb=(0.0, -0.3, 1.0), fingers_="open")
    root = shoulder_at(42.0, 0.42)
    for side in ("L", "R"):
        p, _ = _belly(*spot, out=0.08, lift=0.045)
        arm_to(c, side, 13, tuple(p), root=root, **up_pose)
    last = {"L": 13, "R": 13}
    for f, side in beats:
        big = f < 64 or f >= 82
        hov, _ = _belly(*spot, out=0.10 if big else 0.06, lift=0.07 if big else 0.03)
        hit, _ = _belly(*spot, out=0.021)
        up_f = max(last[side] + 2, f - (5 if big else 2))
        arm_to(c, side, up_f, tuple(hov), root=root, i="in", **(up_pose if big else lo_pose))
        arm_to(c, side, f, tuple(hit), root=root, i="out", **hit_pose)
        reb, _ = _belly(*spot, out=0.05 if big else 0.04, lift=0.025 if big else 0.015)
        arm_to(c, side, f + 3, tuple(reb), root=root, **(up_pose if big else lo_pose))
        last[side] = f + 3
    # the cymbal: the right hand flicked up and out by its head, the fingers spread; held, and lowered easy
    arm_to(c, "R", 93, (0.37, -0.20, 0.47), root=shoulder(0.03, 0.05, 0.0), pole=(0.5, 0.4, -0.7),
           hand=(0.4, -0.3, 1.0), thumb=(-1.0, -0.3, 0.0), fingers_="relaxed", i="in")
    arm_to(c, "R", 98, (0.40, -0.18, 0.56), root=shoulder(0.03, 0.06, 0.0), pole=(0.5, 0.4, -0.7),
           hand=(0.5, -0.2, 1.0), thumb=(-1.0, -0.3, 0.0), fingers_="spread", i="snap")
    arm_to(c, "R", 106, (0.40, -0.18, 0.55), root=shoulder(0.03, 0.06, 0.0), pole=(0.5, 0.4, -0.7),
           hand=(0.5, -0.2, 1.0), thumb=(-1.0, -0.3, 0.0), fingers_="spread")
    arm_to(c, "R", 111, (0.37, -0.10, 0.36), root=shoulder(0.0, 0.02, 0.0), pole=(0.6, 0.3, -0.7),
           fingers_="relaxed")
    p, _ = _belly(*spot, out=0.05, lift=0.02)
    arm_to(c, "L", 98, tuple(p), root=root, **up_pose)
    hand_on_hip(c, "R", 115)
    finish(c, 115)
    # the jiggle under each slap, the head bobbing with the groove
    sq = [(0, 1.0, "ease"), (14, 1.0, "ease")]
    for f, _ in beats:
        sq += [(f, 0.965, "snap"), (f + 2, 1.015, "ease"), (f + 4, 1.0, "ease")]
    sq += [(96, 1.0, "ease"), (98, 1.045, "snap"), (104, 1.0, "ease")]
    dedup = {}
    for f, s_, i in sq:
        dedup[f] = (f, s_, i)
    squash_track(c, [dedup[f] for f in sorted(dedup)])
    head(c, 0, down=0.0, layer="nod")
    for f, _ in beats[:6]:
        head(c, f - 3, down=0.0, i="smooth", layer="nod")
        head(c, f + 1, down=6.0, i="smooth", layer="nod")
    head(c, 64, down=0.0, i="smooth", layer="nod")
    head(c, 98, down=-6.0, i="snap", layer="nod")
    head(c, 106, down=0.0, layer="nod")
    body(c, 0, tilt=0.0, layer="roll")
    for f, side in beats:
        body(c, f, tilt=1.8 if side == "L" else -1.8, i="smooth", layer="roll")
    body(c, 94, tilt=0.0, layer="roll")
    body(c, 14, lean=3.0, tilt=-2.0, x=0.004)
    body(c, 89, lean=4.0, tilt=-2.0, x=0.004)
    body(c, 99, lean=-4.0, tilt=-5.0, x=0.006)
    head(c, 14, down=4.0, tilt=2.0)
    head(c, 89, down=6.0, tilt=0.0)
    head(c, 99, down=-4.0, tilt=7.0)
    c.k("foot_L", 0, rot=(0, 0, 0), layer="tap")
    for f in (18, 43, 66):
        toe_tap(c, "L", f, 14.0, dur=8)
    lids(c, 14, up=1.0, shape=HAPPY, i="const")
    mouth(c, 16, shape=POUT, open_=0.05, width=0.0)
    mouth(c, 66, shape=O, open_=0.2, width=0.0, i="smooth")
    mouth(c, 98, shape=OPEN_SMILE, open_=0.3, width=0.6, i="const")
    mouth(c, 103, shape=SMILE, width=0.75)
    lids(c, 104, side="L", up=0.3, shape=OPEN, i="const")
    lids(c, 110, up=0.35, shape=OPEN, i="const")
    lens(c, 100, see=0.0)
    lens(c, 102, see=0.35)
    lens(c, 110, see=0.0)
    brows(c, 16, up=0.3, tilt=-2.0)
    brows(c, 98, up=0.9, tilt=-6.0, i="snap")
    brows(c, 100, up=1.0, tilt=-8.0, side="L")
    brows(c, 100, up=-0.2, tilt=-4.0, side="R")
    fx(c, 60, blush=0.3)
    c.event("finger_snap", 98)
    follow(c, stem_gain=1.0, limb_gain=0.0)
    return c


def doze_catch():
    c = own_clip("doze_catch", 150, False, 2, "S F",
                 "Nods off standing: its lids sink, its head dips and comes back, then lolls to its side for good, "
                 "the hands slide off its hip, the glasses slip down its nose, a snore; it jolts awake, eyes wide "
                 "over the frame, the leaf flicked up; a look one way and the other (nobody saw), a finger pushes the "
                 "glasses home (glasses_push, a ting) and a slow nod: meant that")
    start(c)
    # the first dip, half caught
    head(c, 8, down=-2.0, tilt=4.0)
    head(c, 30, down=5.0, tilt=-4.0, i="in")
    head(c, 38, down=3.0, tilt=3.0)
    lids(c, 8, up=0.35, low=0.08)
    lids(c, 28, up=0.8, low=0.1)
    lids(c, 37, up=0.55, low=0.1)
    # the second, for good: the hand slides off its hip, the glasses slip, the leaf droops
    head(c, 44, down=3.0, tilt=3.0)
    head(c, 68, down=7.0, tilt=-14.0, i="in")
    head(c, 72, down=7.5, tilt=-15.0)
    lids(c, 46, up=0.6, low=0.1)
    lids(c, 62, up=1.0, low=0.0, shape=CLOSED)
    body(c, 8, tilt=-3.0, lean=-3.0, x=0.006)
    body(c, 70, tilt=-6.0, lean=1.0, x=0.0, z=-0.015, i="in")
    hand_on_hip(c, "R", 40)
    arm(c, "R", 58, raise_=-6.0, fwd=4.0, elbow=12.0, wrist=10.0, i="in")
    fingers(c, "R", 58, "relaxed")
    arm(c, "L", 40, raise_=8.0, fwd=-6.0, elbow=16.0, wrist=10.0)
    arm(c, "L", 66, raise_=-6.0, fwd=4.0, elbow=12.0, wrist=10.0, i="in")
    glasses(c, 44, 0.0)
    glasses(c, 70, 0.8, i="in")
    leaf(c, 40, lift=0.0)
    leaf(c, 70, lift=-22.0, swing=4.0, i="in")
    stem(c, 40)
    stem(c, 70, lean=10.0, i="in")
    squash_track(c, [(0, 1.0, "ease"), (20, 1.015, "smooth"), (40, 0.995, "smooth"), (56, 1.02, "smooth"),
                     (72, 0.975, "smooth"), (74, 0.975, "ease")])
    mouth(c, 50, shape=SMILE, width=0.1)
    mouth(c, 66, shape=O, open_=0.15, width=-0.3)
    brows(c, 30, up=-0.3, tilt=3.0)
    brows(c, 38, up=-0.15, tilt=-4.0)
    brows(c, 64, up=-0.35, tilt=4.0)
    fx(c, 66, blush=0.3)
    # the jolt
    J = 76
    head(c, J, down=-9.0, tilt=5.0, i="snap")
    head(c, J + 6, down=-4.0, tilt=4.0)
    body(c, J, tilt=-4.0, lean=-6.0, x=0.006, z=0.0, i="snap")
    body(c, J + 8, tilt=-3.0, lean=-3.0, x=0.006)
    squash_track(c, [(J - 1, 0.975, "ease"), (J + 1, 1.07, "snap"), (J + 5, 0.97, "ease"), (J + 10, 1.0, "ease")])
    lids(c, J, up=0.0, low=0.0, shape=WIDE, i="const")
    brows(c, J, up=1.0, tilt=6.0, i="snap")
    mouth(c, J, shape=O, open_=0.3, width=-0.1, i="const")
    leaf(c, J - 1, lift=-22.0, swing=4.0)
    leaf(c, J + 2, lift=40.0, swing=-10.0, i="out")
    leaf(c, J + 8, lift=-6.0)
    leaf(c, J + 14, lift=0.0)
    stem(c, J - 1, lean=10.0)
    stem(c, J + 2, lean=-10.0, tilt=4.0, i="out")
    stem(c, J + 12)
    arm(c, "R", J, raise_=16.0, fwd=6.0, elbow=30.0, wrist=0.0, i="snap")
    fingers(c, "R", J, "spread", i="snap")
    arm(c, "L", J, raise_=18.0, fwd=6.0, elbow=30.0, wrist=0.0, i="snap")
    fingers(c, "L", J, "spread", i="snap")
    arm(c, "R", J + 8, raise_=8.0, fwd=0.0, elbow=16.0, wrist=6.0)
    fingers(c, "R", J + 8, "relaxed")
    arm(c, "L", J + 8, raise_=8.0, fwd=-6.0, elbow=16.0, wrist=10.0)
    fingers(c, "L", J + 8, "relaxed")
    fx(c, J + 4, blush=0.45)
    # nobody saw: a look one way and the other over the slipped frame
    lids(c, J + 8, up=0.2, low=0.05, shape=OPEN, i="const")
    brows(c, J + 10, up=0.2, tilt=-6.0)
    mouth(c, J + 8, shape=FLAT, width=0.0, i="const")
    gaze(c, J + 10, -0.75, 0.05)
    head(c, J + 14, down=-2.0, tilt=3.0, turn=-14.0)
    gaze(c, J + 20, -0.75, 0.05)
    gaze(c, J + 24, 0.75, 0.05)
    head(c, J + 28, down=-2.0, tilt=5.0, turn=12.0)
    gaze(c, J + 32, 0.75, 0.05)
    gaze(c, J + 35, 0.05, 0.0)
    head(c, J + 38, down=-2.0, tilt=4.0, turn=0.0)
    hr = (-2.0, 4.0, 0.0)
    push_glasses(c, "L", J + 34, 0.8, head_rot=hr, approach=(0.04, 0.05, 0.04))
    push_glasses(c, "L", J + 38, 0.8, head_rot=hr)
    push_glasses(c, "L", J + 42, 0.0, head_rot=hr, i="out")
    push_glasses(c, "L", J + 47, 0.0, head_rot=hr, approach=(0.03, 0.04, 0.03))
    glasses(c, J + 38, 0.8)
    glasses(c, J + 42, 0.0, i="out")
    ting(c, J + 42, J + 48)
    hand_on_hip(c, "R", J + 30)
    nod(c, J + 46, amp=7.0, dur=12)
    mouth(c, J + 44, shape=SMILE, width=0.7)
    brow_raise(c, J + 46, side="L", up=1.0, dur=16)
    fx(c, J + 50, blush=0.15)
    finish(c, J + 62)
    c.event("snore", 70)
    c.event("glasses_push", J + 41)
    c.event("ting", J + 42)
    follow(c, stem_gain=0.9, limb_gain=0.3)
    return c


def _coin_hand(c, f, p, i="ease", fingers_="hold", lift=0.0, flick=0.0):
    """Its left hand palm up in front of its chest (an invisible coin on its fingers): flick + tips the fingers
    up (the wrist)."""
    q = CA.world_rot_matrix((0.0, -flick, 0.0))
    arm_to(c, "L", f, (p[0], p[1], p[2] + lift), root=shoulder_at(20.0, 0.44), pole=(0.8, 0.3, -0.5),
           hand=tuple(q @ Vector((1.0, -0.45, 0.1))), thumb=tuple(q @ Vector((0.4, 1.0, 0.0))), i=i,
           fingers_=fingers_)


ROLL = [{"thumb": (30.0, 0.0), "index": (40.0 + 30.0 * math.sin(k * 1.4), 0.0),
         "middle": (46.0 + 30.0 * math.sin(k * 1.4 - 1.2), 0.0), "pinky": (54.0 + 30.0 * math.sin(k * 1.4 - 2.4), 0.0)}
        for k in range(8)]
COCKED = {"thumb": (70.0, -6.0), "index": (80.0, 0.0), "middle": (90.0, 0.0), "pinky": (96.0, 0.0)}
FLICKED = {"thumb": (-20.0, 10.0), "index": (40.0, 0.0), "middle": (60.0, 0.0), "pinky": (70.0, 0.0)}


def air_coin_flip():
    c = own_clip("air_coin_flip", 126, False, 2, "S B F",
                 "A coin trick with nothing: an invisible coin rolled over its knuckles, cocked on its thumb and "
                 "flicked up (tap: it glints); its eyes follow it up, then it looks at you instead and catches it "
                 "blind, slaps it on the back of its other hand (tap), peeks under, a brow up: heads, of course; a "
                 "slow nod")
    start(c)
    p = (0.40, -0.17, 0.33)
    _coin_hand(c, 12, p, fingers_="hold")
    for k, f in enumerate(range(16, 38, 3)):
        _coin_hand(c, f, p, i="smooth", lift=0.006 * math.sin(k * 1.4), fingers_=ROLL[k % len(ROLL)])
    _coin_hand(c, 40, p, fingers_=COCKED, lift=-0.025, flick=-10.0)
    _coin_hand(c, 44, p, fingers_=COCKED, lift=-0.032, flick=-14.0)
    _coin_hand(c, 46, p, fingers_=FLICKED, lift=0.06, flick=30.0, i="snap")
    _coin_hand(c, 54, p, fingers_="relaxed", lift=0.02, flick=10.0)
    # it looks at you, and the hand waits open, blind, then snatches
    grab = dict(root=shoulder_at(30.0, 0.47), pole=(0.7, 0.3, -0.6), hand=(-0.3, -0.6, 0.75),
                thumb=(-0.5, -0.3, 0.8))
    arm_to(c, "L", 62, (0.26, -0.30, 0.52), fingers_="spread", **grab)
    arm_to(c, "L", 66, (0.26, -0.30, 0.50), fingers_="spread", **grab)
    arm_to(c, "L", 68, (0.25, -0.30, 0.47), fingers_="fist", i="snap", **grab)
    # slapped on the back of its right hand
    back = dict(root=shoulder_at(58.0, 0.43), pole=(0.7, 0.1, -0.7), hand=(-0.9, -0.4, 0.0), thumb=(0.0, -0.4, 1.0))
    idle_arms(c, 54, side="R")
    arm_to(c, "R", 64, (0.10, -0.37, 0.34), fingers_="open", **back)
    arm_to(c, "R", 72, (0.03, -0.38, 0.36), fingers_="open", **back)
    arm_to(c, "R", 96, (0.03, -0.38, 0.36), fingers_="open", **back)
    slap = dict(root=shoulder_at(64.0, 0.45), pole=(0.7, 0.1, -0.7), hand=(-0.9, -0.3, -0.1), thumb=(0.0, -0.4, 1.0))
    arm_to(c, "L", 74, (0.02, -0.395, 0.44), fingers_="fist", **slap)
    arm_to(c, "L", 77, (0.02, -0.39, 0.395), fingers_="open", i="in", **slap)
    arm_to(c, "L", 82, (0.02, -0.39, 0.397), fingers_="open", **slap)
    # a peek under: the hand lifts on its thumb side
    peek = dict(root=shoulder_at(64.0, 0.45), pole=(0.7, 0.1, -0.7), hand=(-0.9, -0.6, 0.35), thumb=(0.0, -0.4, 1.0))
    arm_to(c, "L", 88, (0.025, -0.40, 0.415), fingers_="open", **peek)
    arm_to(c, "L", 96, (0.025, -0.40, 0.415), fingers_="open", **peek)
    finish(c, 114)
    # its head and eyes on the coin
    head(c, 12, down=8.0, tilt=0.0, turn=14.0)
    gaze(c, 12, 0.6, -0.5)
    head(c, 38, down=10.0, tilt=-2.0, turn=14.0)
    head(c, 52, down=-14.0, tilt=4.0, turn=10.0, i="out")
    gaze(c, 48, 0.4, 0.5, i="out")
    gaze(c, 56, 0.2, 0.4)
    head(c, 62, down=-2.0, tilt=6.0, turn=0.0)
    gaze(c, 60, 0.0, 0.0)
    head(c, 76, down=3.0, tilt=3.0, turn=-3.0)
    gaze(c, 76, -0.1, -0.7)
    head(c, 96, down=3.0, tilt=-3.0, turn=-3.0)
    gaze(c, 98, 0.05, 0.0)
    head(c, 104, down=-2.0, tilt=6.0)
    body(c, 46, tilt=-3.0, lean=-6.0, x=0.006)
    body(c, 60, tilt=-3.0, lean=-4.0, x=0.006)
    body(c, 78, tilt=-2.0, lean=-1.0, x=0.004)
    body(c, 96, tilt=-2.0, lean=-1.0, x=0.004)
    squash_track(c, [(0, 1.0, "ease"), (42, 0.98, "ease"), (46, 1.04, "snap"), (54, 1.0, "ease"),
                     (66, 1.0, "ease"), (68, 0.985, "snap"), (72, 1.0, "ease"), (76, 1.0, "ease"), (77, 0.975, "snap"),
                     (81, 1.0, "ease")])
    lids(c, 12, up=0.45, low=0.1)
    lids(c, 56, up=0.35, low=0.08)
    mouth(c, 14, shape=SMILE, width=0.25)
    mouth(c, 44, shape=POUT, open_=0.05)
    mouth(c, 58, shape=SMILE, width=0.75)
    mouth(c, 88, shape=O, open_=0.1, width=-0.2)
    mouth(c, 96, shape=SMILE, width=0.8)
    brows(c, 48, up=0.6, tilt=-2.0)
    brows(c, 60, up=-0.1, tilt=-6.0)
    brow_raise(c, 58, side="L", up=1.0, dur=12)
    brow_raise(c, 92, side="L", up=1.0, dur=14)
    nod(c, 100, amp=7.0, dur=12)
    fx(c, 96, blush=0.3)
    c.event("tap", 46)
    c.event("tap_2", 77)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


INSPECT = {"thumb": (40.0, 0.0), "index": (82.0, 2.0), "middle": (86.0, 0.0), "pinky": (88.0, -2.0)}
BUFF = {"thumb": (50.0, 0.0), "index": (96.0, 0.0), "middle": (98.0, 0.0), "pinky": (98.0, 0.0)}


def nail_buff():
    c = own_clip("nail_buff", 114, False, 2, "S B F",
                 "Blows on its fingertips, buffs them on its rind with a few lazy strokes, whistling, and holds the "
                 "hand out, the fingers curled, to admire them: they gleam (tap), the gleam in its lenses, a brow "
                 "up, a pleased little smirk")
    start(c)
    blow = dict(root=shoulder_at(58.0, 0.43), pole=(0.7, 0.1, -0.7), hand=(-0.2, 0.25, 1.0), thumb=(1.0, 0.0, 0.0))
    arm_to(c, "L", 12, (0.12, -0.37, 0.37), fingers_=INSPECT, **blow)
    arm_to(c, "L", 26, (0.115, -0.365, 0.375), fingers_=INSPECT, **blow)
    # buffed on its chest, a few strokes
    rub = dict(root=shoulder_at(40.0, 0.43), pole=(0.8, 0.1, -0.6), hand=(-0.25, 0.25, 1.0), thumb=(0.9, 0.4, 0.0))
    surf, n = _belly(0.20, 0.36, out=0.045)
    for k, f in enumerate(range(34, 60, 5)):
        d = 0.035 if k % 2 == 0 else -0.035
        arm_to(c, "L", f, tuple(surf + Vector((d * 0.4, 0.0, d))), fingers_=BUFF, i="smooth" if k else "ease", **rub)
    arm_to(c, "L", 62, tuple(surf + Vector((0.0, -0.02, 0.0))), fingers_=BUFF, **rub)
    # held out to admire
    adm = dict(root=shoulder_at(20.0, 0.44), pole=(0.8, 0.3, -0.5), hand=(0.05, -0.1, 1.0), thumb=(0.7, 0.7, 0.0))
    arm_to(c, "L", 72, (0.37, -0.22, 0.38), fingers_=INSPECT, **adm)
    arm_to(c, "L", 92, (0.37, -0.22, 0.39), fingers_=INSPECT, **adm)
    finish(c, 106)
    head(c, 12, down=6.0, tilt=2.0, turn=4.0)
    head(c, 30, down=6.0, tilt=2.0, turn=4.0)
    head(c, 38, down=-4.0, tilt=8.0, turn=-10.0)
    head(c, 60, down=-4.0, tilt=8.0, turn=-10.0)
    head(c, 72, down=8.0, tilt=8.0, turn=20.0)
    head(c, 92, down=8.0, tilt=8.0, turn=20.0)
    body(c, 38, tilt=-4.0, lean=-4.0, turn=-6.0, x=0.006)
    body(c, 60, tilt=-4.0, lean=-4.0, turn=-6.0, x=0.006)
    body(c, 72, tilt=-3.0, lean=-4.0, turn=6.0, x=0.006)
    body(c, 92, tilt=-3.0, lean=-4.0, turn=6.0, x=0.006)
    squash_track(c, [(0, 1.0, "ease"), (14, 1.04, "ease"), (24, 0.975, "out"), (32, 1.0, "ease")])
    mouth(c, 12, shape=O, open_=0.1, width=-0.2)
    mouth(c, 16, shape=POUT, open_=0.35, i="out")
    mouth(c, 26, shape=POUT, open_=0.1)
    mouth(c, 34, shape=POUT, open_=0.05, width=-0.1)
    mouth(c, 62, shape=SMILE, width=0.3)
    mouth(c, 80, shape=SMILE, width=0.85, i="smooth")
    gaze(c, 10, 0.2, -0.4)
    gaze(c, 36, -0.6, 0.3)
    gaze(c, 70, 0.8, -0.3)
    gaze(c, 96, 0.05, 0.0)
    lids(c, 36, up=0.55, low=0.12)
    lids(c, 70, up=0.3, low=0.08)
    brows(c, 36, up=0.3, tilt=-2.0)
    brows(c, 78, up=1.0, tilt=-8.0, side="L")
    brows(c, 78, up=0.0, tilt=-4.0, side="R")
    lens(c, 74, glint=0.0)
    lens(c, 79, glint=0.8, i="out")
    lens(c, 90, glint=0.0)
    for k, f in enumerate(range(36, 60, 6)):
        head(c, f, down=0.0, i="smooth", layer="nod")
        head(c, f + 3, down=2.5, i="smooth", layer="nod")
    head(c, 0, down=0.0, layer="nod")
    head(c, 60, down=0.0, layer="nod")
    fx(c, 78, blush=0.3, sheen=0.5)
    fx(c, 96, blush=0.15, sheen=0.0)
    c.event("tap", 77)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def cloud_gaze():
    c = own_clip("cloud_gaze", 165, False, 2, "S B F",
                 "Looks up at the sky over its lowered glasses and follows a cloud drifting across; a brow up, it "
                 "sees a shape in it and traces it in the air with a lazy finger, a round and a little curl on top: "
                 "a melon, like itself; a chuckle, the glasses pushed back up (glasses_push)")
    start(c)
    hu = (-14.0, 2.0, -12.0)
    push_glasses(c, "L", 10, 0.0, head_rot=hu, approach=(0.04, 0.05, 0.04))
    push_glasses(c, "L", 14, 0.0, head_rot=hu)
    push_glasses(c, "L", 19, 1.0, head_rot=hu)
    glasses(c, 14, 0.0)
    glasses(c, 19, 1.0)
    idle_arms(c, 30, side="L")
    idle_arms(c, 84, side="L")
    head(c, 12, down=-12.0, tilt=3.0, turn=-18.0)
    gaze(c, 12, -0.35, 0.25)
    body(c, 14, lean=-7.0, tilt=-3.0, x=0.006)
    body(c, 30, lean=-7.0, tilt=-3.0, turn=-6.0, x=0.006)
    body(c, 76, lean=-7.0, tilt=-3.0, turn=6.0, x=0.006)
    # the cloud drifts across
    head(c, 30, down=-12.0, tilt=3.0, turn=-18.0)
    gaze(c, 28, -0.35, 0.25)
    head(c, 76, down=-12.0, tilt=-2.0, turn=16.0, i="ease")
    gaze(c, 72, 0.35, 0.25, i="ease")
    head(c, 84, down=-12.0, tilt=-8.0, turn=16.0)
    brow_raise(c, 80, side="L", up=1.0, dur=24)
    # it traces it: a round, and a little curl on top
    pt = dict(root=shoulder(0.03, 0.08, 0.0), pole=(0.6, 0.4, -0.6), hand=(0.15, -0.3, 1.0), thumb=(-1.0, -0.4, 0.0))
    ctr = Vector((0.33, -0.21, 0.595))
    arm_to(c, "L", 90, tuple(ctr + Vector((0.0, 0.0, -0.06))), fingers_="relaxed", **pt)
    arm_to(c, "L", 94, tuple(ctr + Vector((0.0, 0.0, 0.05))), fingers_="point", i="out", **pt)
    for k in range(9):
        a = math.pi / 2.0 + k * 2.0 * math.pi / 8.0
        arm_to(c, "L", 98 + 2 * k, tuple(ctr + Vector((0.045 * math.cos(a), 0.0, 0.045 * math.sin(a)))),
               fingers_="point", i="smooth", **pt)
    arm_to(c, "L", 118, tuple(ctr + Vector((0.006, 0.0, 0.075))), fingers_="point", i="smooth", **pt)
    arm_to(c, "L", 120, tuple(ctr + Vector((0.025, 0.0, 0.082))), fingers_="point", i="smooth", **pt)
    arm_to(c, "L", 124, tuple(ctr + Vector((0.025, 0.0, 0.08))), fingers_="point", **pt)
    arm(c, "L", 132, raise_=8.0, fwd=-6.0, elbow=16.0, wrist=10.0)
    fingers(c, "L", 132, "relaxed")
    gaze(c, 94, 0.35, 0.3)
    head(c, 96, down=-12.0, tilt=-6.0, turn=14.0)
    head(c, 120, down=-12.0, tilt=-6.0, turn=14.0)
    # a chuckle, then down to earth, the glasses pushed back up
    for f in (124, 128, 132):
        squash(c, f, 1.0, i="smooth")
        squash(c, f + 2, 0.98, i="smooth")
    squash(c, 0, 1.0)
    squash(c, 136, 1.0)
    head(c, 134, down=-6.0, tilt=4.0, turn=4.0)
    gaze(c, 132, 0.1, 0.1)
    hb = (-4.0, 4.0, 2.0)
    push_glasses(c, "L", 138, 1.0, head_rot=hb, approach=(0.04, 0.05, 0.04))
    push_glasses(c, "L", 141, 1.0, head_rot=hb)
    push_glasses(c, "L", 145, 0.0, head_rot=hb, i="out")
    push_glasses(c, "L", 149, 0.0, head_rot=hb, approach=(0.03, 0.05, 0.03))
    glasses(c, 141, 1.0)
    glasses(c, 145, 0.0, i="out")
    lids(c, 12, up=0.12, low=0.05)
    brows(c, 22, up=0.7, tilt=-2.0)
    brows(c, 70, up=0.5, tilt=-2.0)
    lids(c, 122, up=1.0, shape=HAPPY, i="const")
    lids(c, 134, up=0.3, shape=OPEN, i="const")
    mouth(c, 30, shape=SMILE, width=0.35)
    mouth(c, 84, shape=O, open_=0.12, width=-0.2)
    mouth(c, 100, shape=SMILE, width=0.6)
    mouth(c, 122, shape=OPEN_SMILE, open_=0.25, width=0.7, i="const")
    mouth(c, 134, shape=SMILE, width=0.65, i="const")
    brows(c, 14, up=0.5, tilt=-2.0)
    brows(c, 140, up=-0.15, tilt=-4.0)
    fx(c, 124, blush=0.35)
    finish(c, 156)
    c.event("glasses_push", 144)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


IDLE = [shades_polish, belly_bongos, doze_catch, air_coin_flip, nail_buff, cloud_gaze]
