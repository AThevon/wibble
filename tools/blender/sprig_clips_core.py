"""The jelly's first clips, re-acted as Sprig (the names, lengths, loops, layers and events the engine times them
by; the waddle is in sprig_clips_walk.py). Earnest, curious and sunny: the eyes lead, the pot rocks after, the
leaves and the bud tell how it feels."""

import math

import sprig_clips as CL
from sprig_clips import (CLOSED, DIZZY, FLAT, HAPPY, O, OPEN, OPEN_SMILE, POUT, SMILE, SPARKLE, WIDE, WOBBLY, YAWN,
                         Clip, arm, arm_to, arms_up, asleep_face, blink, bloom, bloom_pop, body, bud, decay, fingers,
                         floor_z, follow, front, fx, gaze, hands, hands_on_rim, head, hop, joy, jump, lean_light, leaf,
                         leaf_flap, leaf_pose, leaf_shiver, leg, legs, lids, look, mouth, nod, osc, plant_both,
                         relaxed_arms, rest_face, shoulder, shoulder_at, squash, squash_track, stand, stem, sunny,
                         tucked_arms, worried)
from sprig_clips_dance import dance_loop


def idle_start(c, f=0):
    """A one-shot's first frame: the idle's pose (standing, arms easy, leaves at rest, the bud closed)."""
    rest_face(c)
    stand(c)
    relaxed_arms(c, f)
    leaf_pose(c, f, "rest")


SIT_Z = -0.088                 # the pot's bottom on the floor, its legs folded in front


def sit(c, f, i="ease", lean=0.0, tilt=0.0, z=0.0):
    """Sitting down: the pot's bottom on the floor, the little legs out in front of it."""
    body(c, f, z=SIT_Z + z, lean=lean, tilt=tilt, i=i)
    plant_both(c, f, w=0.0, i=i)
    for side in ("L", "R"):
        leg(c, side, f, kick=74.0, out=10.0, lift=0.0, foot_up=-30.0, foot_turn=10.0, i=i)


# ================================================================ idle
def idle_breathe():
    c = Clip("idle_breathe", 90, True, 1, "L S B F M",
             "Standing sunny and curious: a slow breath that lifts its leaves as it fills and lets them settle, the "
             "bud swaying a little on its stem, a small curious tilt of its pot, a blink, the mittens easy")
    stand(c)
    relaxed_arms(c, 0)
    relaxed_arms(c, 90)
    squash_track(c, [(0, 1.0, "smooth"), (40, 1.014, "smooth"), (70, 0.996, "smooth"), (90, 1.0, "smooth")])
    # the breath lifts the leaves
    for f, k in ((0, 0.0), (40, 1.0), (70, -0.2), (90, 0.0)):
        leaf_pose(c, f, {"L": (7 * k, 2 * k, 3 * k), "R": (7 * k, 2 * k, 3 * k), "B": (4 * k, 0, 0)}, i="smooth")
    osc(c, "stem_01", "rot", 1, 2.2, 90, phase=0.4)
    osc(c, "bud", "rot", 1, 3.0, 45, phase=1.1)
    head(c, 0, tilt=0.0, down=0.0)
    head(c, 30, tilt=3.0, down=-1.0, i="smooth")
    head(c, 60, tilt=-1.5, down=0.5, i="smooth")
    head(c, 90, tilt=0.0, down=0.0)
    osc(c, "arm_L_01", "rot", 1, 1.4, 90, phase=0.3)
    osc(c, "arm_R_01", "rot", 1, 1.4, 90, phase=2.0)
    sunny(c, 0)
    gaze(c, 0, 0.05, 0.05, pupil=1.0)
    gaze(c, 34, 0.2, 0.15, i="smooth")
    gaze(c, 62, -0.1, 0.0, i="smooth")
    gaze(c, 90, 0.05, 0.05)
    blink(c, 52)
    fx(c, 0, blush=0.12, glow=0.0, wet=0.0)
    follow(c, plant=0.8, leaves_=0.8, limbs=0.3)
    return c


def idle_lookaround():
    c = Clip("idle_lookaround", 72, False, 2, "S B F",
             "Curious: its eyes go one way, the pot and the bud turn after them, a little lean to see; then the "
             "other way, a tilt, the leaves perking up at what it found; back to you")
    idle_start(c)
    look(c, 4, -0.7, 0.1, turn=-16.0, tilt=-3.0)
    bud(c, 0, turn=0.0)
    bud(c, 10, turn=-20.0, tilt=-6.0)
    body(c, 10, turn=-6.0, tilt=-2.0)
    look(c, 30, 0.75, 0.25, turn=18.0, tilt=5.0)
    bud(c, 36, turn=22.0, tilt=8.0)
    body(c, 36, turn=7.0, tilt=3.0, lean=2.0)
    leaf_pose(c, 30, "rest")
    leaf_pose(c, 38, "perky", k=1.2, i="out")
    lids(c, 36, up=0.0, low=0.0)
    mouth(c, 38, shape=O, open_=0.2, width=0.0)
    mouth(c, 48, shape=SMILE, open_=0.0, width=0.6)
    look(c, 56, 0.0, 0.0, turn=0.0, tilt=0.0)
    body(c, 62, turn=0.0, tilt=0.0, lean=0.0)
    bud(c, 64, turn=0.0, tilt=0.0)
    leaf_pose(c, 66, "rest")
    sunny(c, 66)
    blink(c, 24)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.3)
    return c


def roll_loop():
    c = Clip("roll_loop", 16, True, 1, "S Q",
             "Tumbling along (the engine never plays it for Sprig: in a hurry it waddles): tucked up, the leaves "
             "folded tight over its soil, the arms hugging its pot, the legs tucked, eyes squeezed")
    plant_both(c, 0, w=0.0)
    legs(c, 0, kick=40.0, lift=0.03, foot_up=-30.0)
    tucked_arms(c, 0)
    leaf_pose(c, 0, "fold")
    leaf_pose(c, 16, "fold")
    bud(c, 0, nod=-20.0)
    lean_light(c, 0, 0.0, 0.0, held=1.0)
    squash_track(c, [(0, 0.98, "smooth"), (8, 1.0, "smooth"), (16, 0.98, "smooth")])
    lids(c, 0, up=1.0, shape=CLOSED, tilt=6.0)
    mouth(c, 0, shape=WOBBLY, open_=0.1, width=-0.2)
    gaze(c, 0, 0.0, 0.0, pupil=1.0)
    fx(c, 0, blush=0.25, glow=0.0, wet=0.0)
    follow(c, plant=0.4, leaves_=0.2, limbs=0.0)
    return c


