"""Sprig's idle scenes: the little acts it plays now and then while it rests, among its fidgets (a look round, a
scratch, a shift, its leaves shaken out). Each is a tiny story with a payoff, played once from its rest pose
(`idle_breathe`'s) and back to it, in place, so the engine crossfades it in and out over its procedural layers:
twirling its stem in a daydream until it is caught, a leaf that keeps flopping down, a finger in its soil, a leaf
fanned in the heat, a sniff of its own bud, wriggling its feet in like roots, a leaf polished till it shines.
Authored for the screen-right side as every clip (creature left, +X)."""

import math

from mathutils import Vector

import sprig_spec as S
from sprig_clips import (CLOSED, FLAT, HAPPY, LEAF_POSES, LEAF_SHARE, O, OPEN, OPEN_SMILE, SMILE, SPARKLE, WIDE, arm,
                         arm_to, blink, bloom, body, bud, clasp, fingers, follow, fx, gaze, hand_to_face, hand_to_mouth,
                         head, leaf, leaf_matrix, leaf_pose, leaf_shiver, lids, mouth, nod, osc, own_clip,
                         relaxed_arms, shoulder_at, squash_track, stem, sunny, tiptoe)
from sprig_clips_core import idle_start


# ================================================================ helpers
def leaf_at(nm, s, lift=0.0, swing=0.0, roll=0.0):
    """Where a point `s` along leaf `nm`'s blade (0 its base, 1 its tip) is in the rest frame with the leaf posed
    so (the pot still): the petiole turned about its root, the blade after it about its base."""
    base, bb, _, _, _ = S.LEAVES[nm]
    m1 = leaf_matrix(nm, lift * LEAF_SHARE[0][0], swing * LEAF_SHARE[0][1], roll * LEAF_SHARE[0][2])
    m2 = leaf_matrix(nm, lift * LEAF_SHARE[1][0], swing * LEAF_SHARE[1][1], roll * LEAF_SHARE[1][2])
    p = Vector(S.leaf_point(nm, s))
    b0, b1 = Vector(base), Vector(bb)
    return tuple(b0 + m1 @ (b1 - b0) + m1 @ m2 @ (p - b1))


def twirl(c, f0, f1, period, amp, layer="twirl"):
    """The stem circling round on itself like a lock of hair twirled round a finger: its top drawn round a small
    circle (toward screen right, away, toward screen left, toward the viewer), eased in from f0 and out by f1."""
    stem(c, f0, 0.0, 0.0, i="smooth", layer=layer)
    f = f0 + 4
    while f < f1 - 6:
        t = (f - f0) / float(period)
        env = min(1.0, (f - f0) / 14.0, (f1 - f) / 14.0)
        a = 2.0 * math.pi * t
        stem(c, f, lean=amp * env * -math.cos(a) * 0.8, tilt=amp * env * math.sin(a), i="smooth", layer=layer)
        f += 4
    stem(c, f1, 0.0, 0.0, i="smooth", layer=layer)


