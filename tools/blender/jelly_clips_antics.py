"""The jelly's antics and hiding clips (docs/creature.md, "Antics" and "Hiding"), as key poses.

Same conventions as jelly_clips: authored for the screen-right side (creature left, +X), reactions hit
in 3 to 5 frames and settle over 15 to 25, 4 to 6 frames of anticipation before a hop. Every channel of a
one-shot clip is keyed at frame 0 from rest (lint_first_keys).
"""

import math

from jelly_clips import (KNOCK_ARM, KNOCK_HAND, Clip, antenna_follow, arm, arm_reach, arms, blink, breath, cheeks,
                         crown_follow, film, fx, gaze, leg, legs, lids, mouth, nub_follow, osc, plant_both,
                         squash, squash_track, stand)


def rest_face(c, f=0, i="ease"):
    lids(c, f, up=0.0, low=0.0, shape=0, brow=0.0, i=i)
    mouth(c, f, shape=0, open_=0.0, width=0.0, i=i)
    gaze(c, f, 0.0, 0.0, pupil=1.0, i=i)
    fx(c, f, blush=0.25, freckle=0.0, inner=0.0, i=i)
    film(c, f, cov=0.0, bulge=0.0, mode=0, i=i)


def decay(f0, length):
    return lambda f: max(0.0, 1.0 - (f - f0) / float(length))