def dizzy():
    c = Clip("dizzy", 45, False, 2, "S Q B",
             "Seeing stars after a hard landing: swirly eyes, the pot wobbling round in a slow circle, the leaves "
             "flopping loose and the bud drooping round on its stem; a shake of its whole plant and it blinks clear")
    idle_start(c)
    lids(c, 2, up=0.0, shape=DIZZY)
    mouth(c, 2, shape=WOBBLY, open_=0.25, width=0.1)
    for f in range(2, 34, 4):
        a = 2 * math.pi * (f - 2) / 16.0
        e = 1.0 - (f - 2) / 40.0
        body(c, f, tilt=6.0 * e * math.sin(a), lean=4.0 * e * math.cos(a), i="smooth")
        head(c, f, tilt=-4.0 * e * math.sin(a + 0.6), down=3.0 * e * math.cos(a + 0.6), i="smooth")
        stem(c, f, tilt=-10.0 * e * math.sin(a + 1.2), lean=-6.0 * e * math.cos(a + 1.2), i="smooth")
    leaf_pose(c, 2, "droop", k=0.6)
    bud(c, 4, nod=14.0)
    arm(c, "L", 6, raise_=22.0, fwd=6.0, elbow=30.0, wrist=10.0)
    arm(c, "R", 6, raise_=18.0, fwd=-4.0, elbow=24.0, wrist=10.0)
    # the shake-off
    body(c, 34, tilt=0.0, lean=0.0)
    head(c, 34, tilt=0.0, down=0.0)
    stem(c, 34)
    for f, a in ((34, 1.0), (36, -1.0), (38, 1.0), (40, -0.6), (42, 0.0)):
        head(c, f, turn=10.0 * a, i="smooth", layer="shake")
    head(c, 0, turn=0.0, layer="shake")
    leaf_shiver(c, 34, 44, amp=10.0)
    leaf_pose(c, 38, "rest")
    bud(c, 38, nod=0.0)
    lids(c, 36, up=1.0, shape=CLOSED)
    lids(c, 40, up=0.08, shape=OPEN)
    mouth(c, 40, shape=SMILE, open_=0.0, width=0.4)
    relaxed_arms(c, 40)
    squash_track(c, [(0, 1.0, "ease"), (34, 1.0, "ease"), (36, 0.97, "smooth"), (39, 1.02, "smooth"),
                     (44, 1.0, "ease")])
    follow(c, plant=1.2, leaves_=1.2, limbs=0.4)
    return c


# ================================================================ sleep
def sleep_pose(c, f, i="ease", breath=0.0):
    """Asleep sitting down: the pot settled on its bottom, leaning back a touch, the leaves folded up like a plant
    at night, the bud nodding down, the mittens in its lap."""
    sit(c, f, i=i, lean=-3.0 - 1.5 * breath, z=breath * 0.007)
    head(c, f, down=6.0 - 2.0 * breath, tilt=3.0, i=i)
    # a breath in lifts the plant and parts its folded leaves a little, the bud raised; out, they close again
    leaf_pose(c, f, {"L": (58 - 9 * breath, -4 + 3 * breath, -6), "R": (58 - 9 * breath, -4 + 3 * breath, -6),
                     "B": (34 - 6 * breath, 0, 0)}, i=i)
    stem(c, f, lean=6.0 - 3.0 * breath, tilt=4.0, i=i)
    bud(c, f, nod=28.0 - 8.0 * breath, tilt=8.0, i=i)
    for side in ("L", "R"):
        arm(c, side, f, raise_=-6.0, fwd=34.0, elbow=48.0, wrist=16.0, i=i)
        fingers(c, side, f, "relaxed", i=i)
    lean_light(c, f, 0.0, 0.0, held=1.0, i=i)


def sleep_enter():
    c = Clip("sleep_enter", 60, False, 1, "S B M",
             "Nodding off: a slow blink, it sits down on its bottom with a soft bump, the legs out in front; the "
             "leaves fold up one after the other like a plant at night and the bud nods down; its eyes close")
    idle_start(c)
    blink(c, 6, dur=8)
    lids(c, 14, up=0.5, low=0.1)
    plant_both(c, 0, w=1.0)
    plant_both(c, 14, w=1.0)
    plant_both(c, 20, w=0.0)
    for side in ("L", "R"):
        leg(c, side, 14)
        leg(c, side, 21, kick=55.0, out=8.0, lift=0.03, foot_up=-20.0, foot_turn=8.0)
    body(c, 18, z=-0.01, lean=2.0)
    sit(c, 28, i="in")
    squash_track(c, [(0, 1.0, "ease"), (28, 1.0, "in"), (31, 0.95, "out"), (38, 1.0, "ease")])
    head(c, 30, down=2.0)
    for side in ("L", "R"):
        arm(c, side, 24, raise_=4.0, fwd=20.0, elbow=40.0, wrist=12.0)
    leaf(c, "R", 30, 0, 0, 0)
    leaf(c, "R", 42, 58, -4, -6)
    leaf(c, "L", 34, 0, 0, 0)
    leaf(c, "L", 46, 58, -4, -6)
    leaf(c, "B", 38, 0, 0, 0)
    leaf(c, "B", 50, 34, 0, 0)
    sleep_pose(c, 60)
    lids(c, 40, up=0.75, low=0.1)
    asleep_face(c, 52)
    mouth(c, 36, shape=O, open_=0.1, width=-0.2)
    follow(c, plant=0.8, leaves_=0.8, limbs=0.3)
    return c


def sleep_loop():
    c = Clip("sleep_loop", 120, True, 1, "B M",
             "Asleep sitting down, its leaves folded up like a plant at night: a slow breath lifts them and the pot, "
             "the bud nodding a little lower at each breath out, a tiny snore")
    for f, b in ((0, 0.0), (50, 1.0), (120, 0.0)):
        sleep_pose(c, f, i="smooth", breath=b)
    squash_track(c, [(0, 0.99, "smooth"), (50, 1.02, "smooth"), (120, 0.99, "smooth")])
    asleep_face(c, 0)
    mouth(c, 50, shape=O, open_=0.02, width=-0.4, i="smooth")
    mouth(c, 100, shape=O, open_=0.10, width=-0.2, i="smooth")
    mouth(c, 120, shape=O, open_=0.06, width=-0.3)
    c.event("snore", 100)
    follow(c, plant=0.5, leaves_=0.5, limbs=0.0)
    return c


