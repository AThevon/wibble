"""The jelly's idle scenes (docs/creature.md, "Idle"): little stories it plays alone while it rests, drawn
among its fidgets by the engine, each once from its rest and back to it.

Same conventions as jelly_clips: authored for the screen-right side (creature left, +X), every channel of a
one-shot clip keyed at frame 0 from rest (lint_first_keys), the clip starting and ending on the rest pose so
the mixer's crossfade never pops.
"""

import math

from jelly_clips import (Clip, antenna_follow, arm, arm_reach, arms, blink, cheeks, crown_follow, film, fx, gaze, leg,
                         legs, lids, mouth, nub_follow, osc, plant_both, squash, squash_track, stand)
from jelly_clips_antics import decay, rest_face

ANT = ("antenna_01", "antenna_02", "antenna_03", "antenna_04")


def nub_rest(c, side, f, i="ease", raise_=0.0, hand=0.0):
    """A nub at (or near) rest, its reach channels keyed too, so it blends with arm_reach keys."""
    arm(c, side, f, raise_=raise_, hand=hand, ls=1.0, hls=1.0, loc=(0.0, 0.0, 0.0), i=i)


def start(c):
    """Rest pose and face at frame 0, every channel these scenes move keyed from rest."""
    stand(c)
    rest_face(c)
    for side in ("L", "R"):
        nub_rest(c, side, 0)
    c.k("cog", 0, loc=(0, 0, 0), rot=(0, 0, 0))
    c.k("crown", 0, loc=(0, 0, 0), rot=(0, 0, 0))
    for b in ANT:
        c.k(b, 0, rot=(0, 0, 0), lscale=(1, 1, 1))


def smooth_env(f0, f1, ramp):
    """0 outside f0..f1, easing in and out over `ramp` frames."""
    def env(f):
        if f <= f0 or f >= f1:
            return 0.0
        t = min(1.0, (f - f0) / float(ramp), (f1 - f) / float(ramp))
        return t * t * (3.0 - 2.0 * t)
    return env


# ================================================================ film_poke
# the R nub reaching into its window (screen left): the tip just inside the rim, then deeper
POKE_NEAR = dict(arm_dir=(-0.7, -0.7, 0.05), hand_dir=(-0.8, -0.55, -0.05), arm_ls=1.45, hand_ls=1.2,
                 slide=(0.0, -0.08, 0.0))
POKE_IN = dict(arm_dir=(-0.75, -0.6, 0.05), hand_dir=(-0.85, -0.45, -0.05), arm_ls=1.6, hand_ls=1.3,
               slide=(0.0, -0.08, 0.0))
POKE_DEEP = dict(arm_dir=(-0.78, -0.58, 0.02), hand_dir=(-0.88, -0.42, -0.08), arm_ls=1.75, hand_ls=1.4,
                 slide=(0.0, -0.08, 0.0))
POKE_UP = dict(arm_dir=(-0.15, -0.9, 0.3), hand_dir=(-0.2, -0.85, 0.25), arm_ls=1.3, hand_ls=1.0,
               slide=(0.0, -0.08, 0.0))