# ================================================================ antics
def idle_stretch():
    c = Clip("idle_stretch", 75, False, 2, "S B F",
             "A big stretch: nubs up in a V, tall and quivering, eyes shut, then a flop and a happy shake")
    stand(c)
    rest_face(c)
    squash_track(c, [(0, 1.0, "ease"), (8, 0.93, "ease"), (22, 1.2, "out"), (44, 1.22, "ease"),
                     (50, 0.9, "snap"), (55, 1.06, "ease"), (60, 0.97, "ease"), (66, 1.01, "ease"),
                     (75, 1.0, "ease")])
    arms(c, 0, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arms(c, 8, raise_=-14.0, hand=-6.0, ls=1.0, hls=1.0)
    arms(c, 22, raise_=96.0, hand=-12.0, ls=1.6, hls=1.2, i="out")
    arms(c, 44, raise_=100.0, hand=-16.0, ls=1.62, hls=1.22)
    arms(c, 51, raise_=-18.0, hand=-8.0, ls=1.0, hls=1.0, i="snap")
    arms(c, 60, raise_=4.0, hand=2.0, ls=1.0, hls=1.0)
    arms(c, 75, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    # the stretch quivers at the top
    osc(c, "cog", "rot", 1, 1.4, 4, f0=24, f1=44, env=lambda f: 0.6 + 0.4 * math.sin((f - 24) / 20.0 * math.pi))
    # a happy shake once it lets go
    osc(c, "cog", "rot", 1, 4.0, 6, f0=52, f1=70, env=decay(52, 18))
    c.k("crown", 0, rot=(0, 0, 0)).k("crown", 22, rot=(-8, 0, 0)).k("crown", 44, rot=(-9, 0, 0))
    c.k("crown", 52, rot=(4, 0, 0), i="snap").k("crown", 62, rot=(0, 0, 0))
    lids(c, 6, up=0.3, low=0.1)
    lids(c, 12, up=1.0, low=0.0, shape=2, i="const")
    lids(c, 50, up=0.0, low=0.3, shape=1, i="const")
    lids(c, 66, up=0.0, low=0.15, shape=1)
    lids(c, 70, up=0.0, low=0.0, shape=0, i="const")
    mouth(c, 10, shape=4, open_=0.0, i="const")
    mouth(c, 24, open_=0.75)
    mouth(c, 44, open_=0.7)
    mouth(c, 50, shape=3, open_=0.35, width=0.25, i="const")
    mouth(c, 72, shape=0, open_=0.0, width=0.1)
    fx(c, 50, blush=0.25)
    fx(c, 58, blush=0.6)
    fx(c, 75, blush=0.4)
    crown_follow(c, 0.6)
    antenna_follow(c, 1.3)
    c.event("shake", 52)
    return c


def idle_wave():
    c = Clip("idle_wave", 60, False, 2, "L S B F",
             "A little wave at the pointer: the front nub up, three waves, happy eyes, a lean")
    stand(c)
    rest_face(c)
    arm(c, "L", 0, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arm(c, "L", 8, raise_=88.0, hand=-10.0, ls=1.6, hls=1.15, i="snap")
    arm(c, "L", 44, raise_=88.0, hand=-10.0, ls=1.6, hls=1.15)
    arm(c, "L", 54, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arm(c, "R", 0, raise_=0.0, hand=0.0)
    arm(c, "R", 10, raise_=12.0, hand=6.0)
    arm(c, "R", 50, raise_=0.0, hand=0.0)
    # three waves of the mitten, and the nub rocking with it
    osc(c, "hand_L", "rot", 1, 20.0, 8, f0=10, f1=42)
    c.k("arm_L_01", 0, rot=(0, 0, 0), layer="osc")
    osc(c, "arm_L_01", "rot", 1, -8.0, 8, f0=10, f1=42, phase=-0.6)
    c.k("cog", 0, rot=(0, 0, 0)).k("cog", 8, rot=(0, 3, 0)).k("cog", 44, rot=(0, 3, 0))
    c.k("cog", 54, rot=(0, 0, 0))
    c.k("cog", 0, rot=(0, 0, 0), layer="osc")
    osc(c, "cog", "rot", 1, 1.2, 8, f0=10, f1=42, phase=0.8)
    squash_track(c, [(0, 1.0, "ease"), (5, 0.96, "ease"), (9, 1.04, "snap"), (14, 1.0, "ease"),
                     (60, 1.0, "ease")])
    lids(c, 6, up=0.0, low=0.25, shape=1, i="const")
    lids(c, 46, up=0.0, low=0.0, shape=0, i="const")
    mouth(c, 6, shape=3, open_=0.45, width=0.25, i="const")
    mouth(c, 48, shape=0, open_=0.0, width=0.15, i="const")
    fx(c, 8, blush=0.6)
    fx(c, 52, blush=0.35)
    crown_follow(c, 0.6)
    antenna_follow(c, 1.2)
    return c


def idle_sneeze():
    c = Clip("idle_sneeze", 66, False, 2, "S B",
             "Ah... ah... CHOO: two gasps back, a snap forward that wobbles the whole jelly, a sniff, a grin")
    stand(c)
    rest_face(c)
    squash_track(c, [(0, 1.0, "ease"), (6, 1.0, "ease"), (12, 1.07, "out"), (15, 1.04, "ease"),
                     (22, 1.12, "out"), (24, 1.13, "ease"), (26, 0.8, "snap"), (30, 1.12, "ease"),
                     (34, 0.92, "ease"), (38, 1.06, "ease"), (42, 0.97, "ease"), (47, 1.02, "ease"),
                     (52, 1.0, "ease"), (66, 1.0, "ease")])
    c.k("crown", 0, rot=(0, 0, 0)).k("crown", 6, rot=(0, 0, 0)).k("crown", 12, rot=(-7, 0, 0))
    c.k("crown", 15, rot=(-5, 0, 0)).k("crown", 23, rot=(-12, 0, 0))
    c.k("crown", 26, rot=(14, 0, 0), i="snap").k("crown", 32, rot=(-3, 0, 0)).k("crown", 40, rot=(2, 0, 0))
    c.k("crown", 48, rot=(0, 0, 0))
    # the wobble of the whole jelly
    c.k("cog", 0, rot=(0, 0, 0)).k("cog", 25, rot=(0, 0, 0))
    osc(c, "cog", "rot", 1, 5.0, 6, f0=26, f1=50, env=decay(26, 24))
    arms(c, 0, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arms(c, 22, raise_=22.0, hand=10.0, ls=1.0, hls=1.0)
    arms(c, 26, raise_=58.0, hand=-20.0, ls=1.3, hls=1.1, i="snap")
    arms(c, 34, raise_=-6.0, hand=-3.0, ls=1.0, hls=1.0)
    arms(c, 44, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    lids(c, 8, up=0.45, low=0.15, brow=6.0)
    lids(c, 14, up=0.3, low=0.1)
    lids(c, 21, up=0.7, low=0.2, brow=8.0)
    lids(c, 25, up=1.0, low=0.0, shape=2, i="const")
    lids(c, 34, up=0.6, low=0.2, shape=0, brow=2.0, i="const")
    blink(c, 46, base=0.1)
    lids(c, 56, up=0.0, low=0.3, shape=1, brow=0.0, i="const")
    lids(c, 64, up=0.0, low=0.1, shape=1)
    mouth(c, 6, shape=1, open_=0.15, i="const")
    mouth(c, 12, open_=0.4)
    mouth(c, 16, open_=0.2)
    mouth(c, 23, open_=0.6)
    mouth(c, 25, shape=1, open_=0.95, i="const")
    mouth(c, 30, shape=2, open_=0.2, width=0.0, i="const")
    mouth(c, 52, shape=3, open_=0.4, width=0.25, i="const")
    mouth(c, 64, shape=0, open_=0.0, width=0.2, i="const")
    cheeks(c, 0, 1.0)
    cheeks(c, 22, 1.12)
    cheeks(c, 26, 0.95, i="snap")
    cheeks(c, 34, 1.0)
    fx(c, 25, freckle=0.0)
    fx(c, 26, freckle=1.0, blush=0.3, i="snap")
    fx(c, 40, freckle=0.0)
    fx(c, 54, blush=0.6)
    fx(c, 66, blush=0.4)
    film(c, 24, cov=0.0, mode=0, i="const")
    film(c, 25, cov=1.0, bulge=0.6, mode=5, i="const")
    film(c, 27, cov=0.0, bulge=0.0, mode=0, i="const")
    crown_follow(c, 0.9)
    antenna_follow(c, 1.6)
    nub_follow(c, 0.5)
    c.event("sneeze", 26)
    return c


def idle_peek():
    c = Clip("idle_peek", 84, False, 2, "S B F",
             "Peeks one way, a nub at its brow, then the other, then a little shrug")
    stand(c)
    rest_face(c)
    c.k("cog", 0, rot=(0, 0, 0)).k("cog", 10, rot=(0, 9, 0), i="out").k("cog", 30, rot=(0, 10, 0))
    c.k("cog", 36, rot=(0, 0, 0)).k("cog", 44, rot=(0, -9, 0), i="out").k("cog", 64, rot=(0, -10, 0))
    c.k("cog", 70, rot=(0, 0, 0))
    c.k("crown", 0, rot=(0, 0, 0)).k("crown", 12, rot=(-3, 6, 4)).k("crown", 30, rot=(-3, 7, 4))
    c.k("crown", 38, rot=(0, 0, 0)).k("crown", 46, rot=(-3, -6, -4)).k("crown", 64, rot=(-3, -7, -4))
    c.k("crown", 70, rot=(0, 0, 0))
    # the nub on the side it looks to rises to the brow, as against the sun
    arm(c, "L", 0, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arm(c, "L", 10, raise_=74.0, hand=34.0, ls=1.38, hls=1.12)
    arm(c, "L", 30, raise_=76.0, hand=36.0, ls=1.4, hls=1.12)
    arm(c, "L", 37, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arm(c, "R", 0, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arm(c, "R", 37, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arm(c, "R", 44, raise_=74.0, hand=34.0, ls=1.38, hls=1.12)
    arm(c, "R", 64, raise_=76.0, hand=36.0, ls=1.4, hls=1.12)
    arm(c, "R", 70, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    # the shrug: both nubs up a little and down
    arms(c, 74, raise_=28.0, hand=18.0, ls=1.0, hls=1.0)
    arms(c, 80, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    gaze(c, 4, 0.0, 0.0)
    gaze(c, 10, 0.8, 0.1, pupil=1.15, i="snap")
    gaze(c, 22, 0.7, 0.2)
    gaze(c, 30, 0.8, 0.05)
    gaze(c, 36, 0.0, 0.0, pupil=1.0)
    gaze(c, 44, -0.8, 0.1, pupil=1.15, i="snap")
    gaze(c, 56, -0.7, 0.2)
    gaze(c, 64, -0.8, 0.05)
    gaze(c, 70, 0.0, 0.0, pupil=1.0)
    lids(c, 8, up=0.2, low=0.15)
    lids(c, 32, up=0.0, low=0.0)
    lids(c, 42, up=0.2, low=0.15)
    lids(c, 66, up=0.0, low=0.0)
    blink(c, 72)
    mouth(c, 8, shape=1, open_=0.12, width=-0.3, i="const")
    mouth(c, 72, shape=6, open_=0.0, width=0.1, i="const")
    mouth(c, 78, shape=0, open_=0.0, width=0.2, i="const")
    squash(c, 0, 1.0, layer="shrug")
    squash(c, 74, 1.04, layer="shrug")
    squash(c, 80, 1.0, layer="shrug")
    crown_follow(c, 0.5)
    antenna_follow(c, 1.1)
    return c


def idle_hop():
    c = Clip("idle_hop", 36, False, 2, "S Q",
             "A tiny happy hop: crouch, 0.11 m up with the feet tucked and nubs up, a bouncy landing")
    rest_face(c)
    squash_track(c, [(0, 1.0, "ease"), (6, 0.86, "ease"), (8, 1.14, "snap"), (12, 1.06, "ease"),
                     (17, 1.02, "in"), (19, 0.84, "snap"), (23, 1.07, "ease"), (27, 0.97, "ease"),
                     (31, 1.01, "ease"), (36, 1.0, "ease")])
    c.k("root", 0, loc=(0, 0, 0)).k("root", 7, loc=(0, 0, 0), i="out").k("root", 13, loc=(0, 0, 0.11), i="in")
    c.k("root", 19, loc=(0, 0, 0))
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 6, w=1.0)
    plant_both(c, 8, w=0.0)
    plant_both(c, 18, w=0.0)
    plant_both(c, 19, w=1.0)
    legs(c, 0, out=0.0, foot_up=0.0)
    legs(c, 8, out=0.0, foot_up=0.0)
    legs(c, 12, out=14.0, foot_up=-18.0)
    legs(c, 18, out=0.0, foot_up=0.0)
    arms(c, 0, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arms(c, 6, raise_=-16.0, hand=-6.0, ls=1.0, hls=1.0)
    arms(c, 10, raise_=66.0, hand=20.0, ls=1.35, hls=1.1, i="snap")
    arms(c, 17, raise_=40.0, hand=10.0, ls=1.15, hls=1.05)
    arms(c, 21, raise_=-8.0, hand=-4.0, ls=1.0, hls=1.0, i="snap")
    arms(c, 30, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    lids(c, 5, up=0.0, low=0.3, shape=1, i="const")
    lids(c, 32, up=0.0, low=0.0, shape=0, i="const")
    mouth(c, 5, shape=3, open_=0.5, width=0.25, i="const")
    mouth(c, 32, shape=0, open_=0.0, width=0.2, i="const")
    fx(c, 9, freckle=0.0)
    fx(c, 12, freckle=0.7, blush=0.5)
    fx(c, 22, freckle=0.0)
    crown_follow(c, 0.8)
    antenna_follow(c, 1.4)
    c.event("jump", 8)
    c.event("land", 19)
    return c


def idle_hum():
    c = Clip("idle_hum", 120, False, 2, "S F",
             "Hums with its eyes closed, swaying, the mouth a little o, the antenna bobbing on the beat")
    stand(c)
    rest_face(c)
    sway = lambda f: min(1.0, f / 12.0, (120 - f) / 12.0)
    osc(c, "cog", "rot", 1, 5.0, 40, f0=0, f1=120, env=sway)
    osc(c, "crown", "rot", 1, 3.0, 40, f0=0, f1=120, phase=-0.6, env=sway)
    osc(c, "antenna_01", "rot", 0, 3.0, 20, f0=0, f1=120, env=sway)
    squash_track(c, [(0, 1.0, "ease"), (10, 1.02, "ease"), (20, 1.0, "ease"), (30, 1.02, "ease"),
                     (40, 1.0, "ease"), (50, 1.02, "ease"), (60, 1.0, "ease"), (70, 1.02, "ease"),
                     (80, 1.0, "ease"), (90, 1.02, "ease"), (100, 1.0, "ease"), (120, 1.0, "ease")])
    arms(c, 0, raise_=0.0, hand=0.0)
    arms(c, 12, raise_=14.0, hand=8.0)
    osc(c, "arm_L_01", "rot", 1, -6.0, 40, f0=12, f1=108)
    osc(c, "arm_R_01", "rot", 1, 6.0, 40, f0=12, f1=108)
    arms(c, 112, raise_=0.0, hand=0.0)
    lids(c, 8, up=1.0, low=0.0, shape=1, i="const")
    lids(c, 110, up=0.0, low=0.2, shape=1, i="const")
    lids(c, 118, up=0.0, low=0.0, shape=0, i="const")
    mouth(c, 8, shape=1, open_=0.1, width=-0.35, i="const")
    for k in range(10):
        f = 10 + 10 * k
        mouth(c, f, open_=0.28 if k % 2 == 0 else 0.12)
    mouth(c, 110, shape=0, open_=0.0, width=0.25, i="const")
    fx(c, 10, blush=0.5)
    fx(c, 112, blush=0.35)
    crown_follow(c, 0.5)
    antenna_follow(c, 1.0)
    return c


def idle_trip():
    c = Clip("idle_trip", 78, False, 2, "S B",
             "Trips over nothing: a step, a lurch, nubs windmilling, it rights itself, glances round and whistles")
    stand(c)
    rest_face(c)
    # the front foot steps out and catches on nothing
    c.plant("L", 2, w=1.0, off=(0.0, 0.0, 0.0))
    c.plant("L", 5, w=0.0, off=(0.0, 0.0, 0.0))
    c.plant("L", 22, w=0.0, off=(0.0, 0.0, 0.0))
    c.plant("L", 25, w=1.0, off=(0.0, 0.0, 0.0))
    leg(c, "L", 0, out=0.0, foot_up=0.0, lift=0.0)
    leg(c, "L", 2, out=0.0, foot_up=0.0, lift=0.0)
    leg(c, "L", 5, out=2.0, foot_up=4.0, lift=0.02)
    leg(c, "L", 9, out=10.0, foot_up=14.0, lift=0.04)
    leg(c, "L", 13, out=6.0, foot_up=6.0, lift=0.03)
    leg(c, "L", 18, out=14.0, foot_up=10.0, lift=0.045)
    leg(c, "L", 22, out=4.0, foot_up=3.0, lift=0.02)
    leg(c, "L", 25, out=0.0, foot_up=0.0, lift=0.0)
    c.k("cog", 0, rot=(0, 0, 0), loc=(0, 0, 0))
    c.k("cog", 5, rot=(0, 0, 0), loc=(0, 0, 0))
    c.k("cog", 8, rot=(2, 4, 0), loc=(0.006, 0, 0.004))
    c.k("cog", 11, rot=(4, 10, 0), loc=(0.012, 0, 0.02), i="snap")
    c.k("cog", 15, rot=(3, 6, 0), loc=(0.008, 0, 0.012))
    c.k("cog", 18, rot=(3, 9, 0), loc=(0.011, 0, 0.018))
    c.k("cog", 22, rot=(0, -3, 0), loc=(0.004, 0, 0.004))
    c.k("cog", 27, rot=(0, 1.5, 0), loc=(0.0, 0, 0))
    c.k("cog", 32, rot=(0, 0, 0), loc=(0, 0, 0))
    # nubs windmill as it lurches
    arms(c, 0, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arm(c, "L", 11, raise_=76.0, hand=25.0, ls=1.4, hls=1.12, i="snap")
    arm(c, "R", 11, raise_=40.0, hand=-15.0, ls=1.2, hls=1.05, i="snap")
    arm(c, "L", 15, raise_=30.0, hand=-10.0, ls=1.2, hls=1.05)
    arm(c, "R", 15, raise_=82.0, hand=28.0, ls=1.45, hls=1.12)
    arm(c, "L", 19, raise_=80.0, hand=25.0, ls=1.42, hls=1.12)
    arm(c, "R", 19, raise_=36.0, hand=-12.0, ls=1.2, hls=1.05)
    arms(c, 26, raise_=-10.0, hand=-5.0, ls=1.0, hls=1.0)
    # nothing happened: nubs behind its back
    arms(c, 44, raise_=-12.0, hand=0.0, ls=1.0, hls=1.0)
    arms(c, 66, raise_=-12.0, hand=0.0, ls=1.0, hls=1.0)
    arms(c, 76, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    squash_track(c, [(0, 1.0, "ease"), (11, 0.94, "snap"), (22, 0.9, "ease"), (26, 1.07, "ease"),
                     (30, 0.98, "ease"), (36, 1.02, "ease"), (44, 1.04, "ease"), (66, 1.03, "ease"),
                     (78, 1.0, "ease")])
    lids(c, 9, shape=4, i="const")
    lids(c, 24, shape=0, up=0.0, i="const")
    lids(c, 44, up=0.35, low=0.1)
    lids(c, 66, up=0.35, low=0.1)
    lids(c, 74, up=0.0, low=0.0)
    gaze(c, 9, 0.2, -0.4, pupil=0.75, i="snap")
    gaze(c, 24, 0.0, 0.0, pupil=1.0)
    # did anyone see?
    gaze(c, 30, -0.75, 0.0, i="snap")
    gaze(c, 35, -0.7, 0.0)
    gaze(c, 37, 0.75, 0.0, i="snap")
    gaze(c, 42, 0.7, 0.0)
    gaze(c, 45, 0.2, 0.65, i="snap")
    gaze(c, 66, 0.25, 0.6)
    gaze(c, 72, 0.0, 0.0)
    mouth(c, 9, shape=1, open_=0.6, i="const")
    mouth(c, 24, shape=6, open_=0.0, width=-0.1, i="const")
    mouth(c, 44, shape=1, open_=0.12, width=-0.45, i="const")
    for k in range(5):
        mouth(c, 46 + 4 * k, open_=0.18 if k % 2 == 0 else 0.1)
    mouth(c, 68, shape=0, open_=0.0, width=0.2, i="const")
    fx(c, 30, blush=0.25)
    fx(c, 44, blush=0.7)
    fx(c, 70, blush=0.45)
    crown_follow(c, 0.9)
    antenna_follow(c, 1.5)
    nub_follow(c, 0.4)
    return c


def idle_balance():
    c = Clip("idle_balance", 90, False, 2, "S B",
             "Balances on one foot, nubs out, wobbling, then puts it down, proud")
    stand(c)
    rest_face(c)
    c.plant("L", 8, w=1.0, off=(0.0, 0.0, 0.0))
    c.plant("L", 12, w=0.0)
    c.plant("L", 70, w=0.0)
    c.plant("L", 74, w=1.0, off=(0.0, 0.0, 0.0))
    leg(c, "L", 0, out=0.0, foot_up=0.0, lift=0.0)
    leg(c, "L", 10, out=0.0, foot_up=0.0, lift=0.0)
    leg(c, "L", 16, out=24.0, foot_up=-14.0, lift=0.055)
    leg(c, "L", 68, out=22.0, foot_up=-12.0, lift=0.05)
    leg(c, "L", 74, out=0.0, foot_up=0.0, lift=0.0)
    c.k("cog", 0, loc=(0, 0, 0), rot=(0, 0, 0))
    c.k("cog", 12, loc=(-0.022, 0, 0), rot=(0, -3, 0))
    c.k("cog", 64, loc=(-0.022, 0, 0), rot=(0, -3, 0))
    c.k("cog", 70, loc=(0, 0, 0), rot=(0, 0, 0))
    wob = lambda f: min(1.0, (f - 16) / 8.0, (70 - f) / 8.0) if 16 <= f <= 70 else 0.0
    osc(c, "cog", "rot", 1, 4.5, 22, f0=16, f1=70, env=wob, layer="wob")
    osc(c, "cog", "rot", 0, 2.0, 30, f0=16, f1=70, env=wob, layer="wob")
    arms(c, 0, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arms(c, 14, raise_=62.0, hand=-8.0, ls=1.3, hls=1.08)
    osc(c, "arm_L_01", "rot", 1, 10.0, 22, f0=16, f1=70, env=wob, phase=math.pi, layer="wob")
    osc(c, "arm_R_01", "rot", 1, 10.0, 22, f0=16, f1=70, env=wob, layer="wob")
    arms(c, 70, raise_=62.0, hand=-8.0, ls=1.3, hls=1.08)
    arms(c, 78, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    lids(c, 10, up=0.15, low=0.3, brow=-6.0)
    lids(c, 70, up=0.15, low=0.3, brow=-6.0)
    lids(c, 76, up=0.1, low=0.2, shape=5, brow=0.0, i="const")
    lids(c, 88, up=0.0, low=0.1, shape=5)
    gaze(c, 10, 0.0, -0.3)
    gaze(c, 70, 0.0, -0.3)
    gaze(c, 76, 0.0, 0.0)
    mouth(c, 10, shape=7, open_=0.0, width=-0.2, i="const")
    mouth(c, 74, shape=3, open_=0.45, width=0.3, i="const")
    fx(c, 74, blush=0.25, freckle=0.0)
    fx(c, 78, blush=0.55, freckle=0.5, i="snap")
    fx(c, 88, freckle=0.0)
    squash(c, 0, 1.0, layer="proud")
    squash(c, 74, 0.94, layer="proud")
    squash(c, 78, 1.06, i="snap", layer="proud")
    squash(c, 84, 1.0, layer="proud")
    crown_follow(c, 0.7)
    antenna_follow(c, 1.3)
    return c


def idle_slow_blink():
    c = Clip("idle_slow_blink", 54, False, 2, "L S B F",
             "A slow, fond blink at the user: the lids close over a second, a blush, a tiny smile")
    stand(c)
    rest_face(c)
    lids(c, 6, up=0.08, low=0.05)
    lids(c, 22, up=1.0, low=0.1, shape=0)
    lids(c, 32, up=1.0, low=0.1)
    lids(c, 46, up=0.12, low=0.12)
    lids(c, 54, up=0.06, low=0.05)
    c.k("crown", 0, rot=(0, 0, 0)).k("crown", 22, rot=(2, 5, 3)).k("crown", 34, rot=(2, 5, 3))
    c.k("crown", 50, rot=(0, 2, 1))
    squash(c, 0, 1.0, layer="soft")
    squash(c, 22, 0.98, layer="soft")
    squash(c, 46, 1.0, layer="soft")
    mouth(c, 18, shape=0, open_=0.0, width=0.0)
    mouth(c, 30, shape=0, open_=0.0, width=0.35)
    mouth(c, 54, shape=0, open_=0.0, width=0.25)
    fx(c, 10, blush=0.25)
    fx(c, 30, blush=0.75)
    fx(c, 54, blush=0.5)
    cheeks(c, 0, 1.0)
    cheeks(c, 30, 1.08)
    cheeks(c, 54, 1.03)
    crown_follow(c, 0.4)
    antenna_follow(c, 0.8)
    return c


def idle_check_time():
    c = Clip("idle_check_time", 72, False, 2, "S B F",
             "Looks at its nub as at a watch, taps it, then up at the user: oh, the time")
    stand(c)
    rest_face(c)
    arm(c, "L", 0, raise_=0.0, hand=0.0)
    c.k("arm_L_01", 0, loc=(0, 0, 0), lscale=(1, 1, 1)).k("hand_L", 0, lscale=(1, 1, 1))
    watch = dict(arm_dir=KNOCK_ARM, hand_dir=KNOCK_HAND, arm_ls=1.75, hand_ls=1.0, slide=(0.0, -0.08, 0.012))
    arm_reach(c, "L", 10, **watch)
    arm_reach(c, "L", 56, **watch)
    arm(c, "L", 66, raise_=0.0, hand=0.0)
    c.k("arm_L_01", 66, loc=(0, 0, 0), lscale=(1, 1, 1)).k("hand_L", 66, lscale=(1, 1, 1))
    # the other nub taps it twice
    arm(c, "R", 0, raise_=0.0, hand=0.0)
    arm(c, "R", 20, raise_=18.0, hand=8.0)
    arm(c, "R", 23, raise_=30.0, hand=14.0, i="out")
    arm(c, "R", 25, raise_=18.0, hand=8.0, i="in")
    arm(c, "R", 27, raise_=30.0, hand=14.0, i="out")
    arm(c, "R", 29, raise_=18.0, hand=8.0, i="in")
    arm(c, "R", 40, raise_=0.0, hand=0.0)
    c.k("crown", 0, rot=(0, 0, 0)).k("crown", 12, rot=(6, 5, 4)).k("crown", 32, rot=(6, 5, 4))
    c.k("crown", 37, rot=(-4, 0, 0), i="snap").k("crown", 48, rot=(-2, 0, 0)).k("crown", 60, rot=(0, 0, 0))
    gaze(c, 8, 0.35, -0.55)
    gaze(c, 32, 0.35, -0.55)
    gaze(c, 36, 0.0, 0.05, pupil=0.8, i="snap")
    gaze(c, 50, 0.0, 0.0, pupil=1.0)
    lids(c, 8, up=0.2, low=0.1)
    lids(c, 32, up=0.2, low=0.1)
    lids(c, 36, up=0.0, low=0.0, shape=4, brow=8.0, i="snap")
    lids(c, 46, shape=0, brow=2.0, i="const")
    lids(c, 60, up=0.0, low=0.2, shape=1, brow=0.0, i="const")
    lids(c, 70, low=0.0, shape=0, i="const")
    mouth(c, 10, shape=2, open_=0.0, width=-0.1, i="const")
    mouth(c, 36, shape=1, open_=0.5, i="const")
    mouth(c, 48, shape=3, open_=0.35, width=0.2, i="const")
    mouth(c, 68, shape=0, open_=0.0, width=0.15, i="const")
    squash_track(c, [(0, 1.0, "ease"), (35, 0.98, "ease"), (37, 1.07, "snap"), (42, 0.98, "ease"),
                     (47, 1.01, "ease"), (72, 1.0, "ease")])
    # the antenna rings like an alarm
    c.k("antenna_01", 0, rot=(0, 0, 0)).k("antenna_01", 36, rot=(0, 0, 0))
    osc(c, "antenna_01", "rot", 1, 7.0, 3, f0=36, f1=50, env=decay(36, 14))
    fx(c, 36, freckle=0.0)
    fx(c, 38, freckle=0.6, i="snap")
    fx(c, 50, freckle=0.0)
    crown_follow(c, 0.6)
    antenna_follow(c, 1.1)
    return c


def come_back_tada():
    c = Clip("come_back_tada", 40, False, 2, "S Q",
             "Ta-da, back from hiding: a crouch, nubs up in a V, sparkle eyes, a shimmy")
    stand(c)
    rest_face(c)
    squash_track(c, [(0, 1.0, "ease"), (5, 0.9, "ease"), (9, 1.12, "snap"), (14, 1.04, "ease"),
                     (30, 1.04, "ease"), (35, 0.98, "ease"), (40, 1.0, "ease")])
    arms(c, 0, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arms(c, 5, raise_=-14.0, hand=-6.0, ls=1.0, hls=1.0)
    arms(c, 9, raise_=96.0, hand=-14.0, ls=1.6, hls=1.2, i="snap")
    arms(c, 30, raise_=96.0, hand=-14.0, ls=1.6, hls=1.2)
    arms(c, 38, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    osc(c, "cog", "rot", 1, 3.5, 6, f0=12, f1=30)
    lids(c, 5, up=0.0, low=0.3, shape=1, i="const")
    lids(c, 9, up=0.1, low=0.2, shape=5, i="const")
    lids(c, 34, up=0.0, low=0.0, shape=0, i="const")
    mouth(c, 5, shape=3, open_=0.6, width=0.3, i="const")
    mouth(c, 36, shape=0, open_=0.0, width=0.25, i="const")
    fx(c, 8, freckle=0.0)
    fx(c, 10, freckle=1.0, blush=0.6, i="snap")
    fx(c, 24, freckle=0.0)
    fx(c, 40, blush=0.4)
    crown_follow(c, 0.8)
    antenna_follow(c, 1.4)
    c.event("tada", 9)
    return c


# ================================================================ hiding
def hide_burrow():
    c = Clip("hide_burrow", 30, False, 1, "S",
             "Into the floor: a crouch with a mischievous grin, a hop, nubs up together, diving head first")
    rest_face(c)
    squash_track(c, [(0, 1.0, "ease"), (8, 0.86, "ease"), (10, 1.14, "snap"), (16, 1.18, "ease"),
                     (30, 1.18, "ease")], ground=False)
    osc(c, "cog", "rot", 1, 4.0, 4, f0=0, f1=8)
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 8, w=1.0)
    plant_both(c, 10, w=0.0)
    legs(c, 0, out=0.0, foot_up=0.0)
    legs(c, 9, out=0.0, foot_up=0.0)
    legs(c, 14, out=-6.0, foot_up=-35.0)
    legs(c, 30, out=-6.0, foot_up=-35.0)
    arms(c, 0, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arms(c, 7, raise_=-14.0, hand=-6.0, ls=1.0, hls=1.0)
    arms(c, 11, raise_=104.0, hand=-22.0, ls=1.62, hls=1.22, i="snap")
    arms(c, 30, raise_=106.0, hand=-24.0, ls=1.62, hls=1.22)
    gaze(c, 2, 0.0, -0.6)
    gaze(c, 8, 0.0, -0.7)
    lids(c, 2, up=0.25, low=0.1, brow=-4.0)
    lids(c, 9, up=1.0, low=0.0, shape=1, brow=0.0, i="const")
    mouth(c, 2, shape=3, open_=0.3, width=0.3, i="const")
    mouth(c, 10, shape=1, open_=0.35, i="const")
    c.k("crown", 0, rot=(0, 0, 0)).k("crown", 8, rot=(6, 0, 0)).k("crown", 14, rot=(-6, 0, 0))
    c.k("crown", 30, rot=(-6, 0, 0))
    crown_follow(c, 0.7)
    antenna_follow(c, 1.2)
    return c


def hide_dive():
    c = Clip("hide_dive", 24, False, 1, "S",
             "A hop backwards off the edge: a crouch, a lean back, nubs flung up, a delighted squeal")
    rest_face(c)
    squash_track(c, [(0, 1.0, "ease"), (6, 0.88, "ease"), (9, 1.12, "snap"), (24, 1.08, "ease")], ground=False)
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 6, w=1.0)
    plant_both(c, 8, w=0.0)
    legs(c, 0, out=0.0, kick=0.0, foot_up=0.0)
    legs(c, 7, out=0.0, kick=0.0, foot_up=0.0)
    legs(c, 13, out=18.0, kick=10.0, foot_up=-20.0)
    legs(c, 24, out=18.0, kick=10.0, foot_up=-20.0)
    c.k("cog", 0, rot=(0, 0, 0)).k("cog", 6, rot=(0, 3, 0)).k("cog", 12, rot=(0, -14, 0), i="snap")
    c.k("cog", 24, rot=(0, -16, 0))
    arms(c, 0, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    arms(c, 6, raise_=-14.0, hand=-6.0, ls=1.0, hls=1.0)
    arms(c, 10, raise_=84.0, hand=20.0, ls=1.45, hls=1.12, i="snap")
    arms(c, 24, raise_=88.0, hand=22.0, ls=1.5, hls=1.14)
    lids(c, 4, up=0.0, low=0.3, shape=1, i="const")
    mouth(c, 4, shape=3, open_=0.55, width=0.3, i="const")
    fx(c, 9, blush=0.6)
    crown_follow(c, 0.8)
    antenna_follow(c, 1.5)
    return c


def peek_loop():
    c = Clip("peek_loop", 120, True, 1, "L S B",
             "Burrowed: the antenna a periscope that turns and twitches, the eyes looking round, two blinks")
    stand(c)
    breath(c, 60, 0.006, crown=0.002)
    for f, a in ((0, -5.0), (30, 4.0), (60, 6.0), (90, -4.0)):
        c.k("antenna_01", f, rot=(0, a, 0), i="smooth")
    # a twitch now and then, like a periscope taking a look
    for f0 in (24, 84):
        c.k("antenna_02", f0, lscale=(1.0, 1.0, 1.0), i="out")
        c.k("antenna_02", f0 + 3, lscale=(1.0, 1.12, 1.0), i="in")
        c.k("antenna_02", f0 + 7, lscale=(1.0, 1.0, 1.0))
    c.k("antenna_02", 0, lscale=(1.0, 1.0, 1.0))
    for f, x in ((0, -0.5), (30, 0.55), (60, 0.6), (90, -0.55)):
        gaze(c, f, x, 0.35, i="smooth")
    for f, a in ((0, -4.0), (30, 4.0), (60, 5.0), (90, -4.0)):
        c.k("crown", f, rot=(0, a, 0), i="smooth")
    lids(c, 0, up=0.05, low=0.0, shape=0)
    blink(c, 40, base=0.05)
    blink(c, 100, base=0.05)
    mouth(c, 0, shape=0, open_=0.0, width=0.2)
    fx(c, 0, blush=0.35)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    arms(c, 0, raise_=40.0, hand=10.0)
    return c


def peek_side_loop():
    c = Clip("peek_side_loop", 90, True, 1, "L S B",
             "Round a side edge: leans in, the front nub holding the edge, one eye round it, blinks and a bob")
    stand(c)
    breath(c, 45, 0.008, crown=0.003)
    # leant far round the edge: the crown, an eye and the antenna cross it first
    osc(c, "cog", "rot", 1, 2.0, 45, base=24.0, layer="bob")
    c.k("crown", 0, rot=(0, 8.0, 3.0))
    arm(c, "L", 0, raise_=42.0, hand=34.0, ls=1.2, hls=1.08)
    arm(c, "R", 0, raise_=-6.0, hand=-2.0)
    gaze(c, 0, 0.55, 0.1, pupil=1.1)
    for f, x in ((0, 0.55), (40, 0.4), (60, 0.65)):
        gaze(c, f, x, 0.1, i="smooth")
    lids(c, 0, up=0.05, low=0.0, shape=0)
    blink(c, 28, base=0.05)
    blink(c, 72, base=0.05)
    mouth(c, 0, shape=0, open_=0.0, width=0.25)
    fx(c, 0, blush=0.4)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    antenna_follow(c, 0.9)
    return c


ANTICS = [idle_stretch, idle_wave, idle_sneeze, idle_peek, idle_hop, idle_hum, idle_trip, idle_balance,
          idle_slow_blink, idle_check_time, come_back_tada, hide_burrow, hide_dive, peek_loop, peek_side_loop]
ANTIC_NAMES = ["idle_stretch", "idle_wave", "idle_sneeze", "idle_peek", "idle_hop", "idle_hum", "idle_trip",
               "idle_balance", "idle_slow_blink", "idle_check_time", "come_back_tada", "hide_burrow", "hide_dive",
               "peek_loop", "peek_side_loop"]
ANTIC_FRAMES = [75, 60, 66, 84, 36, 120, 78, 90, 54, 72, 40, 30, 24, 120, 90]
# in the air: their feet may leave the floor (jelly_preview.AIRBORNE)
ANTIC_AIRBORNE = {"hide_burrow", "hide_dive", "peek_side_loop"}