def sleepy_yawn():
    c = Clip("sleepy_yawn", 60, False, 2, "S B M",
             "A big yawn: the pot stretches tall, a mitten up to its mouth, the leaves lifting with it then sinking "
             "lower than before, the bud nodding; its eyes half close")
    idle_start(c)
    squash_track(c, [(0, 1.0, "ease"), (14, 1.04, "ease"), (34, 1.03, "ease"), (44, 0.97, "ease"), (60, 0.99, "ease")])
    mouth(c, 10, shape=YAWN, open_=0.2)
    mouth(c, 18, shape=YAWN, open_=0.9, i="out")
    mouth(c, 34, shape=YAWN, open_=0.85)
    mouth(c, 42, shape=SMILE, open_=0.0, width=0.2)
    lids(c, 12, up=0.6, low=0.2)
    lids(c, 18, up=1.0, shape=CLOSED, tilt=-4.0)
    lids(c, 38, up=0.55, low=0.1, shape=OPEN, tilt=2.0)
    head(c, 16, down=-10.0, tilt=4.0)
    head(c, 40, down=6.0, tilt=2.0)
    CL.hand_to_mouth(c, "R", 16)
    CL.hand_to_mouth(c, "R", 34)
    relaxed_arms(c, 44)
    leaf_pose(c, 18, "perky", k=1.4)
    leaf_pose(c, 44, "droop", k=0.35)
    bud(c, 18, nod=-10.0)
    bud(c, 46, nod=14.0)
    fx(c, 20, blush=0.2)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.3)
    return c


# ================================================================ petting
def pet_loop():
    c = Clip("pet_loop", 40, True, 1, "L S Q R B",
             "Petted: it leans up into the hand, eyes happy, cheeks pink, its leaves wiggling with joy and the bud "
             "bobbing, a little shuffle of its feet")
    stand(c)
    for f, a in ((0, 1.0), (20, -1.0), (40, 1.0)):
        body(c, f, tilt=4.0 * a, lean=-3.0, i="smooth")
        head(c, f, tilt=5.0 * a, down=-6.0, i="smooth")
    squash_track(c, [(0, 1.02, "smooth"), (10, 1.035, "smooth"), (20, 1.02, "smooth"), (30, 1.035, "smooth"),
                     (40, 1.02, "smooth")])
    joy(c, 0, open_=0.25)
    fx(c, 0, blush=0.85, glow=0.3, wet=0.0)
    for f, a in ((0, 1.0), (10, -1.0), (20, 1.0), (30, -1.0), (40, 1.0)):
        leaf(c, "L", f, lift=10.0 + 6.0 * a, roll=6.0, i="smooth")
        leaf(c, "R", f, lift=10.0 - 6.0 * a, roll=6.0, i="smooth")
        leaf(c, "B", f, lift=6.0, swing=4.0 * a, i="smooth")
    bud(c, 0, tilt=6.0, nod=-4.0)
    bud(c, 20, tilt=-6.0, nod=-4.0, i="smooth")
    bud(c, 40, tilt=6.0, nod=-4.0)
    for side in ("L", "R"):
        arm(c, side, 0, raise_=18.0, fwd=10.0, elbow=30.0, wrist=6.0)
        arm(c, side, 40, raise_=18.0, fwd=10.0, elbow=30.0, wrist=6.0)
        fingers(c, side, 0, "open")
    gaze(c, 0, 0.0, 0.2, pupil=1.0)
    follow(c, plant=0.7, leaves_=0.6, limbs=0.3)
    return c


# ================================================================ held, falling, landing
def held_pose(c, f, i="ease", k=1.0):
    """Hanging from the top of its pot: the mittens up hugging the rim, the leaves folded in, the legs dangling."""
    hands_on_rim(c, f, i=i)
    leaf_pose(c, f, "hug", k=k, i=i)
    plant_both(c, f, w=0.0, i=i)
    legs(c, f, kick=8.0, out=-4.0, foot_up=-26.0, i=i)
    bud(c, f, nod=10.0, i=i)
    lean_light(c, f, 0.0, 0.0, held=1.0, i=i)


def grabbed_kick():
    c = Clip("grabbed_kick", 30, False, 1, "P S",
             "Picked up by the top of its pot: a startled jolt, the feet kicking, the mittens flying up to hug its "
             "rim, the leaves folding in over its soil, a worried little face")
    idle_start(c)
    plant_both(c, 0, w=1.0)
    plant_both(c, 3, w=0.0)
    lids(c, 2, up=0.0, low=0.0, shape=WIDE)
    mouth(c, 2, shape=O, open_=0.5)
    squash_track(c, [(0, 1.0, "ease"), (3, 1.05, "out"), (10, 1.0, "ease")])
    # a startled jolt of the mittens up, elbows bent, and straight onto its rim
    for side in ("L", "R"):
        arm(c, side, 4, raise_=74.0, fwd=22.0, elbow=56.0, wrist=-12.0, i="out")
        fingers(c, side, 4, "spread", i="out")
    hands_on_rim(c, 11)
    leaf_pose(c, 2, "rest")
    leaf_pose(c, 5, "fan", k=0.5, i="out")
    leaf_pose(c, 15, "hug", k=0.9)
    for k, f in enumerate(range(4, 26, 4)):
        a = 1.0 if k % 2 == 0 else -1.0
        leg(c, "L", f, kick=26.0 * a, out=6.0, foot_up=-20.0, i="smooth")
        leg(c, "R", f, kick=-26.0 * a, out=6.0, foot_up=-20.0, i="smooth")
    held_pose(c, 29)
    worried(c, 12)
    gaze(c, 14, 0.0, -0.4)
    fx(c, 12, blush=0.3)
    follow(c, plant=1.2, leaves_=1.2, limbs=0.3)
    return c


def grabbed_dangle():
    c = Clip("grabbed_dangle", 60, True, 1, "P S",
             "Dangling: hugging its rim, the leaves folded in, the legs dangling together and swinging a little; a "
             "worried look down, then up at you")
    held_pose(c, 0)
    held_pose(c, 60)
    for f, a in ((0, 1.0), (30, -1.0), (60, 1.0)):
        legs(c, f, kick=8.0 + 10.0 * a, out=-4.0, foot_up=-26.0, i="smooth")
    osc(c, "cog", "rot", 1, 2.0, 60, phase=0.0)
    worried(c, 0)
    gaze(c, 0, 0.0, -0.5)
    gaze(c, 24, 0.0, -0.5)
    gaze(c, 32, 0.0, 0.25)
    gaze(c, 52, 0.0, 0.25)
    gaze(c, 60, 0.0, -0.5)
    blink(c, 40, base=0.15)
    fx(c, 0, blush=0.3, glow=0.0, wet=0.0)
    leaf_shiver(c, 6, 20, amp=3.0)
    follow(c, plant=0.8, leaves_=0.8, limbs=0.0)
    return c