# ================================================================ a daydream, caught
def stem_twirl():
    c = own_clip("stem_twirl", 132, False, 2, "S B F",
                 "A daydream: its eyes drift up and away, a mitten comes up under its cheek and it twirls its stem "
                 "round and round like a lock of hair, the bud circling, humming, blushing; it catches you looking: "
                 "the stem snaps straight, the bud wobbling, a blush, and it looks away whistling, all innocence, "
                 "then a shy smile back at you")
    idle_start(c)
    # it drifts off: the eyes up and away to screen left, soft lids, a sigh in
    gaze(c, 4, 0.0, 0.0)
    gaze(c, 14, -0.45, 0.55, i="smooth")
    lids(c, 6, up=0.08, low=0.0, shape=OPEN)
    lids(c, 16, up=0.45, low=0.12, shape=OPEN)
    mouth(c, 12, shape=SMILE, open_=0.0, width=0.6)
    squash_track(c, [(0, 1.0, "ease"), (14, 1.016, "smooth"), (30, 1.0, "smooth"), (84, 1.0, "ease"),
                     (88, 1.03, "out"), (96, 0.99, "ease"), (104, 1.0, "ease")])
    # the mitten up under its cheek (screen left), the pot cocked onto it
    hand_to_face(c, "R", 20, x=0.16, z=0.245, out=0.03)
    hand_to_face(c, "R", 82, x=0.16, z=0.245, out=0.03)
    head(c, 10, tilt=0.0, down=0.0)
    head(c, 22, tilt=-6.0, down=-3.0, turn=-3.0)
    for f, a in ((34, 1.0), (50, -1.0), (66, 1.0), (82, 0.0)):
        head(c, f, tilt=-6.0 + 1.5 * a, down=-3.0, turn=-3.0, i="smooth")
    body(c, 22, tilt=-2.0)
    body(c, 82, tilt=-2.0)
    # the twirl: twice round, the bud trailing round after it
    twirl(c, 22, 86, 30, 22.0)
    # humming, a slow dreamy blink, the blush rising
    for f in (30, 52):
        mouth(c, f, shape=O, open_=0.06, width=-0.25, i="smooth")
        mouth(c, f + 10, shape=SMILE, open_=0.0, width=0.7, i="smooth")
    lids(c, 60, up=0.45, low=0.12, shape=OPEN)
    lids(c, 64, up=0.85, low=0.1, shape=OPEN, i="smooth")
    lids(c, 70, up=0.45, low=0.12, shape=OPEN, i="smooth")
    fx(c, 10, blush=0.12)
    fx(c, 40, blush=0.4, i="smooth")
    leaf_pose(c, 24, "rest")
    leaf_pose(c, 44, {"L": (6, 4, 6), "R": (-4, 2, 4), "B": (4, 0, 0)}, i="smooth")
    leaf_pose(c, 70, {"L": (-3, 2, 4), "R": (6, 4, 6), "B": (2, 0, 0)}, i="smooth")
    # caught: the eyes snap to you, the stem snaps straight, the mitten drops
    gaze(c, 82, -0.45, 0.55)
    gaze(c, 85, 0.0, 0.02, pupil=1.15, i="out")
    lids(c, 82, up=0.45, low=0.12, shape=OPEN)
    lids(c, 85, up=0.0, low=0.0, shape=WIDE, i="out")
    mouth(c, 84, shape=SMILE, width=0.7)
    mouth(c, 86, shape=O, open_=0.3, width=-0.2, i="out")
    head(c, 82, tilt=-6.0, down=-3.0, turn=-3.0)
    head(c, 87, tilt=0.0, down=-2.0, turn=0.0, i="out")
    body(c, 87, tilt=0.0, i="out")
    relaxed_arms(c, 90, i="out")
    fx(c, 84, blush=0.4)
    fx(c, 92, blush=0.7, i="out")
    c.event("squeak", 86)
    # all innocence: it looks away, whistling, the leaves held stiff and straight
    gaze(c, 93, 0.0, 0.02)
    gaze(c, 97, 0.55, 0.45, pupil=1.0, i="out")
    lids(c, 95, up=0.15, low=0.05, shape=OPEN)
    mouth(c, 95, shape=O, open_=0.12, width=-0.45)
    head(c, 96, tilt=3.0, down=-4.0, turn=6.0)
    body(c, 96, turn=6.0, tilt=1.0)
    body(c, 116, turn=0.0, tilt=0.0)
    for f in (100, 104, 108, 112):
        c.k("crown", f, rot=(0.0, 1.5 if (f // 4) % 2 else -1.5, 0.0), i="smooth", layer="whistle")
    c.k("crown", 0, rot=(0.0, 0.0, 0.0), layer="whistle")
    c.k("crown", 96, rot=(0.0, 0.0, 0.0), layer="whistle")
    c.k("crown", 115, rot=(0.0, 0.0, 0.0), layer="whistle")
    leaf_pose(c, 86, "perky", k=0.8, i="out")
    leaf_pose(c, 110, "perky", k=0.6)
    # a shy smile back at you
    gaze(c, 114, 0.55, 0.45)
    gaze(c, 118, 0.0, 0.05, i="out")
    head(c, 116, tilt=0.0, down=0.0, turn=0.0)
    lids(c, 116, up=0.15, low=0.05, shape=OPEN)
    lids(c, 119, up=0.8, shape=HAPPY)
    mouth(c, 116, shape=SMILE, width=0.75)
    leaf_pose(c, 124, "rest")
    sunny(c, 128)
    fx(c, 110, blush=0.6)
    fx(c, 130, blush=0.12)
    follow(c, plant=1.1, leaves_=0.9, limbs=0.3)
    return c


# ================================================================ a leaf that will not stay up
# its blade starts inside the rim, so a flop lays it limp and flat over the rim, face up, its tip hanging past it
FLOP = dict(lift=-17.0, swing=10.0, roll=-55.0)
FLOP_BOUNCE = dict(lift=-10.0, swing=8.0, roll=-44.0)
PROP = dict(lift=-5.0, swing=6.0, roll=-24.0)        # half way back up on its mitten


def leaf_flop():
    c = own_clip("leaf_flop", 162, False, 2, "S B F",
                 "A leaf that will not stay up: its leaf on screen right flops flat over its rim, limp; it looks, a "
                 "little 'o', props it back up with its mitten and lets go carefully, holding its breath; it stays, a "
                 "proud nod, "
                 "and the moment it looks away it flops again. A flat look at you; a determined little shake of its "
                 "whole pot and all three leaves spring up perky, the culprit last, and it stays")
    idle_start(c)
    # flop: it falls limp, a bounce at the bottom
    leaf(c, "L", 6, 0, 0, 0, layer="flop")
    leaf(c, "L", 12, i="in", layer="flop", **FLOP)
    leaf(c, "L", 16, **FLOP_BOUNCE, layer="flop")
    leaf(c, "L", 20, **FLOP, layer="flop")
    # it looks: eyes snap to it, a little 'o'
    gaze(c, 13, 0.0, 0.0)
    gaze(c, 16, 0.75, 0.1, i="out")
    lids(c, 15, up=0.0, low=0.0, shape=WIDE)
    mouth(c, 15, shape=O, open_=0.25, width=-0.2)
    head(c, 18, turn=8.0, tilt=4.0, down=2.0)
    # propped back up: the mitten under its blade, a push up and a flick
    under = leaf_at("L", 0.9, **FLOP)
    push = leaf_at("L", 0.9, **PROP)
    arm_to(c, "L", 26, (under[0] + 0.04, under[1] - 0.02, under[2] - 0.05), root=shoulder_at(14.0, 0.38),
           pole=(0.8, 0.3, -0.5), hand=(0.2, -0.25, 1.0), thumb=(-1.0, -0.2, 0.0), clamp=True, fingers_="open")
    arm_to(c, "L", 31, (under[0], under[1], under[2] - 0.035), root=shoulder_at(14.0, 0.40),
           pole=(0.8, 0.3, -0.5), hand=(0.1, -0.2, 1.0), thumb=(-1.0, -0.2, 0.0), clamp=True, fingers_="open")
    arm_to(c, "L", 40, (push[0], push[1], push[2] - 0.035), root=shoulder_at(14.0, 0.42),
           pole=(0.8, 0.3, -0.5), hand=(0.1, -0.2, 1.0), thumb=(-1.0, -0.2, 0.0), clamp=True, fingers_="open")
    arm_to(c, "L", 44, (push[0] + 0.01, push[1], push[2] - 0.01), root=shoulder_at(14.0, 0.43),
           pole=(0.8, 0.3, -0.5), hand=(0.0, -0.2, 1.0), thumb=(-1.0, -0.2, 0.0), clamp=True, i="out",
           fingers_="spread")
    leaf(c, "L", 31, **FLOP, layer="flop")
    leaf(c, "L", 40, **PROP, layer="flop")
    leaf(c, "L", 45, lift=4.0, swing=-2.0, roll=4.0, i="out", layer="flop")
    leaf(c, "L", 50, lift=-1.0, layer="flop")
    leaf(c, "L", 56, lift=0.0, layer="flop")
    body(c, 24, tilt=-2.0, turn=3.0)
    head(c, 30, turn=10.0, tilt=5.0, down=-2.0)
    mouth(c, 30, shape=FLAT, width=-0.1)
    lids(c, 30, up=0.2, low=0.15, shape=OPEN, tilt=-3.0)
    # careful... the mitten hovering under it, holding its breath
    arm_to(c, "L", 58, (push[0] + 0.01, push[1], push[2] - 0.04), root=shoulder_at(14.0, 0.42),
           pole=(0.8, 0.3, -0.5), hand=(0.0, -0.2, 1.0), thumb=(-1.0, -0.2, 0.0), clamp=True, fingers_="spread")
    lids(c, 46, up=0.0, low=0.0, shape=WIDE, tilt=0.0)
    mouth(c, 46, shape=FLAT, width=-0.4)
    gaze(c, 46, 0.7, 0.45, pupil=1.1)
    squash_track(c, [(0, 1.0, "ease"), (44, 1.0, "ease"), (50, 1.022, "ease"), (60, 1.022, "ease"),
                     (66, 0.99, "ease"), (72, 1.0, "ease")])
    # it stays: a breath out, a proud nod, the mitten down; then it beams at you, proud of itself
    mouth(c, 62, shape=SMILE, open_=0.0, width=0.75)
    lids(c, 62, up=0.85, shape=HAPPY)
    nod(c, 63, amp=8.0, dur=9)
    relaxed_arms(c, 70)
    gaze(c, 66, 0.0, 0.05, pupil=1.0)
    head(c, 68, turn=0.0, tilt=0.0, down=0.0)
    body(c, 68, tilt=0.0, turn=0.0)
    lids(c, 72, up=0.05, low=0.0, shape=OPEN, i="out")
    mouth(c, 72, shape=SMILE, open_=0.0, width=0.9)
    fx(c, 62, blush=0.3)
    # and behind its back the leaf flops again; it beams on a beat, then its eyes slide to it
    leaf(c, "L", 78, 0, 0, 0, layer="flop")
    leaf(c, "L", 83, i="in", layer="flop", **FLOP)
    leaf(c, "L", 87, **FLOP_BOUNCE, layer="flop")
    leaf(c, "L", 91, **FLOP, layer="flop")
    gaze(c, 88, 0.0, 0.05)
    gaze(c, 92, 0.7, 0.0, i="out")
    mouth(c, 86, shape=SMILE, width=0.9)
    mouth(c, 92, shape=FLAT, width=0.1)
    lids(c, 90, up=0.05, low=0.0, shape=OPEN)
    lids(c, 93, up=0.35, low=0.15, shape=OPEN)
    # a flat look at you, held
    gaze(c, 98, 0.7, 0.0)
    gaze(c, 101, 0.0, 0.03, i="out")
    lids(c, 101, up=0.5, low=0.18, shape=OPEN, tilt=0.0)
    mouth(c, 101, shape=FLAT, width=-0.15)
    fx(c, 90, blush=0.3)
    fx(c, 102, blush=0.12)
    # hmph: a squint, a crouch, and a shake of its whole pot; the leaves spring up perky
    lids(c, 110, up=0.5, low=0.18, shape=OPEN, tilt=0.0)
    lids(c, 113, up=0.45, low=0.35, shape=OPEN, tilt=-7.0)
    mouth(c, 113, shape=FLAT, width=-0.35)
    squash_track(c, [(106, 1.0, "ease"), (113, 0.955, "ease"), (116, 1.05, "out"), (122, 0.985, "ease"),
                     (128, 1.0, "ease")])
    for k, f in enumerate(range(115, 129, 2)):
        a = (1 if k % 2 == 0 else -1) * (1.0 - (f - 115) / 16.0)
        body(c, f, turn=10.0 * a, tilt=2.5 * a, i="smooth")
    body(c, 113, turn=0.0, tilt=0.0)
    body(c, 130, turn=0.0, tilt=0.0)
    leaf_shiver(c, 115, 129, amp=10.0, period=3)
    leaf_pose(c, 114, "rest")
    leaf_pose(c, 118, "perky", k=1.3, i="out")
    leaf(c, "L", 114, **FLOP, layer="flop")
    leaf(c, "L", 121, lift=0.0, layer="flop", i="out")
    stem(c, 113, lean=3.0)
    stem(c, 118, lean=-5.0, i="out")
    stem(c, 126)
    # there: a satisfied nod, an eye on the culprit, which stays up
    lids(c, 120, up=0.85, shape=HAPPY, tilt=0.0)
    mouth(c, 120, shape=OPEN_SMILE, open_=0.3, width=0.6)
    nod(c, 122, amp=7.0, dur=8, layer="nod2")
    gaze(c, 132, 0.05, 0.0)
    gaze(c, 136, 0.65, 0.4)
    lids(c, 134, up=0.2, low=0.15, shape=OPEN, tilt=-3.0)
    mouth(c, 134, shape=FLAT, width=0.1)
    head(c, 136, turn=6.0, tilt=3.0)
    leaf_pose(c, 140, "perky", k=0.5)
    gaze(c, 147, 0.0, 0.05)
    head(c, 149, turn=0.0, tilt=0.0)
    leaf_pose(c, 154, "rest")
    sunny(c, 149, smile=0.65)
    sunny(c, 158)
    follow(c, plant=1.1, leaves_=0.9, limbs=0.3)
    return c


# ================================================================ a finger in its soil
POKE = (0.075, -0.150, 0.522)       # into its soil just inside the rim's front, a little to screen right


def soil_check():
    c = own_clip("soil_check", 138, False, 2, "S B F",
                 "A gardener's check: it peers down into its pot, pokes a nub of its mitten into its soil and "
                 "wiggles it; out, held up to its eyes, its nubs rubbed together: dry. A worried little 'o', its "
                 "leaves sagging; then it looks up at you with big hopeful eyes, mittens clasped, a hopeful bob: "
                 "water me? A brave little smile, and back to its rest")
    idle_start(c)
    # it peers down into its pot
    gaze(c, 4, 0.0, 0.0)
    gaze(c, 10, 0.15, -0.75, i="smooth")
    head(c, 6, down=0.0)
    head(c, 16, down=14.0, tilt=2.0)
    body(c, 16, lean=3.0)
    mouth(c, 10, shape=FLAT, width=0.1)
    lids(c, 12, up=0.2, low=0.1, shape=OPEN)
    # the mitten up over its rim, a little lift, and poked into its soil
    arm_to(c, "L", 20, (POKE[0] + 0.07, POKE[1] - 0.06, POKE[2] + 0.02), root=shoulder_at(30.0, 0.42),
           pole=(1.0, 0.1, 0.2), hand=(-0.4, -0.2, 0.9), thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="point")
    arm_to(c, "L", 26, (POKE[0] + 0.01, POKE[1] - 0.01, POKE[2] + 0.06), root=shoulder_at(36.0, 0.45),
           pole=(1.0, 0.1, 0.2), hand=(-0.25, 0.2, -1.0), thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="point",
           i="out")
    arm_to(c, "L", 31, POKE, root=shoulder_at(36.0, 0.45), pole=(1.0, 0.1, 0.2), hand=(-0.25, 0.2, -1.0),
           thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="point", i="in")
    arm_to(c, "L", 46, POKE, root=shoulder_at(36.0, 0.45), pole=(1.0, 0.1, 0.2), hand=(-0.25, 0.2, -1.0),
           thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="point")
    # a wiggle in the soil, concentrating
    c.k("hand_L", 0, rot=(0, 0, 0), layer="wiggle")
    for f, a in ((33, 0.0), (35, 1.0), (37, -1.0), (39, 1.0), (41, -1.0), (43, 0.0)):
        c.k("hand_L", f, rot=(0.0, 0.0, 12.0 * a), i="smooth", layer="wiggle")
    squash_track(c, [(0, 1.0, "ease"), (29, 1.0, "ease"), (31, 0.985, "out"), (36, 1.0, "ease")])
    lids(c, 31, up=0.35, low=0.3, shape=OPEN, tilt=-4.0)
    mouth(c, 32, shape=FLAT, width=-0.25)
    # out, and up to its eyes: its nubs rubbed together
    arm_to(c, "L", 52, (POKE[0] + 0.03, POKE[1] - 0.03, POKE[2] + 0.04), root=shoulder_at(36.0, 0.45),
           pole=(1.0, 0.1, 0.2), hand=(-0.25, -0.1, 1.0), thumb=(-0.3, -1.0, 0.0), clamp=True, i="out",
           fingers_="point")
    hand_to_face(c, "L", 60, x=0.08, z=0.37, out=0.10, fingers_="cup")
    hand_to_face(c, "L", 80, x=0.08, z=0.37, out=0.10, fingers_="cup")
    head(c, 52, down=14.0, tilt=2.0)
    head(c, 60, down=4.0, tilt=3.0, turn=4.0)
    body(c, 58, lean=0.0)
    gaze(c, 56, 0.3, 0.3, pupil=1.0)
    c.k("hand_L", 0, rot=(0, 0, 0), layer="rub")
    for f, a in ((63, 0.0), (66, 1.0), (69, -1.0), (72, 1.0), (75, -1.0), (78, 0.0)):
        c.k("hand_L", f, rot=(0.0, 10.0 * a, 0.0), i="smooth", layer="rub")
    lids(c, 56, up=0.1, low=0.05, shape=OPEN, tilt=0.0)
    mouth(c, 56, shape=FLAT, width=0.0)
    for f, k in ((64, 1.0), (67, 0.0), (70, 1.0), (73, 0.0), (76, 1.0), (79, 0.0)):
        fingers(c, "L", f, {"thumb": (44.0 * k + 20.0 * (1 - k), 10.0 - 14 * k), "index": (28.0, 4.0 + 6 * k),
                            "middle": (30.0, 0.0), "pinky": (32.0, -4.0)}, i="smooth")
    # dry: a worried little 'o', the leaves sagging, the bud bowing
    mouth(c, 72, shape=O, open_=0.22, width=-0.3)
    lids(c, 72, up=0.12, low=0.08, shape=OPEN, tilt=9.0)
    leaf_pose(c, 66, "rest")
    leaf_pose(c, 82, "droop", k=0.6)
    bud(c, 66, nod=0.0)
    bud(c, 82, nod=26.0, tilt=6.0)
    stem(c, 66)
    stem(c, 82, lean=8.0, tilt=4.0)
    squash_track(c, [(66, 1.0, "ease"), (72, 1.015, "ease"), (82, 0.975, "ease"), (90, 1.0, "ease")])
    # water me? big hopeful eyes up at you, mittens clasped, a hopeful bob up on its toes
    gaze(c, 84, 0.0, 0.08, pupil=1.3, wet=0.7, i="out")
    head(c, 82, down=-2.0, tilt=4.0, turn=6.0)
    head(c, 88, down=-6.0, tilt=-7.0, turn=0.0)
    clasp(c, 90, z=0.19)
    clasp(c, 104, z=0.19)
    lids(c, 86, up=0.0, low=0.0, shape=OPEN, tilt=10.0)
    mouth(c, 86, shape=O, open_=0.12, width=-0.35)
    tiptoe(c, 0, 0.0)
    tiptoe(c, 90, 0.0)
    tiptoe(c, 95, 10.0, i="out")
    tiptoe(c, 101, 0.0)
    squash_track(c, [(95, 1.025, "out"), (101, 1.0, "ease")])
    blink(c, 98, base=0.0)
    fx(c, 86, blush=0.12)
    fx(c, 94, blush=0.35)
    # a brave little smile; it lets it go
    mouth(c, 108, shape=SMILE, width=0.55)
    lids(c, 108, up=0.0, low=0.0, shape=OPEN, tilt=10.0)
    lids(c, 112, up=0.8, shape=HAPPY, tilt=0.0)
    gaze(c, 112, 0.0, 0.05, pupil=1.0, wet=0.0)
    head(c, 112, down=0.0, tilt=0.0)
    leaf_pose(c, 106, "droop", k=0.6)
    leaf_pose(c, 114, "perky", k=0.5, i="out")
    leaf_pose(c, 126, "rest")
    bud(c, 106, nod=26.0, tilt=6.0)
    bud(c, 116, nod=-6.0, tilt=0.0)
    bud(c, 126, nod=0.0, tilt=0.0)
    stem(c, 106, lean=8.0, tilt=4.0)
    stem(c, 116, lean=0.0, tilt=0.0)
    relaxed_arms(c, 118)
    sunny(c, 128)
    fx(c, 132, blush=0.12)
    follow(c, plant=1.0, leaves_=0.9, limbs=0.3)
    return c


# ================================================================ hot: a leaf for a fan
FAN = dict(lift=14.0, swing=30.0, roll=10.0)        # raised by its brow and turned to its face, over the rim
FAN_BUD = dict(lift=52.0, swing=8.0, roll=40.0)     # up by its bud


def leaf_fan():
    c = own_clip("leaf_fan", 126, False, 2, "S B F",
                 "Warm in the sun: a puff, half lids, its leaves sagging; it raises its leaf on screen left by its "
                 "brow, turns it to its face and fans itself, eyes closed in relief; then it looks up at its bud, "
                 "wilting in the heat too, and fans it: the bud sways in the breeze and perks up, a little sigh of a "
                 "bloom; a contented 'ahh' and the leaf goes back")
    idle_start(c)
    # hot: a puff, half lids, a slump, the glow of the sun on it
    mouth(c, 6, shape=O, open_=0.3, width=-0.1)
    lids(c, 6, up=0.45, low=0.1, shape=OPEN, tilt=4.0)
    gaze(c, 6, 0.0, -0.1)
    squash_track(c, [(0, 1.0, "ease"), (4, 1.015, "ease"), (10, 0.975, "ease"), (60, 0.985, "ease"),
                     (100, 0.985, "ease"), (108, 1.02, "ease"), (118, 1.0, "ease")])
    fx(c, 2, blush=0.12, glow=0.0)
    fx(c, 12, blush=0.35, glow=0.35)
    leaf_pose(c, 4, "rest")
    leaf_pose(c, 12, "droop", k=0.3)
    bud(c, 4, nod=0.0)
    bud(c, 14, nod=12.0)
    # the leaf on screen left turned to its face (a wind-up up first), and fanned hard and fast, down and up
    leaf(c, "R", 12, -11.4, 2.4, -3.6)
    leaf(c, "R", 17, lift=34.0, swing=6.0, roll=12.0, i="out")
    leaf(c, "R", 22, **FAN)
    k = 0
    for f in range(24, 56, 3):
        a = 1.0 if k % 2 == 0 else -1.0
        leaf(c, "R", f, lift=FAN["lift"] - 4.0 * a, swing=FAN["swing"] + 24.0 * a, roll=FAN["roll"] + 4.0 * a,
             i="smooth", layer="main")
        k += 1
    leaf(c, "R", 58, **FAN)
    head(c, 18, tilt=-6.0, down=-4.0, turn=-6.0)
    head(c, 56, tilt=-6.0, down=-4.0, turn=-6.0)
    for f, a in ((24, 0.0), (27, 1.0), (30, -1.0), (33, 1.0), (36, -1.0), (39, 1.0), (42, -1.0), (45, 1.0),
                 (48, -1.0), (51, 1.0), (54, 0.0)):
        c.k("crown", f, rot=(0.0, 1.2 * a, 0.0), i="smooth", layer="gust")
    c.k("crown", 0, rot=(0.0, 0.0, 0.0), layer="gust")
    mouth(c, 24, shape=SMILE, open_=0.0, width=0.6)
    lids(c, 24, up=1.0, low=0.0, shape=CLOSED, tilt=0.0)
    gaze(c, 24, 0.0, 0.0)
    for f in range(26, 56, 6):
        c.k("bud", f, rot=(0.0, 0.0, 0.0), i="smooth", layer="breeze")
        c.k("bud", f + 3, rot=(0.0, -3.0, 0.0), i="smooth", layer="breeze")
    c.k("bud", 0, rot=(0.0, 0.0, 0.0), layer="breeze")
    c.k("bud", 58, rot=(0.0, 0.0, 0.0), i="smooth", layer="breeze")
    # its bud wilting too: it looks up at it, and fans it
    gaze(c, 58, 0.0, 0.0)
    gaze(c, 62, -0.1, 0.9, i="out")
    lids(c, 58, up=1.0, shape=CLOSED)
    lids(c, 61, up=0.0, low=0.0, shape=OPEN, tilt=6.0)
    mouth(c, 61, shape=O, open_=0.15, width=-0.3)
    head(c, 62, tilt=-2.0, down=-12.0, turn=-2.0)
    bud(c, 56, nod=12.0)
    bud(c, 62, nod=22.0, tilt=6.0)
    leaf(c, "R", 66, **FAN_BUD)
    k = 0
    for f in range(68, 98, 3):
        a = 1.0 if k % 2 == 0 else -1.0
        leaf(c, "R", f, lift=FAN_BUD["lift"] + 14.0 * a, swing=FAN_BUD["swing"] + 6.0 * a, roll=FAN_BUD["roll"],
             i="smooth")
        k += 1
    leaf(c, "R", 99, **FAN_BUD)
    # the bud sways in the breeze and perks up, a little sigh of a bloom
    for f, a in ((70, 1.0), (76, -1.0), (82, 1.0), (88, -0.6), (94, 0.0)):
        bud(c, f, nod=22.0 - 30.0 * (f - 62) / 32.0, tilt=10.0 * a, i="smooth")
    stem(c, 66, tilt=0.0, lean=0.0)
    stem(c, 76, tilt=-6.0, lean=-2.0, i="smooth")
    stem(c, 90, tilt=-3.0, lean=-2.0, i="smooth")
    stem(c, 100, tilt=0.0, lean=0.0)
    bloom(c, 0, 0.0, pollen=0.0)
    bloom(c, 80, 0.0, pollen=0.0)
    bloom(c, 88, 0.32, pollen=0.25, i="out")
    bloom(c, 98, 0.0, pollen=0.0)
    mouth(c, 72, shape=SMILE, width=0.5)
    lids(c, 72, up=0.6, shape=HAPPY, tilt=0.0)
    mouth(c, 88, shape=OPEN_SMILE, open_=0.3, width=0.6)
    # ahh: the leaf back down, a breath out, cool again
    leaf(c, "R", 106, lift=-6.0, swing=4.0, roll=4.0)
    leaf(c, "R", 112, lift=7.0, swing=2.0, roll=3.0)
    for nm in ("L", "B"):
        dl, ds, dr = LEAF_POSES["droop"][nm]
        pl, ps, pr = (18, 6, 8) if nm == "L" else (12, 0, 0)
        leaf(c, nm, 98, lift=dl * 0.3, swing=ds * 0.3, roll=dr * 0.3)
        leaf(c, nm, 108, lift=pl * 0.4, swing=ps * 0.4, roll=pr * 0.4)
    leaf_pose(c, 120, "rest")
    head(c, 98, tilt=-2.0, down=-12.0, turn=-2.0)
    head(c, 108, tilt=0.0, down=0.0, turn=0.0)
    gaze(c, 104, 0.0, 0.05)
    bud(c, 98, nod=-8.0, tilt=0.0)
    bud(c, 112, nod=0.0, tilt=0.0)
    mouth(c, 104, shape=O, open_=0.15, width=-0.1)
    lids(c, 104, up=0.8, shape=HAPPY)
    mouth(c, 112, shape=SMILE, width=0.7)
    fx(c, 96, blush=0.35, glow=0.35)
    fx(c, 112, blush=0.12, glow=0.0)
    sunny(c, 120)
    follow(c, plant=1.0, leaves_=0.7, limbs=0.3)
    return c


# ================================================================ a sniff of its own bud
SNIFF = dict(lean=22.0, tilt=52.0)


def bud_sniff():
    c = own_clip("bud_sniff", 126, False, 2, "S B F",
                 "It bows its stem down to bring its bud to its face, eyes crossing up at it; sniff, sniff; the bud "
                 "opens a crack and breathes a little pollen, and it takes a long dreamy sniff, eyes shut, blushing; "
                 "it swoons, tipping back on its heels, mittens out, catches itself with a wobble as the stem springs "
                 "back up, and giggles behind a mitten")
    idle_start(c)
    # a curious look up at its bud
    gaze(c, 4, 0.0, 0.0)
    gaze(c, 10, 0.0, 0.85, i="out")
    lids(c, 10, up=0.0, low=0.0, shape=OPEN)
    head(c, 6, down=0.0)
    head(c, 12, down=-8.0)
    # the stem bows over toward its face, the bud nodding down to it
    stem(c, 12, 0.0, 0.0)
    stem(c, 26, **SNIFF)
    stem(c, 70, **SNIFF)
    bud(c, 12, nod=0.0)
    bud(c, 26, nod=30.0, tilt=42.0)
    bud(c, 66, nod=30.0, tilt=42.0)
    leaf_pose(c, 12, "rest")
    leaf_pose(c, 26, {"L": (-6, 6, 8), "R": (-6, 6, 8), "B": (-4, 0, 0)})
    gaze(c, 24, 0.3, 0.85, pupil=1.0)
    gaze(c, 28, 0.6, 0.55, pupil=1.1)
    lids(c, 28, up=0.15, low=0.1, shape=OPEN, tilt=-2.0)
    head(c, 26, down=-6.0, turn=10.0, tilt=6.0)
    # sniff, sniff
    squash_track(c, [(0, 1.0, "ease"), (30, 1.0, "ease"), (32, 1.02, "out"), (35, 1.005, "ease"), (37, 1.024, "out"),
                     (41, 1.0, "ease"), (46, 1.0, "ease"), (60, 1.045, "smooth"), (66, 1.04, "ease"),
                     (72, 0.975, "ease"), (78, 1.0, "ease")])
    mouth(c, 30, shape=FLAT, width=-0.1)
    mouth(c, 32, shape=O, open_=0.08, width=-0.4, i="out")
    mouth(c, 35, shape=FLAT, width=-0.1)
    mouth(c, 37, shape=O, open_=0.08, width=-0.4, i="out")
    mouth(c, 40, shape=FLAT, width=0.0)
    # the bud opens a crack, a breath of pollen
    bloom(c, 0, 0.0, pollen=0.0)
    bloom(c, 40, 0.0, pollen=0.0)
    bloom(c, 45, 0.38, pollen=0.6, i="out")
    bloom(c, 66, 0.34, pollen=0.4)
    bloom(c, 76, 0.0, pollen=0.0)
    c.event("pollen", 45)
    lids(c, 44, up=0.0, low=0.0, shape=WIDE, tilt=0.0)
    mouth(c, 44, shape=OPEN_SMILE, open_=0.25, width=0.4)
    # a long dreamy sniff, eyes shut, blushing
    lids(c, 50, up=1.0, shape=CLOSED)
    mouth(c, 50, shape=O, open_=0.1, width=-0.35)
    mouth(c, 62, shape=SMILE, width=0.9)
    head(c, 60, down=-10.0, tilt=8.0, turn=10.0)
    fx(c, 44, blush=0.12)
    fx(c, 62, blush=0.6, i="smooth")
    # it swoons: tipping back on its heels, mittens out, the stem springing back up
    body(c, 62, lean=0.0, tilt=0.0)
    body(c, 74, lean=-6.0, tilt=5.0, i="smooth")
    body(c, 82, lean=-7.0, tilt=-3.0, i="smooth")
    body(c, 88, lean=1.5, tilt=1.0, i="smooth")
    body(c, 94, lean=0.0, tilt=0.0)
    stem(c, 76, lean=-8.0, tilt=-8.0, i="out")
    stem(c, 86)
    bud(c, 76, nod=-10.0, tilt=-10.0)
    bud(c, 86, nod=0.0, tilt=0.0)
    head(c, 76, down=4.0, tilt=0.0, turn=0.0)
    head(c, 90, down=0.0)
    lids(c, 66, up=0.8, shape=HAPPY)
    for side, sg in (("L", 1.0), ("R", -1.0)):
        arm(c, side, 66, raise_=10.0, fwd=2.0, elbow=16.0, wrist=8.0)
        arm(c, side, 76, raise_=46.0 + 8.0 * sg, fwd=12.0, elbow=30.0, wrist=-8.0, i="smooth")
        arm(c, side, 84, raise_=40.0 - 8.0 * sg, fwd=12.0, elbow=30.0, wrist=-8.0, i="smooth")
        fingers(c, side, 76, "spread")
    relaxed_arms(c, 92)
    lids(c, 84, up=0.0, low=0.0, shape=WIDE)
    mouth(c, 84, shape=O, open_=0.3, width=-0.2)
    gaze(c, 66, 0.6, 0.55)
    gaze(c, 84, 0.0, 0.05, pupil=1.1)
    leaf_pose(c, 70, {"L": (-6, 6, 8), "R": (-6, 6, 8), "B": (-4, 0, 0)})
    leaf_pose(c, 80, "perky", k=1.0, i="out")
    # a giggle behind a mitten
    hand_to_mouth(c, "R", 98)
    hand_to_mouth(c, "R", 108)
    osc(c, "cog", "rot", 1, 1.4, 4, f0=96, f1=108, layer="giggle")
    lids(c, 96, up=0.9, shape=HAPPY)
    mouth(c, 96, shape=OPEN_SMILE, open_=0.3, width=0.6)
    fx(c, 96, blush=0.55)
    relaxed_arms(c, 116)
    leaf_pose(c, 100, "rest")
    sunny(c, 116, smile=0.65)
    sunny(c, 123)
    fx(c, 122, blush=0.12)
    follow(c, plant=1.0, leaves_=0.8, limbs=0.35)
    return c


# ================================================================ rooting in
def root_wiggle():
    c = own_clip("root_wiggle", 114, False, 2, "S B F",
                 "It settles in like a plant putting down roots: a look down at its feet and it wriggles them, toe "
                 "after toe, its pot shimmying lower and lower; eyes shut, blissful, rooted; then a shiver of "
                 "delight runs up through it, the pot, the stem, the leaves, and pops out at its bud with a sparkle; "
                 "eyes wide and bright, and it settles, content")
    idle_start(c)
    gaze(c, 4, 0.0, 0.0)
    gaze(c, 10, 0.0, -0.85, i="out")
    head(c, 4, down=0.0)
    head(c, 12, down=10.0)
    mouth(c, 10, shape=FLAT, width=0.2)
    lids(c, 10, up=0.15, low=0.1, shape=OPEN)
    # the feet wriggled in, toe after toe, the pot shimmying lower
    # each foot screwed in turn, toes in and out, the pot shimmying from side to side over them
    for sd in ("L", "R"):
        c.k("foot_" + sd, 0, rot=(0, 0, 0), layer="screw")
        c.k("foot_" + sd, 14, rot=(0, 0, 0), layer="screw")
        c.k("foot_" + sd, 48, rot=(0, 0, 0), layer="screw")
        c.plant(sd, 14, off=(0.0, 0.0, 0.0))
        c.plant(sd, 48, off=(0.0, 0.0, 0.0))
    for k, f in enumerate(range(16, 46, 5)):
        a = 1.0 if k % 2 == 0 else -1.0
        amp = 1.0 - 0.35 * k / 6.0
        for sd, up in (("L", max(a, 0.0)), ("R", max(-a, 0.0))):
            # a twist of the toes and its heel up, one foot then the other, treading itself in
            c.k("foot_" + sd, f, rot=(14.0 * up * amp, 0.0, 26.0 * a * amp), i="smooth", layer="screw")
            c.plant(sd, f, off=(0.0, 0.0, 0.06 * 0.24 * up * amp), i="smooth")
        body(c, f + 1, x=-0.016 * a * amp, turn=-8.0 * a * amp, tilt=-4.0 * a * amp, i="smooth", layer="shimmy")
    body(c, 0, turn=0.0, tilt=0.0, x=0.0, layer="shimmy")
    body(c, 14, turn=0.0, tilt=0.0, x=0.0, layer="shimmy")
    body(c, 50, turn=0.0, tilt=0.0, x=0.0, layer="shimmy")
    squash_track(c, [(0, 1.0, "ease"), (14, 1.0, "ease"), (24, 0.975, "ease"), (34, 0.958, "ease"),
                     (46, 0.945, "ease"), (60, 0.94, "ease"), (64, 0.935, "ease"), (74, 1.06, "out"),
                     (82, 0.98, "ease"), (90, 1.0, "ease")])
    mouth(c, 22, shape=SMILE, width=0.5)
    # rooted: eyes shut, blissful
    head(c, 44, down=6.0)
    head(c, 54, down=-4.0)
    gaze(c, 46, 0.0, 0.0)
    lids(c, 44, up=0.3, low=0.1, shape=OPEN)
    lids(c, 50, up=1.0, low=0.0, shape=CLOSED)
    mouth(c, 50, shape=SMILE, width=0.9)
    fx(c, 44, blush=0.12)
    fx(c, 58, blush=0.4)
    leaf_pose(c, 44, "rest")
    leaf_pose(c, 58, "droop", k=0.15)
    # a shiver of delight up through it: the pot, the stem, the leaves, the bud
    osc(c, "cog", "rot", 1, 1.8, 3, f0=62, f1=71, layer="shiver_pot")
    osc(c, "stem_01", "rot", 1, 6.0, 3, f0=66, f1=75, layer="shiver_stem")
    osc(c, "stem_02", "rot", 1, 5.0, 3, f0=67, f1=76, layer="shiver_stem")
    leaf_shiver(c, 70, 84, amp=9.0, period=3)
    leaf_pose(c, 70, "droop", k=0.15)
    leaf_pose(c, 76, "perky", k=1.2, i="out")
    leaf_pose(c, 98, "rest")
    stem(c, 70, lean=0.0)
    stem(c, 76, lean=-6.0, i="out")
    stem(c, 86, lean=0.0)
    bud(c, 70, nod=0.0)
    bud(c, 74, nod=-8.0)
    bud(c, 77, nod=-22.0, i="snap")
    bud(c, 88, nod=0.0)
    c.k("bud", 0, lscale=(1.0, 1.0, 1.0), layer="pop")
    c.k("bud", 74, lscale=(1.0, 1.0, 1.0), layer="pop")
    c.k("bud", 77, lscale=(1.18, 1.18, 1.18), i="out", layer="pop")
    c.k("bud", 86, lscale=(1.0, 1.0, 1.0), layer="pop")
    c.event("sparkle", 77)
    # eyes wide and bright, then content
    lids(c, 74, up=1.0, shape=CLOSED)
    lids(c, 77, up=0.0, low=0.0, shape=SPARKLE, i="out")
    mouth(c, 77, shape=OPEN_SMILE, open_=0.45, width=0.6, i="out")
    gaze(c, 77, 0.0, 0.1, pupil=1.15)
    head(c, 74, down=-4.0)
    head(c, 80, down=-6.0)
    head(c, 94, down=0.0)
    fx(c, 77, blush=0.5)
    lids(c, 92, up=0.8, shape=HAPPY)
    mouth(c, 92, shape=SMILE, width=0.75)
    gaze(c, 92, 0.0, 0.05, pupil=1.0)
    sunny(c, 106)
    fx(c, 108, blush=0.12)
    follow(c, plant=1.0, leaves_=0.9, limbs=0.3)
    return c


# ================================================================ a leaf polished till it shines
POLISH = dict(lift=-12.0, swing=36.0, roll=-26.0)   # laid over its rim's front, its tip out to the mitten
ADMIRE = dict(lift=22.0, swing=8.0, roll=40.0)      # held up to the light, its face to you


def polish_hand(c, f, s, i="ease", lift=0.0):
    """The left mitten flat on the top of its leaf, laid down to POLISH, at `s` along the blade."""
    p = leaf_at("L", s, **POLISH)
    arm_to(c, "L", f, (p[0] + 0.01, p[1] - 0.02, p[2] + lift + 0.03), root=shoulder_at(30.0, 0.44),
           pole=(0.8, 0.3, -0.5), hand=(0.25, 0.35, 0.9), thumb=(-1.0, 0.1, 0.1), clamp=True, i=i, fingers_="open")


def leaf_polish():
    c = own_clip("leaf_polish", 120, False, 2, "S B F",
                 "A smudge on its leaf: it squints at it, lays the leaf over its rim's front to its mitten, breathes "
                 "on it (hah) and rubs it, briskly, back and forth, its tongue of a mouth pressed in concentration; "
                 "held up to the light, the leaf gleams (a sparkle off its mitten), and it turns it this way and that, "
                 "beaming; a proud nod and the leaf goes back up, shining")
    idle_start(c)
    # a smudge? a squint at its leaf on screen right
    gaze(c, 4, 0.0, 0.0)
    gaze(c, 8, 0.7, 0.45, i="out")
    lids(c, 8, up=0.3, low=0.3, shape=OPEN, tilt=-5.0)
    mouth(c, 8, shape=FLAT, width=-0.2)
    head(c, 6, turn=0.0, tilt=0.0)
    head(c, 12, turn=10.0, tilt=5.0, down=-2.0)
    # brought down to its mitten
    leaf(c, "L", 10, 0, 0, 0)
    leaf(c, "L", 20, **POLISH)
    polish_hand(c, 20, 0.85)
    gaze(c, 20, 0.55, 0.2)
    # hah: a breath on it
    head(c, 22, turn=10.0, tilt=5.0, down=-2.0)
    head(c, 27, turn=14.0, tilt=8.0, down=2.0)
    mouth(c, 22, shape=FLAT, width=-0.2)
    mouth(c, 26, shape=O, open_=0.5, width=-0.1, i="out")
    lids(c, 26, up=0.2, low=0.1, shape=OPEN, tilt=0.0)
    squash_track(c, [(0, 1.0, "ease"), (22, 1.0, "ease"), (25, 1.025, "ease"), (29, 0.98, "out"), (34, 1.0, "ease")])
    # rubbed, briskly, back and forth along the blade, the pot wiggling with it
    mouth(c, 32, shape=FLAT, width=-0.35)
    lids(c, 32, up=0.35, low=0.3, shape=OPEN, tilt=-4.0)
    head(c, 32, turn=10.0, tilt=5.0, down=0.0)
    for k, f in enumerate(range(32, 58, 4)):
        polish_hand(c, f, 0.78 if k % 2 == 0 else 0.98, i="smooth")
        body(c, f, turn=2.5 if k % 2 == 0 else -1.0, tilt=1.5 if k % 2 == 0 else -0.5, i="smooth", layer="rub")
    body(c, 0, turn=0.0, tilt=0.0, layer="rub")
    body(c, 30, turn=0.0, tilt=0.0, layer="rub")
    body(c, 60, turn=0.0, tilt=0.0, layer="rub")
    leaf(c, "L", 30, **POLISH)
    leaf(c, "L", 56, **POLISH)
    c.k("hand_L", 0, rot=(0, 0, 0), layer="scrub")
    c.k("hand_L", 31, rot=(0, 0, 0), layer="scrub")
    for f in range(33, 56, 2):
        c.k("hand_L", f, rot=(0.0, 0.0, 14.0 if (f // 2) % 2 else -14.0), i="smooth", layer="scrub")
    c.k("hand_L", 57, rot=(0, 0, 0), layer="scrub")
    osc(c, "leaf_L_02", "rot", 1, 3.0, 4, f0=32, f1=56, layer="jiggle")
    # held up to the light: it gleams
    leaf(c, "L", 64, i="out", **ADMIRE)
    polish_hand(c, 58, 0.75)
    arm_to(c, "L", 63, (0.33, -0.12, 0.47), root=shoulder_at(10.0, 0.38), pole=(0.8, 0.3, -0.5),
           hand=(0.15, -0.25, 1.0), thumb=(-1.0, -0.2, 0.0), clamp=True, i="out", fingers_="spread")
    relaxed_arms(c, 74)
    c.event("tap", 62)
    gaze(c, 60, 0.6, 0.65, pupil=1.15, i="out")
    lids(c, 60, up=0.0, low=0.0, shape=SPARKLE, tilt=0.0)
    mouth(c, 60, shape=OPEN_SMILE, open_=0.4, width=0.6)
    head(c, 62, turn=8.0, tilt=4.0, down=-8.0)
    fx(c, 58, blush=0.12)
    fx(c, 64, blush=0.45)
    # turned this way and that, beaming
    for f, a in ((70, 1.0), (78, -1.0), (86, 0.6)):
        leaf(c, "L", f, lift=ADMIRE["lift"], swing=ADMIRE["swing"] + 10.0 * a, roll=ADMIRE["roll"] - 14.0 * a,
             i="smooth")
        bud(c, f, tilt=5.0 * a, i="smooth")
    bud(c, 0, tilt=0.0)
    bud(c, 64, tilt=0.0)
    bud(c, 94, tilt=0.0)
    lids(c, 72, up=0.05, low=0.0, shape=OPEN)
    mouth(c, 72, shape=SMILE, width=0.9)
    lids(c, 82, up=0.05, low=0.0, shape=OPEN)
    lids(c, 86, up=0.85, shape=HAPPY)
    # a proud nod, and up it goes, shining
    gaze(c, 88, 0.6, 0.65)
    gaze(c, 92, 0.0, 0.05, pupil=1.0)
    head(c, 90, turn=0.0, tilt=0.0, down=0.0)
    nod(c, 93, amp=8.0, dur=9)
    leaf(c, "L", 92, **ADMIRE)
    leaf(c, "L", 100, lift=-4.0, roll=6.0)
    leaf(c, "L", 106, 0, 0, 0)
    lids(c, 100, up=0.08, low=0.0, shape=OPEN)
    sunny(c, 108, smile=0.7)
    sunny(c, 116)
    fx(c, 112, blush=0.12)
    follow(c, plant=1.0, leaves_=0.8, limbs=0.3)
    return c


IDLE = [stem_twirl, leaf_flop, soil_check, leaf_fan, bud_sniff, root_wiggle, leaf_polish]