def film_poke():
    c = Clip("film_poke", 144, False, 2, "S B F M",
             "A film forms in its window; it pokes it, then twice quick, then hard: the film pops in its face, "
             "a flinch, a peek, a giggle")
    start(c)
    # -- notice: the film forms, it looks down at it
    film(c, 4, cov=0.0, bulge=0.0, mode=0)
    film(c, 16, cov=1.0, bulge=0.15)
    film(c, 24, bulge=0.0)
    gaze(c, 2, 0.0, 0.0, pupil=1.0)
    gaze(c, 7, -0.1, -0.7, pupil=1.25, i="snap")
    c.k("crown", 4, rot=(0, 0, 0)).k("crown", 10, rot=(9, 0, -3), i="snap").k("crown", 22, rot=(9, -5, -5))
    c.k("cog", 4, rot=(0, 0, 0)).k("cog", 12, rot=(3, 0, 0))
    mouth(c, 6, shape=1, open_=0.15, width=-0.2, i="const")
    lids(c, 6, up=0.0, low=0.1)
    blink(c, 19)
    # -- poke 1: slow and careful
    nub_rest(c, "R", 20)
    arm(c, "R", 26, raise_=22.0, hand=18.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arm_reach(c, "R", 32, **POKE_UP)
    arm_reach(c, "R", 36, i="in", **POKE_NEAR)
    arm_reach(c, "R", 38, i="out", **POKE_IN)
    arm_reach(c, "R", 43, **POKE_NEAR)
    arm_reach(c, "R", 50, **POKE_UP)
    film(c, 36, bulge=0.0)
    film(c, 38, bulge=-0.7, i="out")
    for f, v in ((42, 0.4), (46, -0.25), (50, 0.12), (55, 0.0)):
        film(c, f, bulge=v, i="smooth")
    squash(c, 0, 1.0, layer="poke")
    squash(c, 36, 1.0, layer="poke")
    squash(c, 38, 0.98, i="out", layer="poke")
    squash(c, 43, 1.0, layer="poke")
    lids(c, 30, up=0.12, low=0.1, brow=-3.0)
    mouth(c, 32, shape=7, open_=0.0, width=-0.3, i="const")
    # it giggles at the wobble
    gaze(c, 38, pupil=1.4, i="snap")
    mouth(c, 41, shape=3, open_=0.3, width=0.15, i="const")
    lids(c, 41, up=0.0, low=0.3, shape=1, brow=0.0, i="const")
    lids(c, 53, up=0.0, low=0.1, shape=0, i="const")
    fx(c, 38, blush=0.25)
    fx(c, 46, blush=0.6)
    c.k("cog", 0, rot=(0, 0, 0), layer="gig")
    osc(c, "cog", "rot", 1, 1.8, 5, f0=41, f1=53, env=decay(41, 12), layer="gig")
    c.k("crown", 30, rot=(9, -5, -5)).k("crown", 44, rot=(5, 4, 2))
    # -- poke 2: quick quick
    gaze(c, 54, -0.1, -0.7, pupil=1.25)
    mouth(c, 55, shape=7, open_=0.0, width=-0.35, i="const")
    lids(c, 55, up=0.18, low=0.12, brow=-6.0)
    c.k("crown", 56, rot=(9, -4, -4))
    arm_reach(c, "R", 58, **POKE_UP)
    arm_reach(c, "R", 61, i="in", **POKE_NEAR)
    arm_reach(c, "R", 62, i="out", **POKE_IN)
    arm_reach(c, "R", 64, i="in", **POKE_NEAR)
    arm_reach(c, "R", 66, i="out", **POKE_IN)
    arm_reach(c, "R", 69, **POKE_NEAR)
    arm_reach(c, "R", 74, **POKE_UP)
    film(c, 61, bulge=0.0)
    film(c, 62, bulge=-0.6, i="out")
    film(c, 64, bulge=0.1, i="in")
    film(c, 66, bulge=-0.7, i="out")
    for f, v in ((70, 0.5), (74, -0.3), (78, 0.15), (82, 0.0)):
        film(c, f, bulge=v, i="smooth")
    squash(c, 61, 1.0, layer="poke")
    squash(c, 62, 0.985, i="out", layer="poke")
    squash(c, 64, 1.0, layer="poke")
    squash(c, 66, 0.98, i="out", layer="poke")
    squash(c, 70, 1.0, layer="poke")
    # -- the wind-up: the nub drawn far back, the body leaning away, eyes narrowed
    arm(c, "R", 82, raise_=48.0, hand=34.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arm(c, "R", 88, raise_=52.0, hand=38.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    c.k("cog", 70, rot=(3, 0, 0)).k("cog", 82, rot=(2, 4, 0)).k("cog", 88, rot=(2, 4.5, 0))
    squash(c, 76, 1.0, layer="wind")
    squash(c, 84, 1.04, layer="wind")
    squash(c, 88, 1.045, layer="wind")
    lids(c, 76, up=0.32, low=0.22, brow=-9.0)
    mouth(c, 76, shape=7, open_=0.0, width=-0.5, i="const")
    gaze(c, 78, -0.15, -0.72)
    lids(c, 91, up=0.32, low=0.22, brow=-9.0)
    mouth(c, 91, width=-0.5)
    gaze(c, 91, -0.15, -0.72)
    # -- POKE: 4 frames from the wind-up to the window, the body thrown into it
    arm_reach(c, "R", 91, i="in", **POKE_IN)
    arm_reach(c, "R", 92, i="out", **POKE_DEEP)
    c.k("cog", 92, rot=(4, -4, 0), i="snap")
    squash(c, 92, 0.96, i="snap", layer="wind")
    film(c, 88, bulge=0.0)
    film(c, 92, cov=1.0, bulge=-0.95, i="out")
    film(c, 93, cov=0.0, bulge=0.0, mode=0, i="const")
    # -- the pop in its face: a flinch, eyes squeezed, nubs flung up
    lids(c, 93, up=1.0, low=0.0, shape=2, brow=6.0, i="const")
    mouth(c, 93, shape=6, open_=0.0, width=0.5, i="const")
    gaze(c, 93, 0.0, -0.2, pupil=1.0, i="const")
    squash(c, 93, 0.96, layer="flinch")
    squash(c, 96, 0.86, i="snap", layer="flinch")
    squash(c, 104, 0.9, layer="flinch")
    squash(c, 112, 0.97, layer="flinch")
    squash(c, 120, 1.0, layer="flinch")
    squash(c, 0, 1.0, layer="flinch")
    squash(c, 92, 1.0, layer="flinch")
    squash(c, 100, 1.0, layer="wind")
    c.k("cog", 97, rot=(-3, 2, 0), i="snap").k("cog", 106, rot=(-2, 1, 0)).k("cog", 118, rot=(0, 0, 0))
    c.k("crown", 92, rot=(10, -3, -3)).k("crown", 96, rot=(-7, 2, 0), i="snap").k("crown", 106, rot=(-5, 1, 0))
    nub_rest(c, "R", 93, raise_=20.0, hand=10.0, i="snap")
    arms(c, 97, raise_=58.0, hand=22.0, ls=1.3, hls=1.1, loc=(0, 0, 0), i="snap")
    arms(c, 104, raise_=50.0, hand=18.0, ls=1.22, hls=1.08, loc=(0, 0, 0))
    osc(c, "cog", "rot", 1, 1.0, 4, f0=96, f1=104, env=decay(96, 8), layer="gig")
    fx(c, 92, freckle=0.0)
    fx(c, 94, freckle=0.9, i="snap")
    fx(c, 106, freckle=0.0)
    # -- one eye peeks: the window is empty
    lids(c, 105, up=1.0, side="R")
    lids(c, 107, up=0.15, low=0.0, shape=0, side="R", i="out")
    lids(c, 107, shape=0, side="R", i="const")
    gaze(c, 106, 0.0, -0.2)
    gaze(c, 109, -0.05, -0.65, i="snap")
    lids(c, 111, up=1.0, side="L")
    lids(c, 113, up=0.0, low=0.0, shape=4, brow=6.0, i="const")
    lids(c, 113, side="R", shape=4, up=0.0, i="const")
    mouth(c, 111, shape=1, open_=0.45, width=0.0, i="const")
    gaze(c, 113, pupil=1.3)
    # -- the giggle
    lids(c, 120, up=0.0, low=0.35, shape=1, brow=0.0, i="const")
    mouth(c, 120, shape=3, open_=0.5, width=0.3, i="const")
    gaze(c, 120, 0.0, 0.0, pupil=1.0)
    fx(c, 112, blush=0.6)
    fx(c, 122, blush=0.85, freckle=0.0)
    fx(c, 124, freckle=0.5, i="snap")
    fx(c, 132, freckle=0.0)
    osc(c, "cog", "rot", 1, 2.6, 5, f0=120, f1=136, env=decay(120, 16), layer="gig")
    squash_track(c, [(0, 1.0, "ease"), (118, 1.0, "ease"), (121, 1.03, "ease"), (124, 0.985, "ease"),
                     (127, 1.02, "ease"), (130, 0.99, "ease"), (134, 1.0, "ease")], layer="giggle")
    arms(c, 112, raise_=30.0, hand=12.0, ls=1.05, hls=1.0, loc=(0, 0, 0))
    arms(c, 124, raise_=8.0, hand=4.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    for side in ("L", "R"):
        nub_rest(c, side, 136)
    c.k("crown", 116, rot=(-2, 0, 0)).k("crown", 124, rot=(2, 4, 3)).k("crown", 138, rot=(0, 0, 0))
    # -- back to rest
    lids(c, 134, up=0.0, low=0.15, shape=1, i="const")
    lids(c, 138, up=0.0, low=0.0, shape=0, i="const")
    mouth(c, 136, shape=0, open_=0.0, width=0.2, i="const")
    mouth(c, 144, width=0.0)
    fx(c, 136, blush=0.5)
    fx(c, 144, blush=0.25)
    crown_follow(c, 0.6)
    antenna_follow(c, 1.2)
    c.event("knock_1", 38)
    c.event("knock_2", 62)
    c.event("knock_3", 66)
    c.event("knock_4", 92)
    c.event("film_pop", 93)
    return c


# ================================================================ speck_catch
# both nubs in front of its window, apart (ready), then meeting at its middle (the clap)
CUP_OPEN = dict(arm_dir=(-0.55, -0.8, 0.2), hand_dir=(-0.6, -0.75, 0.15), arm_ls=1.35, hand_ls=1.1,
                slide=(0.0, -0.08, 0.0))
CUP_SHUT = dict(arm_dir=(-0.8, -0.58, 0.1), hand_dir=(-0.92, -0.35, 0.05), arm_ls=1.8, hand_ls=1.45,
                slide=(-0.02, -0.08, 0.01))
CUP_PEEK = dict(arm_dir=(-0.78, -0.6, 0.12), hand_dir=(-0.85, -0.45, 0.12), arm_ls=1.7, hand_ls=1.3,
                slide=(-0.02, -0.08, 0.01))


def ant_pose(c, f, pose, i="ease"):
    for b, (rot, ls) in pose.items():
        c.k(b, f, rot=rot, lscale=(1.0, ls, 1.0), i=i)


def ant_mix(pose, k):
    """Fraction k of an antenna pose (rotations and stretch from rest)."""
    return {b: (tuple(a * k for a in rot), 1.0 + (ls - 1.0) * k) for b, (rot, ls) in pose.items()}


def speck_catch():
    c = Clip("speck_catch", 156, False, 2, "S B F",
             "Spots a speck drifting by and follows it with its eyes, swipes and misses, claps it between its "
             "nubs, peeks in: a glint flies out and up, and it watches it go, delighted")
    start(c)
    # -- spotted: up and to the side
    gaze(c, 2, 0.0, 0.0)
    gaze(c, 6, -0.55, 0.6, pupil=1.3, i="snap")
    c.k("crown", 3, rot=(0, 0, 0)).k("crown", 9, rot=(-5, -3, -7), i="snap")
    mouth(c, 6, shape=1, open_=0.12, width=-0.2, i="const")
    lids(c, 6, up=0.0, low=0.0, brow=4.0)
    lids(c, 44, up=0.0, low=0.0, brow=4.0)
    # -- it follows the speck's lazy drift, the head after the eyes
    path = [(12, -0.55, 0.62), (20, -0.15, 0.8), (28, 0.3, 0.62), (36, 0.55, 0.3), (42, 0.5, 0.22)]
    for f, x, y in path:
        gaze(c, f, x, y, i="smooth")
        c.k("crown", f + 3, rot=(-4.0 * y, 3.0 * x, 9.0 * x), i="smooth")
    c.k("cog", 6, rot=(0, 0, 0)).k("cog", 26, rot=(0, -1.5, 0)).k("cog", 38, rot=(0, 3, 0))
    # -- swipe! (the L nub, up at its side) and a miss: the speck dips away
    nub_rest(c, "L", 36)
    arm(c, "L", 40, raise_=-12.0, hand=-6.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arm(c, "L", 44, raise_=88.0, hand=20.0, ls=1.55, hls=1.15, loc=(0, 0, 0), i="snap")
    arm(c, "L", 50, raise_=70.0, hand=10.0, ls=1.4, hls=1.1, loc=(0, 0, 0))
    c.k("cog", 40, rot=(0, 2, 0)).k("cog", 44, rot=(0, 6, 0), i="snap").k("cog", 52, rot=(0, 1, 0))
    squash(c, 0, 1.0, layer="swipe")
    squash(c, 40, 0.97, layer="swipe")
    squash(c, 44, 1.06, i="snap", layer="swipe")
    squash(c, 52, 1.0, layer="swipe")
    gaze(c, 44, 0.5, 0.3)
    gaze(c, 47, -0.3, 0.1, pupil=1.0, i="snap")
    gaze(c, 54, -0.15, -0.05)
    c.k("crown", 46, rot=(-2, 2, 5)).k("crown", 50, rot=(2, -2, -4), i="snap")
    mouth(c, 46, shape=6, open_=0.0, width=-0.35, i="const")
    lids(c, 47, up=0.25, low=0.15, brow=-6.0)
    # -- ready: both nubs up before it, apart, eyes narrowed; the speck drifts down in front of its window
    arm_reach(c, "L", 58, **CUP_OPEN)
    nub_rest(c, "R", 48)
    arm_reach(c, "R", 57, **CUP_OPEN)
    gaze(c, 58, 0.0, -0.35, pupil=1.15)
    gaze(c, 64, 0.04, -0.45, pupil=1.15)
    c.k("crown", 56, rot=(6, 0, 0)).k("crown", 64, rot=(7, 1, 1))
    c.k("cog", 58, rot=(2, 0, 0))
    lids(c, 58, up=0.3, low=0.2, brow=-9.0)
    mouth(c, 58, shape=7, open_=0.0, width=-0.4, i="const")
    # a held stalk, a wee sway
    arm_reach(c, "L", 65, **CUP_OPEN)
    arm_reach(c, "R", 65, **CUP_OPEN)
    # -- CLAP
    arm_reach(c, "L", 69, i="snap", **CUP_SHUT)
    arm_reach(c, "R", 69, i="snap", **CUP_SHUT)
    squash(c, 0, 1.0, layer="clap")
    squash(c, 66, 1.02, layer="clap")
    squash(c, 69, 0.95, i="snap", layer="clap")
    squash(c, 74, 1.0, layer="clap")
    c.k("cog", 66, rot=(2, 0, 0)).k("cog", 69, rot=(4, 0, 0), i="snap")
    lids(c, 68, up=0.3, low=0.2)
    lids(c, 69, up=1.0, low=0.0, shape=2, brow=-4.0, i="const")
    mouth(c, 69, shape=6, open_=0.0, width=-0.5, i="const")
    # -- got it? one eye, then both, on the cupped nubs
    arm_reach(c, "L", 80, **CUP_SHUT)
    arm_reach(c, "R", 80, **CUP_SHUT)
    lids(c, 76, up=1.0, shape=2, side="L", i="const")
    lids(c, 77, up=0.2, low=0.1, shape=0, brow=4.0, side="L", i="const")
    lids(c, 81, up=1.0, shape=2, side="R", i="const")
    lids(c, 82, up=0.1, low=0.0, shape=0, brow=4.0, side="R", i="const")
    lids(c, 82, brow=4.0, side="L")
    gaze(c, 76, 0.0, -0.6, pupil=1.2)
    mouth(c, 78, shape=1, open_=0.1, width=-0.2, i="const")
    c.k("crown", 74, rot=(9, 0, 0)).k("crown", 86, rot=(9, -3, -4))
    # the peek: the nubs part a crack
    arm_reach(c, "L", 88, **CUP_PEEK)
    arm_reach(c, "R", 88, **CUP_PEEK)
    gaze(c, 88, 0.0, -0.65, pupil=1.45)
    lids(c, 88, up=0.0, low=0.0, shape=4, brow=8.0, i="const")
    mouth(c, 88, shape=1, open_=0.3, width=0.0, i="const")
    # -- the glint flies out and up
    arm_reach(c, "L", 93, **CUP_PEEK)
    arm_reach(c, "R", 93, **CUP_PEEK)
    arms(c, 98, raise_=42.0, hand=10.0, ls=1.2, hls=1.05, loc=(0, 0, 0), i="out")
    gaze(c, 94, 0.0, -0.55, pupil=1.4)
    gaze(c, 99, 0.05, 0.1, pupil=1.25, i="snap")
    gaze(c, 112, 0.1, 0.75, pupil=1.2)
    gaze(c, 124, 0.12, 0.85, pupil=1.15)
    c.k("crown", 94, rot=(9, -3, -4)).k("crown", 100, rot=(0, 0, 1), i="snap").k("crown", 114, rot=(-8, 2, 2))
    c.k("crown", 124, rot=(-9, 2, 2))
    c.k("cog", 94, rot=(4, 0, 0)).k("cog", 104, rot=(-2, 0, 0)).k("cog", 124, rot=(-2, 0, 0))
    squash(c, 0, 1.0, layer="joy")
    squash(c, 95, 1.0, layer="joy")
    squash(c, 99, 1.05, i="snap", layer="joy")
    squash(c, 106, 1.02, layer="joy")
    squash(c, 128, 1.0, layer="joy")
    lids(c, 96, up=0.0, low=0.0, shape=4, brow=10.0, i="const")
    lids(c, 108, up=0.0, low=0.0, brow=6.0)
    lids(c, 114, up=0.0, low=0.35, shape=1, brow=0.0, i="const")
    lids(c, 132, up=0.0, low=0.2, shape=0, i="const")
    mouth(c, 96, shape=1, open_=0.5, width=0.0, i="const")
    mouth(c, 112, shape=3, open_=0.45, width=0.3, i="const")
    fx(c, 94, blush=0.25, freckle=0.0)
    fx(c, 97, freckle=0.6, i="snap")
    fx(c, 104, blush=0.7)
    fx(c, 110, freckle=0.0)
    arms(c, 110, raise_=30.0, hand=6.0, ls=1.1, hls=1.0, loc=(0, 0, 0))
    # a tiny bye with the L nub
    arm(c, "L", 116, raise_=64.0, hand=-6.0, ls=1.35, hls=1.08, loc=(0, 0, 0))
    c.k("hand_L", 0, rot=(0, 0, 0), layer="bye")
    osc(c, "hand_L", "rot", 1, 18.0, 8, f0=118, f1=134, env=smooth_env(118, 134, 3), layer="bye")
    arm(c, "L", 134, raise_=60.0, hand=-6.0, ls=1.32, hls=1.08, loc=(0, 0, 0))
    arm(c, "R", 124, raise_=10.0, hand=4.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    # -- back to rest, a fond look after it
    nub_rest(c, "L", 146)
    nub_rest(c, "R", 140)
    gaze(c, 136, 0.05, 0.6)
    gaze(c, 146, 0.0, 0.0, pupil=1.0)
    c.k("crown", 134, rot=(-6, 2, 2)).k("crown", 148, rot=(0, 0, 0))
    c.k("cog", 134, rot=(-1, 0, 0)).k("cog", 148, rot=(0, 0, 0))
    lids(c, 146, up=0.0, low=0.0, shape=0, brow=0.0, i="const")
    mouth(c, 138, shape=0, open_=0.0, width=0.3, i="const")
    mouth(c, 156, width=0.0)
    fx(c, 140, blush=0.5)
    fx(c, 156, blush=0.25)
    crown_follow(c, 0.5)
    antenna_follow(c, 1.1)
    c.event("knock", 69)
    c.event("tap", 96)
    c.event("sparkle", 97)
    return c


# ================================================================ antenna_propeller
def antenna_propeller():
    N = 126
    c = Clip("antenna_propeller", N, False, 2, "S Q",
             "Twirls its antenna like a propeller, faster and faster, until its feet leave the floor; "
             "whoa! it sputters, plops down, shakes the stem straight and giggles")
    start(c)
    # -- the whirl: an angular speed per frame (degrees), the cone opening as it speeds up and tipped toward
    #    the viewer, so the loop draws an ellipse on screen: low as it passes in front, high behind
    speed = {12: 0.0, 14: 14.0, 28: 22.0, 34: 10.0, 38: 24.0, 46: 38.0, 56: 50.0, 66: 54.0, 80: 52.0,
             86: 36.0, 92: 18.0, 97: 0.0}
    cone = {12: 0.0, 16: 26.0, 30: 30.0, 36: 26.0, 46: 44.0, 58: 58.0, 80: 58.0, 90: 40.0, 97: 30.0}
    tip = {12: 0.0, 18: 14.0, 80: 18.0, 97: 10.0}

    def lerp_table(t, f):
        ks = sorted(t)
        if f <= ks[0]:
            return t[ks[0]]
        if f >= ks[-1]:
            return t[ks[-1]]
        for a, b in zip(ks, ks[1:]):
            if a <= f <= b:
                u = (f - a) / float(b - a)
                u = u * u * (3 - 2 * u)
                return t[a] + (t[b] - t[a]) * u
        return t[ks[-1]]

    theta = 0.0
    angles = {}
    for f in range(12, 98):
        angles[f] = theta
        theta += lerp_table(speed, f)
    lags = (("antenna_01", 0.0, 1.0), ("antenna_02", 28.0, 0.42), ("antenna_03", 52.0, 0.3),
            ("antenna_04", 70.0, 0.2))
    for f in range(12, 98):
        a = lerp_table(cone, f)
        b = lerp_table(tip, f)
        for bone, lag, k in lags:
            th = math.radians(angles[f] - lag)
            rx = (b if bone == "antenna_01" else 0.0) + k * a * math.cos(th)
            ry = k * a * math.sin(th)
            c.k(bone, f, rot=(rx, ry, 0.0), i="linear")
    # it ends whirling to a stop flopped over to the side, then flops further and is shaken straight
    flop = {"antenna_01": ((8.0, 34.0, 0.0), 1.0), "antenna_02": ((4.0, 22.0, 0.0), 1.0),
            "antenna_03": ((2.0, 16.0, 0.0), 1.0), "antenna_04": ((0.0, 10.0, 0.0), 1.0)}
    ant_pose(c, 103, flop)
    ant_pose(c, 108, flop)
    for f, s in ((111, -1.0), (114, 0.7), (117, -0.4), (120, 0.15), (124, 0.0)):
        ant_pose(c, f, {b: ((0.0, r[1] * s, 0.0), 1.0) for b, (r, _l) in flop.items()}, i="smooth")
    ant_pose(c, 126, ant_mix(flop, 0.0))
    # -- look up at it, curious
    gaze(c, 2, 0.0, 0.0)
    gaze(c, 8, 0.0, 0.8, pupil=1.15, i="snap")
    c.k("crown", 4, rot=(0, 0, 0)).k("crown", 10, rot=(-7, 0, 0))
    mouth(c, 8, shape=1, open_=0.12, i="const")
    # eyes follow the loop round on the slow twirl
    for f in range(14, 34, 2):
        th = math.radians(angles[f])
        gaze(c, f, 0.55 * math.sin(th), 0.75 + 0.1 * math.cos(th), i="smooth")
    # -- ooh: a grin, then the wind-up crouch
    gaze(c, 36, 0.0, 0.6, pupil=1.0)
    mouth(c, 30, shape=3, open_=0.4, width=0.25, i="const")
    lids(c, 30, up=0.0, low=0.25, shape=1, i="const")
    lids(c, 38, up=0.1, low=0.2, shape=0, brow=-7.0, i="const")
    mouth(c, 38, shape=3, open_=0.2, width=0.4, i="const")
    squash_track(c, [(0, 1.0, "ease"), (32, 1.0, "ease"), (38, 0.93, "ease"), (46, 1.02, "ease"),
                     (54, 1.08, "in"), (58, 1.1, "out"), (66, 1.12, "ease"), (78, 1.1, "ease"), (88, 1.04, "in"),
                     (92, 1.06, "out"), (95, 0.8, "snap"), (100, 1.08, "smooth"), (105, 0.95, "smooth"),
                     (110, 1.02, "smooth"), (116, 1.0, "ease")], layer="sq")
    arms(c, 32, raise_=0.0, hand=0.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arms(c, 38, raise_=-14.0, hand=-6.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arms(c, 50, raise_=34.0, hand=10.0, ls=1.1, hls=1.0, loc=(0, 0, 0))
    # -- lift off: on tiptoe, then up
    c.k("root", 0, loc=(0, 0, 0)).k("root", 56, loc=(0, 0, 0), i="out").k("root", 66, loc=(0, 0, 0.075), i="ease")
    for f, z in ((70, 0.082), (74, 0.072), (78, 0.08), (82, 0.074)):
        c.k("root", f, loc=(0, 0, z), i="smooth")
    c.k("root", 85, loc=(0, 0, 0.07), i="in").k("root", 94, loc=(0, 0, 0))
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 54, w=1.0, off=(0, 0, 0))
    plant_both(c, 58, w=0.0)
    plant_both(c, 93, w=0.0)
    plant_both(c, 94, w=1.0, off=(0, 0, 0))
    legs(c, 0, out=0.0, foot_up=0.0, lift=0.0)
    legs(c, 56, out=0.0, foot_up=0.0, lift=0.0)
    legs(c, 64, out=10.0, foot_up=-28.0, lift=-0.01)
    osc(c, "leg_L", "rot", 1, -7.0, 10, f0=64, f1=88, env=smooth_env(64, 88, 6), layer="kick")
    osc(c, "leg_R", "rot", 1, 7.0, 10, f0=64, f1=88, env=smooth_env(64, 88, 6), phase=math.pi, layer="kick")
    legs(c, 88, out=6.0, foot_up=-12.0, lift=0.0)
    legs(c, 93, out=0.0, foot_up=0.0, lift=0.0)
    # whoa: nubs flung out and flapping
    arms(c, 58, raise_=40.0, hand=12.0, ls=1.15, hls=1.0, loc=(0, 0, 0))
    arms(c, 62, raise_=72.0, hand=22.0, ls=1.42, hls=1.12, loc=(0, 0, 0), i="snap")
    arms(c, 86, raise_=66.0, hand=20.0, ls=1.38, hls=1.1, loc=(0, 0, 0))
    osc(c, "arm_L_01", "rot", 1, -9.0, 6, f0=64, f1=86, env=smooth_env(64, 86, 4), layer="flap")
    osc(c, "arm_R_01", "rot", 1, 9.0, 6, f0=64, f1=86, env=smooth_env(64, 86, 4), layer="flap")
    lids(c, 58, up=0.1, low=0.2, shape=0, brow=-7.0)
    lids(c, 61, up=0.0, low=0.0, shape=4, brow=10.0, i="const")
    gaze(c, 58, 0.0, 0.5, pupil=1.0)
    gaze(c, 61, 0.0, -0.45, pupil=0.6, i="snap")
    gaze(c, 72, 0.0, -0.5, pupil=0.65)
    mouth(c, 58, shape=3, open_=0.2, width=0.4)
    mouth(c, 60, shape=1, open_=0.7, width=0.0, i="const")
    fx(c, 60, freckle=0.0)
    fx(c, 62, freckle=0.8, i="snap")
    fx(c, 76, freckle=0.3)
    # -- sputter and plop
    gaze(c, 84, 0.0, -0.45, pupil=0.7)
    gaze(c, 88, 0.15, 0.6, pupil=0.9, i="snap")
    lids(c, 86, brow=14.0)
    mouth(c, 86, shape=2, open_=0.25, width=-0.1, i="const")
    arms(c, 92, raise_=40.0, hand=12.0, ls=1.15, hls=1.05, loc=(0, 0, 0))
    arms(c, 96, raise_=-12.0, hand=-5.0, ls=1.0, hls=1.0, loc=(0, 0, 0), i="snap")
    arms(c, 104, raise_=4.0, hand=2.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    lids(c, 94, up=0.7, low=0.5, shape=0, brow=4.0, i="snap")
    lids(c, 99, up=0.0, low=0.0)
    mouth(c, 94, shape=6, open_=0.0, width=0.55, i="const")
    fx(c, 92, freckle=0.0)
    # -- it looks up at the drooping stem and shakes it straight
    gaze(c, 100, 0.4, 0.7, pupil=1.0)
    c.k("crown", 92, rot=(-6, 0, 0)).k("crown", 100, rot=(-6, 5, 4))
    mouth(c, 100, shape=7, open_=0.0, width=-0.3, i="const")
    lids(c, 101, up=0.15, brow=6.0)
    c.k("cog", 0, rot=(0, 0, 0), layer="shake")
    c.k("cog", 108, rot=(0, 0, 0), layer="shake")
    osc(c, "cog", "rot", 1, 5.0, 6, f0=109, f1=121, env=decay(109, 12), layer="shake")
    c.k("crown", 108, rot=(-4, 3, 2)).k("crown", 116, rot=(0, 0, 0))
    lids(c, 108, up=1.0, low=0.0, shape=2, i="const")
    lids(c, 116, up=0.0, low=0.35, shape=1, brow=0.0, i="const")
    lids(c, 124, up=0.0, low=0.0, shape=0, i="const")
    mouth(c, 109, shape=6, open_=0.0, width=-0.2, i="const")
    mouth(c, 116, shape=3, open_=0.45, width=0.3, i="const")
    mouth(c, 124, shape=0, open_=0.0, width=0.1, i="const")
    mouth(c, 126, width=0.0)
    gaze(c, 112, 0.0, 0.0, pupil=1.0)
    fx(c, 112, blush=0.25)
    fx(c, 118, blush=0.7, freckle=0.5, i="snap")
    fx(c, 126, blush=0.25, freckle=0.0)
    arms(c, 116, raise_=10.0, hand=5.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arms(c, 124, raise_=0.0, hand=0.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    crown_follow(c, 0.6)
    c.event("jump", 57)
    c.event("land", 94)
    c.event("shake", 110)
    return c


# ================================================================ freckle_piano
# a nub on a freckle: L on the right-hand ones (screen right), R on the left-hand ones, mirrored
KEY_HI = dict(arm_dir=(-0.45, -0.85, 0.2), hand_dir=(-0.55, -0.8, 0.05), arm_ls=1.2, hand_ls=1.0,
              slide=(0.0, -0.08, 0.0))
KEY_LO = dict(arm_dir=(-0.35, -0.9, -0.1), hand_dir=(-0.4, -0.85, -0.25), arm_ls=1.1, hand_ls=1.0,
              slide=(0.0, -0.08, 0.0))
HOVER_HI = dict(arm_dir=(-0.15, -0.9, 0.3), hand_dir=(-0.2, -0.85, 0.25), arm_ls=1.3, hand_ls=1.0,
                slide=(0.0, -0.08, 0.0))
HOVER_LO = dict(arm_dir=(-0.15, -0.9, 0.0), hand_dir=(-0.2, -0.85, -0.05), arm_ls=1.25, hand_ls=1.0,
                slide=(0.0, -0.08, 0.0))


def strike_up(c, side, f, i="ease"):
    """A nub lifted at its side, ready to strike a freckle."""
    arm(c, side, f, raise_=48.0, hand=30.0, ls=1.15, hls=1.05, loc=(0.0, 0.0, 0.0), i=i)


def press(c, side, f, key, hover, approach=3, lift=4):
    """Hover, a quick press on the freckle, back to hover."""
    arm_reach(c, side, f - approach, i="in", **hover)
    arm_reach(c, side, f, i="out", **key)
    arm_reach(c, side, f + lift, **hover)


def freckle_piano():
    c = Clip("freckle_piano", 168, False, 2, "S B F",
             "Presses a freckle: it lights and a note pops out; it tries another, then plays a little tune on its "
             "freckles, ends on a two-nub chord and takes a bow")
    start(c)
    # -- it looks down at its freckles
    gaze(c, 2, 0.0, 0.0)
    gaze(c, 8, 0.3, -0.65, pupil=1.15, i="snap")
    c.k("crown", 3, rot=(0, 0, 0)).k("crown", 10, rot=(7, 4, 3))
    mouth(c, 8, shape=1, open_=0.1, width=-0.2, i="const")
    # -- press 1 (L, high freckle), surprise
    nub_rest(c, "L", 12)
    arm_reach(c, "L", 19, **HOVER_HI)
    press(c, "L", 24, KEY_HI, HOVER_HI, approach=3, lift=5)
    fx(c, 24, freckle=0.0)
    fx(c, 25, freckle=0.85, i="snap")
    fx(c, 36, freckle=0.0)
    squash(c, 0, 1.0, layer="key")
    squash(c, 23, 1.0, layer="key")
    squash(c, 24, 0.985, i="out", layer="key")
    squash(c, 26, 1.0, layer="key")
    lids(c, 24, up=0.0, low=0.0, shape=0)
    lids(c, 26, shape=4, brow=8.0, i="const")
    gaze(c, 26, pupil=1.4, i="snap")
    squash(c, 0, 1.0, layer="pop")
    squash(c, 25, 1.0, layer="pop")
    squash(c, 28, 1.045, i="snap", layer="pop")
    squash(c, 34, 1.0, layer="pop")
    mouth(c, 26, shape=1, open_=0.45, width=0.0, i="const")
    # did you hear that?
    gaze(c, 31, 0.0, 0.02, pupil=1.3, i="snap")
    c.k("crown", 26, rot=(7, 4, 3)).k("crown", 32, rot=(-2, 0, 0), i="snap")
    gaze(c, 40, 0.0, 0.0, pupil=1.15)
    # -- press 2 (L, lower freckle): yes, it plays
    gaze(c, 42, 0.3, -0.7, pupil=1.15, i="snap")
    c.k("crown", 40, rot=(-2, 0, 0)).k("crown", 45, rot=(7, 3, 2))
    lids(c, 42, up=0.0, low=0.0, shape=0, brow=0.0, i="const")
    arm_reach(c, "L", 40, **HOVER_LO)
    press(c, "L", 47, KEY_LO, HOVER_LO, approach=3, lift=4)
    fx(c, 47, freckle=0.0)
    fx(c, 48, freckle=0.85, i="snap")
    fx(c, 58, freckle=0.0)
    squash(c, 46, 1.0, layer="key")
    squash(c, 47, 0.985, i="out", layer="key")
    squash(c, 49, 1.0, layer="key")
    mouth(c, 48, shape=3, open_=0.35, width=0.25, i="const")
    fx(c, 48, blush=0.25)
    fx(c, 54, blush=0.6)
    # -- here goes: both nubs up like a pianist's, eyes closed in the groove
    arm_reach(c, "L", 51, **HOVER_LO)
    nub_rest(c, "R", 48)
    lids(c, 56, up=0.0, low=0.3, shape=1, i="const")
    mouth(c, 56, shape=1, open_=0.15, width=-0.2, i="const")
    gaze(c, 56, 0.0, -0.4, pupil=1.0)
    c.k("crown", 54, rot=(7, 3, 2)).k("crown", 60, rot=(4, 0, 0))
    squash(c, 52, 1.0, layer="pop")
    squash(c, 58, 1.03, layer="pop")
    squash(c, 62, 1.0, layer="pop")
    # -- the tune: R, L, R, L ... uneven, swaying into each key
    # each key struck from a nub raised at its side, so the strokes read at desktop size
    # (a note pops from whichever nub is higher: the one striking, the other one dropped low between its strokes)
    tune = [(64, "R", "HI"), (70, "L", "HI"), (75, "R", "LO"), (80, "L", "LO"), (86, "R", "HI"),
            (92, "L", "LO"), (97, "R", "HI"), (102, "L", "HI")]
    keys = {"HI": KEY_HI, "LO": KEY_LO}
    def low(sd, f):
        arm(c, sd, f, raise_=-4.0, hand=-2.0, ls=1.0, hls=1.0, loc=(0.0, 0.0, 0.0))

    last = {}
    for sd in ("L", "R"):
        low(sd, 58)
        last[sd] = 58
    for n, (f, sd, k) in enumerate(tune):
        if f - 6 > last[sd]:
            low(sd, f - 6)
        strike_up(c, sd, f - 3, i="in")
        arm_reach(c, sd, f, i="out", **keys[k])
        last[sd] = f
        later = [g for g, s2, _k in tune[n + 1:] if s2 == sd]
        if n + 1 < len(tune) and (not later or later[0] - f > 9):
            low(sd, f + 5)
            last[sd] = f + 5
        sg = 1.0 if sd == "L" else -1.0
        c.k("cog", f, rot=(1.0, 2.5 * sg, 0.0), i="smooth")
        c.k("crown", f, rot=(4.0, 3.0 * sg, 3.0 * sg), i="smooth")
        squash(c, f - 1, 1.0, layer="key")
        squash(c, f, 0.98, i="out", layer="key")
        squash(c, f + 2, 1.0, layer="key")
        fx(c, f, freckle=0.15)
        fx(c, f + 1, freckle=0.8, i="snap")
        fx(c, f + 4, freckle=0.25)
    c.k("cog", 56, rot=(0, 0, 0))
    c.k("cog", 104, rot=(0, 0, 0))
    for k, f in enumerate(range(64, 104, 4)):
        mouth(c, f, open_=0.22 if k % 2 == 0 else 0.1)
    # halfway it opens its eyes on you, showing off
    lids(c, 80, up=0.0, low=0.3)
    lids(c, 82, up=0.0, low=0.2, shape=0, brow=2.0, i="const")
    gaze(c, 80, 0.0, -0.4)
    gaze(c, 83, 0.0, 0.0, pupil=1.1, i="snap")
    gaze(c, 102, 0.0, 0.0, pupil=1.1)
    mouth(c, 82, shape=3, width=0.3, i="const")
    mouth(c, 102, shape=1, width=-0.2, i="const")
    # -- the chord: both nubs lifted high, a breath, then down together
    strike_up(c, "L", 106)
    strike_up(c, "R", 106)
    arms(c, 109, raise_=62.0, hand=-18.0, ls=1.3, hls=1.1, loc=(0, 0, 0))
    lids(c, 104, up=0.0, low=0.2, brow=2.0)
    lids(c, 106, up=0.0, low=0.0, shape=0, brow=-4.0, i="const")
    gaze(c, 106, 0.0, -0.3, pupil=1.1)
    mouth(c, 106, shape=7, open_=0.0, width=-0.3, i="const")
    squash(c, 104, 1.0, layer="pop")
    squash(c, 109, 1.06, layer="pop")
    c.k("crown", 104, rot=(2, 0, 0)).k("crown", 109, rot=(-4, 0, 0))
    arm_reach(c, "L", 113, i="snap", **KEY_HI)
    arm_reach(c, "R", 113, i="snap", **KEY_HI)
    squash(c, 113, 0.95, i="snap", layer="pop")
    c.k("crown", 113, rot=(8, 0, 0), i="snap")
    fx(c, 112, freckle=0.25)
    fx(c, 114, freckle=1.0, i="snap")
    fx(c, 126, freckle=0.7)
    fx(c, 134, freckle=0.0)
    lids(c, 114, up=0.1, low=0.2, shape=5, brow=0.0, i="const")
    mouth(c, 114, shape=3, open_=0.6, width=0.35, i="const")
    gaze(c, 114, 0.0, 0.0, pupil=1.0)
    # it holds the chord, trembling with pride
    osc(c, "cog", "rot", 1, 1.0, 4, f0=114, f1=124, env=decay(114, 10), layer="trem")
    c.k("cog", 0, rot=(0, 0, 0), layer="trem")
    arm_reach(c, "L", 122, **KEY_HI)
    arm_reach(c, "R", 122, **KEY_HI)
    squash(c, 118, 0.97, layer="pop")
    # -- the flourish and the bow
    arms(c, 127, raise_=70.0, hand=-10.0, ls=1.42, hls=1.12, loc=(0, 0, 0), i="snap")
    squash(c, 127, 1.04, i="snap", layer="pop")
    c.k("crown", 122, rot=(4, 0, 0)).k("crown", 127, rot=(-6, 0, 0), i="snap")
    c.k("cog", 128, rot=(0, 0, 0)).k("cog", 140, rot=(9, 0, 0)).k("cog", 146, rot=(9, 0, 0))
    c.k("cog", 156, rot=(0, 0, 0))
    c.k("crown", 140, rot=(10, 0, 0)).k("crown", 146, rot=(10, 0, 0)).k("crown", 158, rot=(0, 0, 0))
    squash(c, 140, 0.96, layer="pop")
    squash(c, 146, 0.96, layer="pop")
    squash(c, 154, 1.0, layer="pop")
    arms(c, 138, raise_=-14.0, hand=-4.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arms(c, 146, raise_=-14.0, hand=-4.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arms(c, 156, raise_=0.0, hand=0.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    lids(c, 132, up=0.0, low=0.35, shape=1, i="const")
    gaze(c, 136, 0.0, -0.2)
    mouth(c, 134, shape=0, open_=0.0, width=0.35, i="const")
    fx(c, 126, blush=0.6)
    fx(c, 140, blush=0.8)
    # -- back up, a satisfied look at you
    lids(c, 154, up=0.0, low=0.15, shape=1, i="const")
    lids(c, 160, up=0.0, low=0.0, shape=0, i="const")
    gaze(c, 154, 0.0, 0.0)
    mouth(c, 168, width=0.0)
    fx(c, 168, blush=0.25)
    crown_follow(c, 0.5)
    antenna_follow(c, 1.0)
    notes = [24, 47] + [f for f, _s, _k in tune]
    for k, f in enumerate(notes):
        c.event("finger_snap" if k == 0 else "finger_snap_%d" % (k + 1), f)
    c.event("finger_snap_%d" % (len(notes) + 1), 113)
    c.event("finger_snap_%d" % (len(notes) + 2), 115)
    c.event("sparkle", 114)
    return c


# ================================================================ melt_puddle
def melt_puddle():
    c = Clip("melt_puddle", 162, False, 2, "S F",
             "A long contented sigh and it melts into a low, wide puddle of bliss; it notices, pops back into "
             "shape with a boing, pats itself to check, relieved")
    start(c)
    # -- the big content inhale
    squash_track(c, [(0, 1.0, "ease"), (6, 1.0, "ease"), (20, 1.07, "ease"), (24, 1.07, "ease"),
                     (44, 0.86, "ease"), (72, 0.78, "in"), (86, 0.76, "ease"), (92, 0.75, "ease"),
                     (97, 1.22, "snap"), (102, 0.9, "smooth"), (107, 1.07, "smooth"), (112, 0.96, "smooth"),
                     (117, 1.02, "smooth"), (124, 1.0, "ease")], layer="melt")
    c.k("crown", 6, rot=(0, 0, 0)).k("crown", 20, rot=(-5, 0, 0))
    lids(c, 8, up=0.0, low=0.0)
    lids(c, 18, up=0.9, low=0.1)
    lids(c, 22, up=0.0, low=0.3, shape=1, i="const")
    mouth(c, 8, shape=1, open_=0.0, width=-0.3, i="const")
    mouth(c, 18, open_=0.2)
    arms(c, 6, raise_=0.0, hand=0.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arms(c, 20, raise_=20.0, hand=8.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    # -- the long sigh out, sinking, spreading
    mouth(c, 24, shape=1, open_=0.2)
    mouth(c, 36, shape=1, open_=0.05)
    mouth(c, 40, shape=0, open_=0.0, width=0.35, i="const")
    c.k("crown", 24, rot=(-5, 0, 0)).k("crown", 46, rot=(4, 3, 2)).k("crown", 80, rot=(5, 5, 3))
    c.k("crown", 0, scale=(1, 1, 1)).k("crown", 24, scale=(1, 1, 1))
    c.k("crown", 60, scale=(1.05, 1.05, 0.92), i="in").k("crown", 90, scale=(1.06, 1.06, 0.9))
    arms(c, 26, raise_=20.0, hand=8.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arms(c, 50, raise_=4.0, hand=-14.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arms(c, 88, raise_=6.0, hand=-16.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    # the antenna wilts sideways, happily
    for b, a, r, f in (("antenna_01", 4, 10, 52), ("antenna_02", 3, 14, 56), ("antenna_03", 2, 12, 60),
                       ("antenna_04", 1, 9, 62)):
        c.k(b, 22, rot=(0, 0, 0))
        c.k(b, f, rot=(a, r, 0), i="in")
        c.k(b, 90, rot=(a, r + 3, 0))
    # a blissful little wiggle in the puddle
    c.k("cog", 0, rot=(0, 0, 0), layer="wig")
    osc(c, "cog", "rot", 1, 1.6, 30, f0=48, f1=78, env=smooth_env(48, 78, 8), layer="wig")
    fx(c, 26, blush=0.25, freckle=0.0)
    fx(c, 56, blush=0.7, freckle=0.35)
    fx(c, 84, blush=0.7, freckle=0.35)
    gaze(c, 40, 0.0, -0.1)
    # -- something's off: one eye opens, looks down at itself
    lids(c, 74, up=0.0, low=0.3, shape=1, side="R", i="const")
    lids(c, 75, up=0.55, low=0.15, shape=0, side="R", i="const")
    gaze(c, 76, 0.0, -0.1)
    gaze(c, 79, -0.15, -0.7, i="snap")
    # -- uh oh: both eyes wide, a held beat
    lids(c, 85, up=0.0, low=0.0, shape=4, brow=12.0, i="const")
    gaze(c, 85, 0.0, -0.55, pupil=0.6, i="snap")
    mouth(c, 85, shape=1, open_=0.6, width=0.0, i="const")
    fx(c, 85, blush=0.3, freckle=1.0, i="snap")
    fx(c, 94, freckle=0.0)
    # -- BOING
    ant_rest = {b: ((0.0, 0.0, 0.0), 1.0) for b in ANT}
    ant_pose(c, 92, {"antenna_01": ((4.0, 13.0, 0.0), 0.95), "antenna_02": ((3.0, 17.0, 0.0), 0.95),
                     "antenna_03": ((2.0, 15.0, 0.0), 1.0), "antenna_04": ((1.0, 12.0, 0.0), 1.0)})
    ant_pose(c, 97, {"antenna_01": ((0.0, -6.0, 0.0), 1.2), "antenna_02": ((0.0, -4.0, 0.0), 1.15),
                     "antenna_03": ((0.0, -2.0, 0.0), 1.1), "antenna_04": ((0.0, 0.0, 0.0), 1.0)}, i="snap")
    ant_pose(c, 103, {"antenna_01": ((0.0, 6.0, 0.0), 0.9), "antenna_02": ((0.0, 5.0, 0.0), 0.94),
                      "antenna_03": ((0.0, 3.0, 0.0), 1.0), "antenna_04": ((0.0, 0.0, 0.0), 1.0)}, i="smooth")
    ant_pose(c, 109, {"antenna_01": ((0.0, -3.0, 0.0), 1.05), "antenna_02": ((0.0, -2.0, 0.0), 1.03),
                      "antenna_03": ((0.0, -1.0, 0.0), 1.0), "antenna_04": ((0.0, 0.0, 0.0), 1.0)}, i="smooth")
    ant_pose(c, 116, ant_rest)
    c.k("crown", 92, scale=(1.06, 1.06, 0.9)).k("crown", 97, scale=(0.97, 0.97, 1.06), i="snap")
    c.k("crown", 104, scale=(1.02, 1.02, 0.97), i="smooth").k("crown", 112, scale=(1, 1, 1))
    c.k("crown", 92, rot=(5, 5, 3)).k("crown", 97, rot=(-4, 0, 0), i="snap").k("crown", 106, rot=(2, 0, 0))
    arms(c, 92, raise_=6.0, hand=-16.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arms(c, 97, raise_=80.0, hand=24.0, ls=1.45, hls=1.12, loc=(0, 0, 0), i="snap")
    arms(c, 103, raise_=30.0, hand=10.0, ls=1.12, hls=1.0, loc=(0, 0, 0), i="smooth")
    arms(c, 110, raise_=-4.0, hand=-2.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    c.k("cog", 0, rot=(0, 0, 0), layer="wob")
    c.k("cog", 97, rot=(0, 0, 0), layer="wob")
    osc(c, "cog", "rot", 1, 3.5, 8, f0=98, f1=122, env=decay(98, 24), layer="wob")
    lids(c, 96, up=0.0, low=0.0, shape=4, brow=6.0, i="const")
    mouth(c, 96, shape=6, open_=0.0, width=0.5, i="const")
    gaze(c, 97, 0.0, 0.0, pupil=0.8)
    # -- pats itself to check it's all there (R nub on its side, twice)
    lids(c, 112, up=0.1, low=0.0, shape=0, brow=6.0, i="const")
    gaze(c, 114, -0.45, -0.5, pupil=1.0, i="snap")
    c.k("crown", 112, rot=(4, -3, -4))
    mouth(c, 114, shape=2, open_=0.05, width=-0.2, i="const")
    arm(c, "R", 116, raise_=34.0, hand=34.0, ls=1.05, hls=1.0, loc=(0, 0, 0))
    arm(c, "R", 120, raise_=-4.0, hand=-14.0, ls=1.0, hls=1.0, loc=(0, 0, 0), i="snap")
    arm(c, "R", 124, raise_=30.0, hand=30.0, ls=1.05, hls=1.0, loc=(0, 0, 0))
    arm(c, "R", 127, raise_=-4.0, hand=-14.0, ls=1.0, hls=1.0, loc=(0, 0, 0), i="snap")
    arm(c, "R", 134, raise_=0.0, hand=0.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arm(c, "L", 116, raise_=-4.0, hand=-2.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arm(c, "L", 128, raise_=0.0, hand=0.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    # -- relieved: a sigh, a sheepish grin at you
    squash(c, 0, 1.0, layer="relief")
    squash(c, 130, 1.0, layer="relief")
    squash(c, 136, 1.03, layer="relief")
    squash(c, 146, 0.975, layer="relief")
    squash(c, 156, 1.0, layer="relief")
    gaze(c, 136, 0.0, 0.0)
    c.k("crown", 130, rot=(4, -3, -4)).k("crown", 140, rot=(2, 4, 3)).k("crown", 156, rot=(0, 0, 0))
    lids(c, 136, up=0.0, low=0.35, shape=1, brow=2.0, i="const")
    lids(c, 156, up=0.0, low=0.0, shape=0, brow=0.0, i="const")
    mouth(c, 136, shape=0, open_=0.0, width=0.4, i="const")
    mouth(c, 162, width=0.0)
    fx(c, 112, blush=0.3)
    fx(c, 138, blush=0.75)
    fx(c, 162, blush=0.25)
    crown_follow(c, 0.6)
    antenna_follow(c, 1.0)
    c.event("snap", 95)
    c.event("knock_1", 120)
    c.event("knock_2", 127)
    return c


# ================================================================ jiggle_startle
def jiggle_startle():
    c = Clip("jiggle_startle", 150, False, 2, "S B F",
             "Shakes itself once; the jiggle goes on by itself and it freezes, eyes wide; it leans to test it, "
             "boing, then gets it and wiggles on purpose, giggling")
    start(c)
    # -- a quick self-shake, eyes squeezed
    c.k("cog", 0, rot=(0, 0, 0), layer="shake")
    osc(c, "cog", "rot", 1, 5.0, 6, f0=3, f1=15, env=smooth_env(3, 15, 2), layer="shake")
    lids(c, 2, up=1.0, low=0.0, shape=2, i="const")
    mouth(c, 2, shape=6, open_=0.0, width=-0.2, i="const")
    osc(c, "arm_L_01", "rot", 1, -10.0, 6, f0=3, f1=15, env=smooth_env(3, 15, 2), layer="osc")
    osc(c, "arm_R_01", "rot", 1, 10.0, 6, f0=3, f1=15, env=smooth_env(3, 15, 2), layer="osc")
    c.k("arm_L_01", 0, rot=(0, 0, 0), layer="osc").k("arm_R_01", 0, rot=(0, 0, 0), layer="osc")
    # -- done; eyes open, pleased... but the jelly goes on jiggling, bigger
    lids(c, 15, up=0.0, low=0.2, shape=1, i="const")
    mouth(c, 15, shape=0, open_=0.0, width=0.3, i="const")
    c.k("cog", 0, rot=(0, 0, 0), layer="self")
    osc(c, "cog", "rot", 1, 6.5, 9, f0=15, f1=42,
        env=lambda f: min(1.0, (f - 15) / 4.0) * max(0.0, 1.0 - max(0.0, f - 26) / 16.0), layer="self")
    squash_track(c, [(0, 1.0, "ease"), (15, 1.0, "ease"), (18, 1.07, "smooth"), (22, 0.93, "smooth"),
                     (27, 1.06, "smooth"), (31, 0.95, "smooth"), (36, 1.025, "smooth"), (41, 0.99, "smooth"),
                     (46, 1.0, "ease")], layer="self")
    # it freezes: wide eyes, small pupils, nubs stiff
    lids(c, 19, up=0.0, low=0.0, shape=4, brow=10.0, i="const")
    gaze(c, 19, 0.0, 0.0, pupil=0.6, i="snap")
    mouth(c, 19, shape=6, open_=0.0, width=-0.5, i="const")
    arms(c, 16, raise_=0.0, hand=0.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arms(c, 20, raise_=26.0, hand=-6.0, ls=1.05, hls=1.0, loc=(0, 0, 0), i="snap")
    arms(c, 40, raise_=24.0, hand=-6.0, ls=1.05, hls=1.0, loc=(0, 0, 0))
    gaze(c, 24, 0.0, -0.65, pupil=0.65, i="snap")
    gaze(c, 34, 0.05, -0.6, pupil=0.65)
    fx(c, 19, freckle=0.0)
    fx(c, 20, freckle=0.6, i="snap")
    fx(c, 30, freckle=0.0)
    # -- suspicious: a look at one side, the other
    lids(c, 42, up=0.0, low=0.0, shape=0, brow=10.0, i="const")
    lids(c, 46, up=0.35, low=0.2, brow=-8.0)
    gaze(c, 44, 0.0, -0.6, pupil=0.85)
    gaze(c, 48, -0.55, -0.45, pupil=0.9, i="snap")
    gaze(c, 53, -0.5, -0.45)
    gaze(c, 56, 0.55, -0.45, i="snap")
    gaze(c, 60, 0.5, -0.45)
    gaze(c, 67, 0.45, -0.45)
    c.k("crown", 44, rot=(4, 0, 0)).k("crown", 49, rot=(5, -4, -5), i="snap").k("crown", 56, rot=(5, 4, 5),
                                                                                  i="snap")
    mouth(c, 46, shape=7, open_=0.0, width=-0.3, i="const")
    arms(c, 48, raise_=6.0, hand=0.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    # -- the test: a slow lean... boing!
    c.k("cog", 58, rot=(0, 0, 0)).k("cog", 68, rot=(0, 5.0, 0), i="in")
    c.k("cog", 72, rot=(0, 1.0, 0)).k("cog", 80, rot=(0, 0, 0))
    c.k("cog", 68, rot=(0, 0, 0), layer="boing")
    c.k("cog", 0, rot=(0, 0, 0), layer="boing")
    osc(c, "cog", "rot", 1, -4.0, 7, f0=68, f1=84, env=decay(68, 16), layer="boing")
    squash_track(c, [(0, 1.0, "ease"), (67, 1.0, "ease"), (69, 1.06, "snap"), (72, 0.95, "smooth"),
                     (76, 1.03, "smooth"), (80, 0.99, "smooth"), (84, 1.0, "ease")], layer="boing")
    lids(c, 68, up=0.35, low=0.2, brow=-8.0)
    lids(c, 69, up=0.0, low=0.0, shape=4, brow=10.0, i="const")
    gaze(c, 69, 0.0, -0.5, pupil=0.6, i="snap")
    mouth(c, 69, shape=1, open_=0.35, width=0.0, i="const")
    arms(c, 66, raise_=6.0, hand=0.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arms(c, 70, raise_=30.0, hand=-8.0, ls=1.08, hls=1.0, loc=(0, 0, 0), i="snap")
    arms(c, 80, raise_=16.0, hand=-4.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    fx(c, 68, freckle=0.0)
    fx(c, 69, freckle=0.7, i="snap")
    fx(c, 80, freckle=0.0)
    # -- it gets it: a slow grin at you
    gaze(c, 80, 0.0, -0.5, pupil=0.8)
    gaze(c, 86, 0.0, 0.0, pupil=1.0, i="snap")
    lids(c, 80, up=0.0, low=0.0, shape=0, brow=4.0, i="const")
    lids(c, 88, up=0.2, low=0.35, brow=-4.0)
    mouth(c, 82, shape=0, open_=0.0, width=0.0, i="const")
    mouth(c, 92, width=0.55)
    c.k("crown", 80, rot=(0, 0, 0)).k("crown", 90, rot=(0, 5, 4))
    fx(c, 84, blush=0.25)
    fx(c, 94, blush=0.6)
    # -- the shimmy on purpose
    sh = smooth_env(94, 134, 7)
    c.k("cog", 0, rot=(0, 0, 0), layer="shim")
    osc(c, "cog", "rot", 1, 6.5, 8, f0=94, f1=134, env=sh, layer="shim")
    osc(c, "cog", "rot", 2, 4.0, 8, f0=94, f1=134, env=sh, phase=0.9, layer="shim")
    c.k("crown", 0, rot=(0, 0, 0), layer="shim")
    osc(c, "crown", "rot", 1, 4.0, 8, f0=94, f1=134, env=sh, phase=-1.0, layer="shim")
    squash_track(c, [(0, 1.0, "ease"), (94, 1.0, "ease")] +
                 [(98 + 4 * k, 1.035 if k % 2 == 0 else 0.97, "smooth") for k in range(9)] +
                 [(136, 1.0, "ease")], layer="shim")
    arms(c, 94, raise_=16.0, hand=-4.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    arms(c, 100, raise_=42.0, hand=14.0, ls=1.18, hls=1.04, loc=(0, 0, 0))
    osc(c, "arm_L_01", "rot", 1, -14.0, 8, f0=98, f1=132, env=smooth_env(98, 132, 6), phase=1.6, layer="osc")
    osc(c, "arm_R_01", "rot", 1, 14.0, 8, f0=98, f1=132, env=smooth_env(98, 132, 6), phase=1.6, layer="osc")
    arms(c, 128, raise_=40.0, hand=14.0, ls=1.18, hls=1.04, loc=(0, 0, 0))
    arms(c, 140, raise_=0.0, hand=0.0, ls=1.0, hls=1.0, loc=(0, 0, 0))
    lids(c, 96, up=0.0, low=0.35, shape=1, brow=0.0, i="const")
    mouth(c, 96, shape=3, open_=0.5, width=0.3, i="const")
    for k, f in enumerate(range(100, 132, 4)):
        mouth(c, f, open_=0.6 if k % 2 == 0 else 0.35)
    fx(c, 96, freckle=0.0)
    fx(c, 104, blush=0.8, freckle=0.55)
    fx(c, 126, freckle=0.55)
    fx(c, 136, freckle=0.0)
    # -- settles, content
    lids(c, 134, up=0.0, low=0.2, shape=1, i="const")
    lids(c, 144, up=0.0, low=0.0, shape=0, i="const")
    mouth(c, 134, shape=0, open_=0.0, width=0.3, i="const")
    mouth(c, 150, width=0.0)
    c.k("crown", 132, rot=(0, 5, 4)).k("crown", 146, rot=(0, 0, 0))
    fx(c, 150, blush=0.25)
    squash(c, 0, 1.0, layer="sigh")
    squash(c, 134, 1.0, layer="sigh")
    squash(c, 140, 0.975, layer="sigh")
    squash(c, 148, 1.0, layer="sigh")
    crown_follow(c, 0.8)
    antenna_follow(c, 1.5)
    nub_follow(c, 0.3)
    c.event("shake", 4)
    c.event("hiccup", 69)
    c.event("shake_2", 100)
    return c


SCENES = [film_poke, speck_catch, antenna_propeller, freckle_piano, melt_puddle, jiggle_startle]
SCENE_NAMES = ["film_poke", "speck_catch", "antenna_propeller", "freckle_piano", "melt_puddle", "jiggle_startle"]
SCENE_FRAMES = [144, 156, 126, 168, 162, 150]