def fall_tumble():
    c = Clip("fall_tumble", 20, True, 1, "S Q M",
             "Falling: arms up, the legs splayed, the leaves flung up and flapping, eyes wide, an 'oh!'")
    plant_both(c, 0, w=0.0)
    for f, a in ((0, 1.0), (10, -1.0), (20, 1.0)):
        legs(c, f, kick=10.0 * a, out=18.0, foot_up=-20.0, i="smooth")
        leaf_pose(c, f, {"L": (40 + 10 * a, 10, 20), "R": (40 - 10 * a, 10, 20), "B": (26, 6 * a, 0)}, i="smooth")
    for f in (0, 20):
        for side in ("L", "R"):
            arm(c, side, f, raise_=118.0, fwd=12.0, elbow=38.0, wrist=-6.0)
            fingers(c, side, f, "spread")
    osc(c, "arm_L_02", "rot", 1, 8.0, 10)
    osc(c, "arm_R_02", "rot", 1, 8.0, 10, phase=1.5)
    stem(c, 0, lean=-6.0)
    stem(c, 20, lean=-6.0)
    lean_light(c, 0, 0.0, 0.0, held=1.0)
    squash_track(c, [(0, 1.03, "smooth"), (10, 1.02, "smooth"), (20, 1.03, "smooth")])
    lids(c, 0, up=0.0, low=0.0, shape=WIDE)
    mouth(c, 0, shape=O, open_=0.6)
    gaze(c, 0, 0.0, -0.3, pupil=0.8)
    fx(c, 0, blush=0.2, glow=0.0, wet=0.0)
    follow(c, plant=0.6, leaves_=0.4, limbs=0.0)
    return c


def land_bounce():
    c = Clip("land_bounce", 24, False, 1, "S Q R F",
             "Lands on its feet: a squash of its clay, the leaves flopping down then springing up, the arms flung "
             "out and down; a relieved little smile")
    idle_start(c)
    squash_track(c, [(0, 0.935, "out"), (5, 1.04, "out"), (10, 0.985, "ease"), (15, 1.008, "ease"),
                     (22, 1.0, "ease")])
    body(c, 0, z=-0.006, lean=3.0)
    body(c, 7, z=0.0, lean=-1.0)
    body(c, 14, z=0.0, lean=0.0)
    leaf_pose(c, 0, "droop", k=0.7)
    leaf_pose(c, 6, "perky", k=1.4, i="out")
    leaf_pose(c, 14, "rest")
    stem(c, 0, lean=8.0)
    stem(c, 8, lean=-3.0)
    stem(c, 16)
    for side in ("L", "R"):
        arm(c, side, 0, raise_=40.0, fwd=14.0, elbow=34.0, wrist=12.0)      # out and down for balance, elbows soft
        fingers(c, side, 0, "open")
    relaxed_arms(c, 12)
    lids(c, 0, up=0.6, shape=OPEN)
    lids(c, 5, up=0.0, shape=WIDE)
    lids(c, 12, up=0.08, shape=OPEN)
    mouth(c, 0, shape=O, open_=0.3)
    mouth(c, 12, shape=SMILE, width=0.6)
    follow(c, plant=1.2, leaves_=1.3, limbs=0.5)
    return c


# ================================================================ walls and the top edge
def cling_wall_loop():
    c = Clip("cling_wall_loop", 60, True, 1, "S B",
             "Stuck to a side wall (its left): the pot pressed against it, the near mitten flat on the wall and the "
             "other hugging its belly, the leaves flattened along the wall, glancing down worried")
    plant_both(c, 0, w=0.0)
    body(c, 0, tilt=4.0, turn=8.0)
    body(c, 60, tilt=4.0, turn=8.0)
    arm_to(c, "L", 0, (0.31, -0.08, 0.46), root=shoulder(0.0, 0.05, 0.0), pole=(0.3, 0.3, -0.8),
           hand=(0.1, -0.1, 1.0), thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="spread")
    arm_to(c, "L", 60, (0.31, -0.08, 0.46), root=shoulder(0.0, 0.05, 0.0), pole=(0.3, 0.3, -0.8),
           hand=(0.1, -0.1, 1.0), thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="spread")
    tucked_arms(c, 0, side="R")
    tucked_arms(c, 60, side="R")
    legs(c, 0, kick=6.0, out=-8.0, foot_up=-20.0)
    legs(c, 60, kick=6.0, out=-8.0, foot_up=-20.0)
    leaf_pose(c, 0, {"L": (30, -10, -10), "R": (20, 8, 0), "B": (16, 10, 0)})
    leaf_pose(c, 60, {"L": (30, -10, -10), "R": (20, 8, 0), "B": (16, 10, 0)})
    lean_light(c, 0, 0.0, 0.0, held=1.0)
    worried(c, 0)
    for f, x, y in ((0, 0.3, -0.5), (18, 0.3, -0.5), (26, -0.1, 0.1), (44, -0.1, 0.1), (52, 0.3, -0.5),
                    (60, 0.3, -0.5)):
        gaze(c, f, x, y, i="smooth")
    blink(c, 34, base=0.15)
    fx(c, 0, blush=0.3, glow=0.0, wet=0.0)
    osc(c, "leaf_R_02", "rot", 1, 3.0, 30)
    follow(c, plant=0.6, leaves_=0.6, limbs=0.0)
    return c


def wall_hop_down():
    c = Clip("wall_hop_down", 24, False, 1, "S Q F",
             "Off the wall: a scrunch, a push with its mitten, and a little hop down onto its feet, the leaves "
             "flapping up as it lands")
    rest_face(c)
    plant_both(c, 0, w=0.0)
    body(c, 0, tilt=4.0, turn=8.0)
    arm_to(c, "L", 0, (0.31, -0.08, 0.46), root=shoulder(0.0, 0.05, 0.0), pole=(0.3, 0.3, -0.8),
           hand=(0.1, -0.1, 1.0), thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="spread")
    tucked_arms(c, 0, side="R")
    leaf_pose(c, 0, {"L": (30, -10, -10), "R": (20, 8, 0), "B": (16, 10, 0)})
    worried(c, 0)
    squash_track(c, [(0, 1.0, "ease"), (4, 0.95, "ease"), (6, 1.05, "snap"), (14, 1.0, "ease"), (15, 0.94, "out"),
                     (20, 1.02, "ease"), (24, 1.0, "ease")])
    body(c, 6, tilt=-6.0, turn=0.0, i="snap")
    body(c, 15, tilt=0.0, turn=0.0)
    for side in ("L", "R"):
        arm(c, side, 7, raise_=34.0, fwd=18.0, elbow=34.0, wrist=12.0, i="out")     # out and down to land
        fingers(c, side, 7, "spread", i="out")
    relaxed_arms(c, 18)
    legs(c, 0, kick=6.0, out=-8.0, foot_up=-20.0)
    legs(c, 10, kick=-4.0, out=4.0, foot_up=-10.0)
    legs(c, 15)
    plant_both(c, 14, w=0.0)
    plant_both(c, 15, w=1.0, off=(0, 0, 0))
    leaf_pose(c, 7, "fan", k=0.5)
    leaf_pose(c, 15, "droop", k=0.4)
    leaf_pose(c, 20, "perky", k=0.6)
    sunny(c, 16)
    c.event("push_off", 5)
    c.event("land", 15)
    follow(c, plant=1.2, leaves_=1.2, limbs=0.4)
    return c


HOOK = dict(lean=-40.0, tilt=0.0)


def hook_stem(c, f, i="ease", swing=0.0):
    """The stem bent over into a hook (it hangs from the top edge by it), the bud flopped over beyond."""
    c.k("stem_01", f, rot=(-8.0, 2.0 * swing, 0.0), i=i)
    c.k("stem_02", f, rot=(-20.0, 3.0 * swing, 0.0), i=i)
    c.k("stem_03", f, rot=(-95.0, 0.0, 0.0), i=i)
    bud(c, f, nod=-50.0, i=i)


def hang_top_loop():
    c = Clip("hang_top_loop", 60, True, 1, "S P",
             "Hanging from the top edge by its stem hooked over it, the bud flopped over beyond: the pot swinging "
             "gently under it, the mittens reaching up, the feet paddling, the leaves flapping, a brave little smile")
    plant_both(c, 0, w=0.0)
    for f, a in ((0, 1.0), (30, -1.0), (60, 1.0)):
        hook_stem(c, f, i="smooth", swing=a)
        body(c, f, tilt=4.0 * a, i="smooth")
    for f in (0, 60):
        for side in ("L", "R"):
            arm(c, side, f, raise_=150.0, fwd=6.0, elbow=34.0, wrist=0.0)
            fingers(c, side, f, "open")
    for k, f in enumerate(range(0, 61, 10)):
        a = 1.0 if k % 2 == 0 else -1.0
        leg(c, "L", f, kick=18.0 * a, foot_up=-20.0, i="smooth")
        leg(c, "R", f, kick=-18.0 * a, foot_up=-20.0, i="smooth")
    for f, a in ((0, 1.0), (15, -1.0), (30, 1.0), (45, -1.0), (60, 1.0)):
        leaf_pose(c, f, {"L": (20 + 10 * a, 6, 8), "R": (20 - 10 * a, 6, 8), "B": (14, 0, 0)}, i="smooth")
    lean_light(c, 0, 0.0, 0.0, held=1.0)
    mouth(c, 0, shape=WOBBLY, open_=0.1, width=0.3)
    lids(c, 0, up=0.1, low=0.05, shape=OPEN, tilt=6.0)
    gaze(c, 0, 0.0, 0.5, pupil=1.0)
    fx(c, 0, blush=0.25, glow=0.0, wet=0.0)
    follow(c, plant=0.4, leaves_=0.6, limbs=0.0)
    return c


def hang_snap_drop():
    c = Clip("hang_snap_drop", 30, False, 1, "S Q",
             "The hook gives: its stem springs straight with a wobble and it drops, arms up, the leaves flung up, a "
             "surprised face")
    rest_face(c)
    plant_both(c, 0, w=0.0)
    hook_stem(c, 0)
    for side in ("L", "R"):
        arm(c, side, 0, raise_=150.0, fwd=6.0, elbow=34.0, wrist=0.0)
    leaf_pose(c, 0, {"L": (20, 6, 8), "R": (20, 6, 8), "B": (14, 0, 0)})
    lean_light(c, 0, 0.0, 0.0, held=1.0)
    c.k("stem_01", 4, rot=(6.0, 0.0, 0.0), i="out")
    c.k("stem_02", 4, rot=(10.0, 0.0, 0.0), i="out")
    c.k("stem_03", 4, rot=(18.0, 0.0, 0.0), i="out")
    bud(c, 4, nod=20.0, i="out")
    stem(c, 10, lean=-4.0)
    stem(c, 16)
    bud(c, 10, nod=-6.0)
    bud(c, 16, nod=0.0)
    arms_up(c, 6, k=0.9)
    leaf_pose(c, 4, "fan", k=1.0, i="out")
    legs(c, 0, foot_up=-20.0)
    legs(c, 10, kick=10.0, out=14.0, foot_up=-20.0)
    squash_track(c, [(0, 1.0, "ease"), (2, 1.05, "out"), (8, 1.0, "ease")])
    lids(c, 1, up=0.0, shape=WIDE)
    mouth(c, 1, shape=O, open_=0.6)
    c.event("snap", 1)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.0)
    return c


# ================================================================ the jelly's games, its way
def chase_hoop_jump():
    c = Clip("chase_hoop_jump", 36, False, 1, "L S Q M",
             "A leap at the pointer: a crouch, up it springs reaching for it with both mittens and its bud stretched "
             "up, the leaves swept up; lands with a bob and a happy flap of its leaves")
    idle_start(c)
    squash_track(c, [(0, 1.0, "ease"), (6, 0.94, "ease"), (8, 1.06, "snap"), (19, 1.02, "ease"),
                     (21, 0.94, "out"), (26, 1.02, "ease"), (30, 1.0, "ease")])
    body(c, 6, lean=4.0, z=-0.01)
    jump(c, 7, 14, 21, 0.24)
    plant_both(c, 6, w=1.0)
    plant_both(c, 8, w=0.0)
    plant_both(c, 20, w=0.0)
    plant_both(c, 21, w=1.0, off=(0, 0, 0))
    legs(c, 8)
    legs(c, 12, kick=-10.0, foot_up=-30.0)
    legs(c, 20)
    body(c, 12, lean=-6.0, z=0.0)
    body(c, 22, lean=3.0)
    body(c, 30, lean=0.0)
    arms_up(c, 10, k=1.0)
    arms_up(c, 18, k=1.0)
    relaxed_arms(c, 26)
    stem(c, 8, lean=-6.0)
    stem(c, 14, lean=0.0)
    leaf_pose(c, 6, "rest")
    leaf_pose(c, 10, "fan", k=0.6)
    leaf_pose(c, 21, "droop", k=0.3)
    leaf_flap(c, 24)
    leaf_pose(c, 26, "rest")
    gaze(c, 2, 0.2, 0.8)
    gaze(c, 24, 0.0, 0.1)
    lids(c, 8, up=0.0, shape=WIDE)
    mouth(c, 8, shape=OPEN_SMILE, open_=0.5)
    joy(c, 24)
    sunny(c, 34)
    c.event("launch", 7)
    c.event("through_hoop", 14)
    c.event("land", 21)
    c.event("film_formed", 30)
    c.event("branch", 36)
    follow(c, plant=1.1, leaves_=1.1, limbs=0.4)
    return c


DISH = (0.40, -0.10, 0.07)     # the jelly's dish by its left foot (where the berries are)
REACH_DOWN = dict(tilt=26.0, lean=6.0, turn=10.0)   # bent over sideways to it: its stubby arm reaches the floor


def eat_berry():
    c = Clip("eat_berry", 84, False, 1, "L S M",
             "Its dish (without its own play): it bends to take a berry off the dish, tosses it into its own soil "
             "(it feeds its plant), the leaves shiver happily as the soil drinks it in, a glint over the leaves, "
             "and a tiny puff of pollen like a contented burp")
    idle_start(c)
    body(c, 12, **REACH_DOWN)
    head(c, 12, down=12.0, tilt=-6.0)
    arm_to(c, "L", 12, DISH, root=shoulder_at(10.0, 0.30), pole=(0.6, 0.0, -0.8), hand=(0.2, -0.3, -1.0),
           thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="open", body=REACH_DOWN)
    arm_to(c, "L", 16, DISH, root=shoulder_at(10.0, 0.30), pole=(0.6, 0.0, -0.8), hand=(0.2, -0.3, -1.0),
           thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="hold", body=REACH_DOWN)
    body(c, 21, tilt=-2.0, lean=-2.0, turn=0.0)
    head(c, 21, down=-8.0)
    arm_to(c, "L", 22, (0.22, -0.12, 0.62), root=shoulder_at(10.0, 0.38), pole=(0.8, 0.2, -0.4),
           hand=(-0.3, -0.2, 1.0), thumb=(-0.5, -0.8, 0.0), clamp=True, fingers_="open", i="out")
    relaxed_arms(c, 32)
    gaze(c, 6, 0.6, -0.7)
    gaze(c, 20, 0.2, 0.5)
    gaze(c, 27, 0.0, 0.7)
    gaze(c, 40, 0.0, 0.0)
    head(c, 27, down=-12.0)
    body(c, 30, tilt=0.0, lean=0.0)
    head(c, 34, down=0.0)
    mouth(c, 20, shape=O, open_=0.3)
    mouth(c, 28, shape=SMILE, width=0.7)
    # the soil drinks it in: a happy shiver, a glint over the leaves
    leaf_pose(c, 30, "rest")
    leaf_shiver(c, 50, 62, amp=6.0)
    leaf_pose(c, 56, "perky", k=1.2)
    leaf_pose(c, 76, "rest")
    joy(c, 54)
    fx(c, 56, blush=0.4, glow=0.0)
    fx(c, 62, blush=0.4, glow=0.6, i="out")
    fx(c, 74, blush=0.15, glow=0.0)
    squash_track(c, [(0, 1.0, "ease"), (54, 1.0, "ease"), (58, 1.03, "smooth"), (64, 1.0, "smooth")])
    # the contented puff of pollen
    bud(c, 70, nod=0.0)
    bud(c, 73, nod=-10.0, i="out")
    bud(c, 78, nod=0.0)
    c.ctrl("ctrl_bloom", 70, (0.0, 0.0, None))
    c.ctrl("ctrl_bloom", 73, (0.0, 0.8, None), i="out")
    c.ctrl("ctrl_bloom", 82, (0.0, 0.0, None))
    mouth(c, 72, shape=O, open_=0.2)
    sunny(c, 80)
    c.event("pollen", 73)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.3)
    return c


def play_marble():
    c = Clip("play_marble", 120, False, 2, "L S M",
             "The jelly's marble (without its own play): a little kick, it rolls the marble between its feet, "
             "scoops it up onto a leaf and balances it there, wobbling, lets it roll off and looks after it, "
             "ready to go after it")
    idle_start(c)
    # the kick
    plant_both(c, 0, w=1.0)
    c.plant("L", 8, w=1.0, off=(0, 0, 0))
    c.plant("L", 12, w=1.0, off=(0.02, -0.04, 0.02))
    c.plant("L", 16, w=1.0, off=(0, 0, 0))
    body(c, 10, tilt=-3.0)
    body(c, 18, tilt=0.0)
    gaze(c, 4, 0.5, -0.8)
    gaze(c, 16, 0.6, -0.4)
    gaze(c, 26, -0.2, -0.8)
    # the scoop onto its leaf: it bends, the left leaf dips and lifts
    body(c, 36, lean=10.0, tilt=6.0)
    head(c, 36, down=12.0)
    leaf_pose(c, 30, "rest")
    leaf(c, "L", 38, lift=-12.0, swing=4.0, roll=-26.0)
    body(c, 48, lean=0.0, tilt=-2.0)
    head(c, 48, down=0.0, tilt=-4.0)
    leaf(c, "L", 50, lift=6.0, roll=16.0, i="out")
    for f, a in ((54, 1.0), (60, -1.0), (66, 1.0), (72, -0.6)):
        leaf(c, "L", f, lift=6.0 + 5.0 * a, roll=16.0, i="smooth")
        body(c, f, tilt=-2.0 + 2.0 * a, i="smooth")
    gaze(c, 50, 0.7, 0.4)
    lids(c, 52, up=0.0, low=0.0)
    mouth(c, 52, shape=O, open_=0.15)
    arm(c, "L", 52, raise_=40.0, fwd=10.0, elbow=30.0, wrist=0.0)
    arm(c, "R", 52, raise_=30.0, fwd=6.0, elbow=30.0, wrist=0.0)
    # off it rolls
    leaf(c, "L", 78, lift=-6.0, swing=2.0, roll=-12.0, i="out")
    leaf(c, "L", 88, lift=0.0, roll=0.0)
    body(c, 80, tilt=0.0)
    gaze(c, 80, 0.8, -0.5)
    gaze(c, 100, 0.9, -0.2)
    mouth(c, 80, shape=O, open_=0.35)
    relaxed_arms(c, 86)
    lids(c, 96, up=0.08)
    joy(c, 104)
    body(c, 104, lean=4.0, tilt=4.0, turn=10.0)
    squash_track(c, [(0, 1.0, "ease"), (104, 0.97, "ease"), (110, 1.02, "ease"), (118, 1.0, "ease")])
    head(c, 106, turn=10.0)
    c.event("bat", 13)
    c.event("through_hole", 24)
    c.event("on_loop", 50)
    c.event("drop", 76)
    c.event("chase", 106)
    follow(c, plant=1.0, leaves_=0.6, limbs=0.3)
    return c


def suds_hiccup():
    c = Clip("suds_hiccup", 48, False, 1, "S Q",
             "Hiccups: two little jolts of its pot that bounce its leaves and its bud, a surprised look each time; "
             "a big third one, mouth open, a sheepish smile")
    idle_start(c)
    for f0, amp in ((7, 0.6), (18, 0.7), (33, 1.0)):
        squash(c, f0 - 1, 1.0)
        squash(c, f0 + 1, 1.0 + 0.05 * amp, i="snap")
        squash(c, f0 + 6, 1.0)
        hop(c, f0 - 1, 0.0)
        hop(c, f0 + 1, 0.025 * amp, i="out")
        hop(c, f0 + 5, 0.0, i="in")
        leaf_flap(c, f0, amp=0.6 * amp, layer="hic%d" % f0)
        lids(c, f0, up=0.0, shape=WIDE)
        lids(c, f0 + 6, up=0.08, shape=OPEN)
    plant_both(c, 0, w=1.0)
    mouth(c, 7, shape=O, open_=0.25)
    mouth(c, 12, shape=FLAT, width=0.1)
    mouth(c, 18, shape=O, open_=0.3)
    mouth(c, 24, shape=FLAT, width=0.1)
    mouth(c, 33, shape=O, open_=0.7)
    mouth(c, 40, shape=SMILE, width=0.5)
    fx(c, 36, blush=0.5)
    fx(c, 48, blush=0.2)
    c.event("hiccup_1", 7)
    c.event("hiccup_2", 18)
    c.event("foam_drop", 33)
    follow(c, plant=1.2, leaves_=1.0, limbs=0.4)
    return c


def think_loop():
    c = Clip("think_loop", 90, True, 1, "S B M",
             "Thinking it over: a mitten to its cheek, the eyes up to one side, the bud tipping one way then the "
             "other like a question, the leaves still")
    stand(c)
    relaxed_arms(c, 0)
    CL.hand_to_face(c, "R", 0, x=0.10, z=0.22)
    CL.hand_to_face(c, "R", 90, x=0.10, z=0.22)
    for f, a in ((0, 1.0), (45, -1.0), (90, 1.0)):
        head(c, f, tilt=4.0 * a, down=-3.0, i="smooth")
        bud(c, f, tilt=16.0 * a, nod=-4.0, i="smooth")
        stem(c, f, tilt=5.0 * a, i="smooth")
    for f, x in ((0, 0.4), (40, 0.5), (50, -0.4), (85, -0.4), (90, 0.4)):
        gaze(c, f, x, 0.6, i="smooth")
    mouth(c, 0, shape=FLAT, open_=0.0, width=-0.1)
    lids(c, 0, up=0.2, low=0.1, shape=OPEN, tilt=-2.0)
    blink(c, 60, base=0.2)
    leaf_pose(c, 0, "rest")
    fx(c, 0, blush=0.12, glow=0.0, wet=0.0)
    follow(c, plant=0.8, leaves_=0.6, limbs=0.0)
    return c


def proud_bubble():
    c = Clip("proud_bubble", 54, False, 1, "S Q M",
             "Done! a little bob of pride and its bud pops open into a flower (a pop of petals and pollen), held "
             "proudly with its leaves spread and its eyes happy, then it closes again")
    idle_start(c)
    squash_track(c, [(0, 1.0, "ease"), (14, 0.96, "ease"), (20, 1.05, "snap"), (28, 1.0, "ease")])
    body(c, 14, lean=2.0, z=-0.004)
    body(c, 20, lean=-4.0, z=0.0, i="snap")
    body(c, 44, lean=0.0)
    head(c, 20, down=-8.0)
    head(c, 46, down=0.0)
    bloom_pop(c, 19, 40, 52)
    leaf_pose(c, 14, "rest")
    leaf_pose(c, 21, "spread", k=1.0, i="out")
    leaf_pose(c, 44, "spread", k=0.8)
    leaf_pose(c, 52, "rest")
    for side in ("L", "R"):
        arm(c, side, 20, raise_=36.0, fwd=6.0, elbow=30.0, wrist=0.0, i="out")
        fingers(c, side, 20, "spread")
    relaxed_arms(c, 48)
    joy(c, 20)
    sunny(c, 48)
    fx(c, 20, blush=0.5, glow=0.5, i="out")
    fx(c, 50, blush=0.12, glow=0.0)
    c.event("bubble_grow", 19)
    c.event("proud_bubble_spawn", 31)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.4)
    return c


def sad_droop():
    c = Clip("sad_droop", 45, False, 1, "S B M",
             "Sad: it wilts, the leaves sinking until they hang, the bud bowed on its stem, the pot slumping, eyes "
             "downcast with worried brows, a wobbly mouth (holds its last frame)", hold_last=True)
    idle_start(c)
    leaf_pose(c, 6, "rest")
    leaf_pose(c, 36, "droop", k=1.0, i="out")
    stem(c, 30, lean=14.0, tilt=6.0)
    bud(c, 34, nod=36.0, tilt=10.0)
    head(c, 30, down=10.0, tilt=4.0)
    body(c, 30, lean=4.0)
    squash(c, 30, 0.97)
    for side in ("L", "R"):
        arm(c, side, 30, raise_=2.0, fwd=0.0, elbow=10.0, wrist=6.0)
        fingers(c, side, 30, "relaxed")
    lids(c, 20, up=0.35, low=0.1, shape=OPEN, tilt=12.0)
    mouth(c, 20, shape=WOBBLY, open_=0.1, width=-0.3)
    gaze(c, 24, 0.0, -0.6, wet=0.6)
    lean_light(c, 20, 0.0, 0.0, held=1.0)
    c.event("drip", 40)
    follow(c, plant=0.8, leaves_=0.8, limbs=0.3)
    return c


def nudge_knock():
    c = Clip("nudge_knock", 30, False, 1, "L S R",
             "Something is waiting for you: a little hop toward you and two knocks on the glass with its mitten, the "
             "leaves perked up, earnest eyes")
    idle_start(c)
    jump(c, 2, 6, 10, 0.03)
    plant_both(c, 2, w=1.0)
    plant_both(c, 4, w=0.0)
    plant_both(c, 9, w=0.0)
    plant_both(c, 10, w=1.0, off=(0, -0.02, 0))
    body(c, 10, lean=8.0)
    head(c, 10, down=-4.0)
    leaf_pose(c, 8, "perky", k=1.2)
    knock = dict(root=shoulder_at(30.0, 0.36), pole=(0.8, 0.5, -0.3), hand=(0.1, -0.7, 0.7), thumb=(-1.0, 0.0, 0.0),
                 clamp=True, fingers_="fist")
    arm_to(c, "L", 12, (0.22, -0.33, 0.42), **knock)
    arm_to(c, "L", 15, (0.21, -0.38, 0.40), i="snap", **knock)
    arm_to(c, "L", 17, (0.22, -0.33, 0.43), **knock)
    arm_to(c, "L", 19, (0.21, -0.38, 0.40), i="snap", **knock)
    arm_to(c, "L", 22, (0.22, -0.33, 0.42), **knock)
    for f in (15, 19):
        body(c, f - 1, lean=8.0, layer="knock")
        body(c, f, lean=10.5, i="snap", layer="knock")
        body(c, f + 2, lean=8.0, layer="knock")
    body(c, 0, lean=0.0, layer="knock")
    body(c, 24, lean=0.0, layer="knock")
    relaxed_arms(c, 29)
    body(c, 28, lean=2.0)
    lids(c, 10, up=0.0, low=0.0)
    gaze(c, 8, 0.0, 0.1, pupil=1.15)
    mouth(c, 12, shape=O, open_=0.2)
    mouth(c, 24, shape=SMILE, width=0.6)
    c.event("knock_1", 15)
    c.event("knock_2", 19)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.3)
    return c


def surprised_pop():
    c = Clip("surprised_pop", 24, False, 1, "S Q M",
             "Startled: a jump on the spot, the leaves flaring up and the bud shooting up on its stem, eyes wide; "
             "lands with a bob")
    idle_start(c)
    jump(c, 3, 7, 12, 0.07)
    plant_both(c, 2, w=1.0)
    plant_both(c, 4, w=0.0)
    plant_both(c, 11, w=0.0)
    plant_both(c, 12, w=1.0, off=(0, 0, 0))
    legs(c, 4)
    legs(c, 7, kick=6.0, out=8.0, foot_up=-16.0)
    legs(c, 11)
    squash_track(c, [(0, 1.0, "ease"), (3, 1.06, "snap"), (10, 1.0, "ease"), (12, 0.95, "out"), (18, 1.0, "ease")])
    leaf_pose(c, 2, "rest")
    leaf_pose(c, 5, "fan", k=1.0, i="out")
    leaf_pose(c, 13, "droop", k=0.25)
    leaf_pose(c, 20, "rest")
    stem(c, 3, lean=-8.0)
    stem(c, 12, lean=4.0)
    stem(c, 18)
    for side in ("L", "R"):
        arm(c, side, 4, raise_=78.0, fwd=22.0, elbow=56.0, wrist=-12.0, i="out")    # a jolt up, elbows bent
        fingers(c, side, 4, "spread", i="out")
    relaxed_arms(c, 16)
    lids(c, 2, up=0.0, low=0.0, shape=WIDE)
    lids(c, 18, up=0.08, shape=OPEN)
    mouth(c, 2, shape=O, open_=0.6)
    mouth(c, 18, shape=SMILE, width=0.3)
    gaze(c, 2, pupil=0.75)
    gaze(c, 18, pupil=1.0)
    c.event("film_pop", 2)
    c.event("jump", 3)
    c.event("land", 12)
    follow(c, plant=1.2, leaves_=1.2, limbs=0.4)
    return c


def quiet_call_loop():
    c = Clip("quiet_call_loop", 120, True, 2, "L B",
             "During a call, quiet as a mouse: a mitten over its mouth, the leaves folded softly down, slow breaths, "
             "a glance now and then")
    stand(c)
    relaxed_arms(c, 0)
    CL.hand_to_mouth(c, "R", 0)
    CL.hand_to_mouth(c, "R", 120)
    for f, b in ((0, 0.0), (60, 1.0), (120, 0.0)):
        leaf_pose(c, f, {"L": (-10 + 4 * b, 0, -4), "R": (-10 + 4 * b, 0, -4), "B": (-6, 0, 0)}, i="smooth")
    squash_track(c, [(0, 0.995, "smooth"), (60, 1.01, "smooth"), (120, 0.995, "smooth")])
    bud(c, 0, nod=8.0)
    bud(c, 120, nod=8.0)
    lids(c, 0, up=0.3, low=0.1, shape=OPEN)
    mouth(c, 0, shape=FLAT, open_=0.0, width=-0.2)
    for f, x in ((0, 0.0), (40, 0.0), (48, 0.5), (66, 0.5), (74, 0.0), (120, 0.0)):
        gaze(c, f, x, 0.0, i="smooth")
    blink(c, 90, base=0.3)
    fx(c, 0, blush=0.15, glow=0.0, wet=0.0)
    follow(c, plant=0.4, leaves_=0.4, limbs=0.0)
    return c


def focus_loop():
    c = Clip("focus_loop", 180, True, 1, "B",
             "Focus: very still, half lids, a slow 6 s breath that barely lifts its leaves, the bud steady")
    for f, b in ((0, 0.0), (90, 1.0), (180, 0.0)):
        leaf_pose(c, f, {"L": (3 * b, 0, 2), "R": (3 * b, 0, 2), "B": (2 * b, 0, 0)}, i="smooth")
    squash_track(c, [(0, 0.998, "smooth"), (90, 1.008, "smooth"), (180, 0.998, "smooth")])
    lids(c, 0, up=0.5, low=0.15, shape=OPEN)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.1)
    gaze(c, 0, 0.0, -0.1, pupil=1.0)
    blink(c, 120, base=0.5, dur=7)
    fx(c, 0, blush=0.1, glow=0.0, wet=0.0)
    return c


def recolor_wash():
    c = Clip("recolor_wash", 48, False, 2, "S M",
             "A new colour washes over it: a surprised look down at itself, a delighted spin on the spot, then a "
             "shake from its pot to its leaves to settle it")
    idle_start(c)
    gaze(c, 6, 0.0, -0.7)
    head(c, 8, down=10.0)
    lids(c, 12, up=0.0, shape=WIDE)
    mouth(c, 12, shape=O, open_=0.4)
    head(c, 16, down=-4.0)
    body(c, 14, turn=0.0)
    body(c, 20, turn=30.0, i="out")
    body(c, 26, turn=0.0)
    for f, a in ((22, 1.0), (24, -1.0), (26, 1.0), (28, -1.0), (30, 0.0)):
        body(c, f, tilt=5.0 * a, i="smooth", layer="shake")
    body(c, 0, tilt=0.0, layer="shake")
    leaf_shiver(c, 22, 36, amp=10.0)
    joy(c, 30)
    sunny(c, 44)
    fx(c, 30, blush=0.4)
    fx(c, 46, blush=0.12)
    c.event("film_pop", 14)
    c.event("wipe_start", 15)
    c.event("shake", 22)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.3)
    return c


CORE = [idle_breathe, idle_lookaround, roll_loop, dizzy, sleep_enter, sleep_loop, sleepy_yawn, pet_loop,
        grabbed_kick, grabbed_dangle, fall_tumble, land_bounce, cling_wall_loop, wall_hop_down, hang_top_loop,
        hang_snap_drop, chase_hoop_jump, eat_berry, play_marble, suds_hiccup, think_loop, proud_bubble, sad_droop,
        nudge_knock, surprised_pop, dance_loop, quiet_call_loop, focus_loop, recolor_wash]
