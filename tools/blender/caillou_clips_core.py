"""Caillou's version of the jelly's first 30 clips: same names, lengths and loops, acted as a stone."""

import math

from mathutils import Vector

import caillou_spec as S
import creature_anim as CA

from caillou_clips import (BREATHE, CALM, DIM, FLASH, FLICKER, TWINKLE, Clip, arm, arm_rest, arm_to,  # noqa: F401
                           arms, arms_up, blink, body, cover_eyes, crystal_follow, crystals, decay,
                           flail, fx, gaze, geode, hop, jump, leg, legs, lids, limb_follow, look,
                           mouth, osc, paddle, plant_both, rattle, reach, rest_face, rock, sit, stand,
                           thud, thud_track, tuck)
from caillou_clips_dance import dance_loop


def idle_breathe():
    c = Clip("idle_breathe", 90, True, 1, "L S B F M",
             "A stone at rest: a slow breath lifts the shell 2 mm, a tiny sway, the crystals glow and fade")
    stand(c)
    body(c, 0, z=0.0, i="ease")
    body(c, 40, z=0.0022, i="ease")
    osc(c, "cog", "rot", 1, 0.5, 90, phase=0.0)
    osc(c, "cog", "rot", 0, 0.35, 90, phase=1.0)
    arm(c, "L", 0, raise_=0.0)
    arm(c, "L", 44, raise_=3.0, hand=3.0)
    arm(c, "R", 0, raise_=0.0)
    arm(c, "R", 47, raise_=3.0, hand=3.0)
    lids(c, 0, up=0.06, low=0.0, shape=0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    gaze(c, 0, 0.0, 0.0)
    fx(c, 0, blush=0.25, light=0.10, inner=0.0)
    fx(c, 45, light=0.22)
    geode(c, 0, bristle=0.0, flicker=0.0, mode=CALM)
    return c


def walk_waddle():
    c = Clip("walk_waddle", 24, True, 1, "L S Q F B",
             "Little quick steps toward +X (two of 0.10 m): a heavy pebble's waddle, the shell rolling over onto "
             "each stance foot and lifting as the other swings past, a soft clunk on each contact")
    # the shell rolls over the stance foot (left 0..12, right 12..24), its weight shifting over it, rising at the
    # passing and settling heavily on the contact; a lag of a frame or two between the feet and the stone
    for f, ry, x, rz in ((1, 0.0, 0.0, 0.0), (7, 10.5, 0.015, 4.0), (13, 0.0, 0.0, 0.0), (19, -10.5, -0.015, -4.0)):
        body(c, f, tilt=ry, x=x, turn=rz, i="smooth")
    for f0 in (0, 12):
        body(c, f0, z=-0.004, i="out")
        body(c, f0 + 6, z=0.013, i="in")
    body(c, 24, z=-0.004, i="out")
    body(c, 0, lean=4.0, i="smooth")
    body(c, 3, lean=2.5, i="smooth")
    body(c, 8, lean=4.5, i="smooth")
    body(c, 15, lean=2.5, i="smooth")
    body(c, 20, lean=4.5, i="smooth")
    thud_track(c, [(0, 0.985, "linear"), (2, 1.0, "out"), (12, 0.985, "linear"), (14, 1.0, "out"),
                   (24, 0.985, "linear")])
    # the feet: lifted high enough to read, the toe up as it swings, set down flat
    c.plant("R", 0, w=1.0, off=(-0.05, 0, 0.0), i="out")
    c.plant("R", 5, off=(-0.012, 0, 0.055), i="ease")
    c.plant("R", 9, off=(0.035, 0, 0.03), i="in")
    c.plant("R", 12, off=(0.05, 0, 0.0), i="linear")
    c.plant("L", 0, w=1.0, off=(0.05, 0, 0.0), i="linear")
    c.plant("L", 12, off=(-0.05, 0, 0.0), i="out")
    c.plant("L", 17, off=(-0.012, 0, 0.055), i="ease")
    c.plant("L", 21, off=(0.035, 0, 0.03), i="in")
    c.k("foot_R", 0, rot=(0, 0, 0), i="smooth").k("foot_R", 4, rot=(18, 0, 0), i="smooth")
    c.k("foot_R", 8, rot=(-16, 0, 0), i="smooth").k("foot_R", 12, rot=(0, 0, 0), i="smooth")
    c.k("foot_L", 12, rot=(0, 0, 0), i="smooth").k("foot_L", 16, rot=(18, 0, 0), i="smooth")
    c.k("foot_L", 20, rot=(-16, 0, 0), i="smooth").k("foot_L", 0, rot=(0, 0, 0), i="smooth")
    # the little arms swing against the feet, a frame behind the stone
    for f, rl, rr in ((2, 0.0, 0.0), (8, 24.0, -10.0), (14, 0.0, 0.0), (20, -10.0, 24.0)):
        arm(c, "L", f, raise_=rl, fwd=0.7 * rl, hand=0.4 * rl, i="smooth")
        arm(c, "R", f, raise_=rr, fwd=0.7 * rr, hand=0.4 * rr, i="smooth")
    gaze(c, 0, 0.3, -0.05)
    lids(c, 0, up=0.05, low=0.0, shape=0, brow=-3.0)
    mouth(c, 0, shape=0, open_=0.0, width=0.15)
    fx(c, 0, blush=0.25, light=0.12)
    geode(c, 0, bristle=0.0, flicker=0.0, mode=CALM)
    crystal_follow(c, 1.3)
    return c


def land_bounce():
    c = Clip("land_bounce", 24, False, 1, "S Q R F",
             "Lands like a stone: a thud (3 percent), a dust puff, a heavy rock forward and back, limbs flop")
    stand(c)
    rest_face(c)
    thud_track(c, [(0, 0.97, "ease"), (3, 1.0, "out"), (24, 1.0, "ease")])
    # the little legs take the weight (the stone sinks onto them), then it rocks side to side and settles
    body(c, 0, lean=0.0, tilt=0.0, z=-0.022)
    body(c, 2, lean=4.0, z=-0.026, i="out")
    body(c, 7, lean=-2.0, z=0.002)
    body(c, 12, lean=1.0, z=0.0)
    body(c, 18, lean=0.0)
    rock(c, 1, 5.0, 8, 4, comp=1)
    arms(c, 0, raise_=40.0, hand=10.0)
    arms(c, 3, raise_=-14.0, hand=-10.0, i="snap")
    arms(c, 9, raise_=6.0, hand=4.0)
    arms(c, 16, raise_=-2.0, hand=0.0)
    arms(c, 24, raise_=0.0, hand=0.0)
    lids(c, 0, up=0.0, low=0.0, shape=2, i="const")
    lids(c, 3, up=0.3, low=0.2, shape=0, brow=6.0, i="const")
    lids(c, 12, up=0.05, low=0.0, brow=0.0)
    mouth(c, 0, shape=6, open_=0.0, width=-0.2, i="const")
    mouth(c, 5, shape=0, width=0.0, i="const")
    fx(c, 0, light=0.35)
    fx(c, 10, light=0.12)
    geode(c, 0, flicker=0.6, mode=FLICKER, i="const")
    geode(c, 9, flicker=0.0, mode=CALM, i="const")
    rattle(c, 0, 12, amp=2.5)
    c.event("impact", 0)
    c.event("dust_puff", 0)
    return c




def idle_lookaround():
    c = Clip("idle_lookaround", 72, False, 2, "S B F",
             "Glances left and right, the eyes first and the heavy stone turning after them, a look up, a blink")
    stand(c)
    rest_face(c)
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 3, -0.7, 0.05, i="snap")
    gaze(c, 18, -0.65, 0.0)
    gaze(c, 22, 0.7, 0.05, i="snap")
    gaze(c, 36, 0.62, 0.0)
    gaze(c, 40, 0.1, 0.65, i="snap")
    gaze(c, 54, 0.1, 0.6)
    gaze(c, 60, 0.0, 0.0)
    body(c, 0, turn=0.0, tilt=0.0, lean=0.0)
    body(c, 9, turn=-9.0, tilt=-2.0)
    body(c, 13, turn=-11.0, tilt=-2.5)          # the weight carries it a little past
    body(c, 19, turn=-10.0, tilt=-2.0)
    body(c, 28, turn=10.0, tilt=2.0)
    body(c, 32, turn=12.0, tilt=2.5)
    body(c, 38, turn=10.5, tilt=2.0)
    body(c, 46, turn=2.0, tilt=0.0, lean=-4.0)
    body(c, 56, turn=2.0, lean=-4.0)
    body(c, 64, turn=0.0, lean=0.0)
    arms(c, 0, raise_=0.0, hand=0.0)
    arms(c, 46, raise_=6.0, hand=4.0)
    arms(c, 64, raise_=0.0, hand=0.0)
    blink(c, 21)
    mouth(c, 44, shape=1, open_=0.0, i="const")
    mouth(c, 47, open_=0.18)
    mouth(c, 56, open_=0.18)
    mouth(c, 59, shape=0, open_=0.0, i="const")
    limb_follow(c, 0.8)
    crystal_follow(c)
    return c


def roll_loop():
    c = Clip("roll_loop", 16, True, 1, "S Q",
             "Tucked into a pebble: limbs in, crystals folded, eyes shut; the runtime spins it (r = 0.30 m), "
             "the clip adds the lumpy bump of a stone that is not quite round")
    tuck(c, 0, 1.0)
    geode(c, 0, bristle=-1.0, flicker=0.0, mode=CALM)
    lids(c, 0, up=0.0, low=0.0, shape=2, brow=6.0)
    mouth(c, 0, shape=2, open_=0.1, width=-0.2)
    gaze(c, 0, 0.0, 0.0)
    fx(c, 0, blush=0.4, light=0.25, inner=0.0)
    for f, z in ((0, 0.0), (4, 0.008), (8, 0.0), (12, 0.008)):
        body(c, f, z=z, i="smooth")
    return c


def dizzy():
    c = Clip("dizzy", 45, False, 2, "S Q B",
             "Spiral eyes, the stone wobbling round in a slow circle on its feet, crystals dimming, then a shake")
    stand(c)
    rest_face(c)
    lids(c, 0, shape=3, up=0.0, low=0.0, i="const")
    lids(c, 34, shape=0, up=0.25, low=0.1, i="const")
    lids(c, 45, up=0.05, low=0.0)
    for f, rx, ry in ((0, 0.0, 0.0), (6, 5.0, 4.0), (12, -1.0, 7.0), (18, -5.0, 0.0), (24, 0.0, -6.0),
                      (30, 3.0, -2.0), (34, 0.0, 0.0)):
        body(c, f, lean=rx, tilt=ry, i="smooth")
    osc(c, "cog", "rot", 2, 7.0, 4, f0=34, f1=42, env=decay(34, 8))
    body(c, 45, lean=0.0, tilt=0.0)
    arms(c, 0, raise_=0.0, hand=0.0)
    arms(c, 8, raise_=-10.0, hand=-15.0)
    arms(c, 34, raise_=-8.0, hand=-10.0)
    arms(c, 44, raise_=0.0, hand=0.0)
    mouth(c, 0, shape=2, open_=0.15, width=0.0, i="const")
    mouth(c, 36, shape=0, open_=0.0, width=0.0, i="const")
    fx(c, 0, light=0.3)
    fx(c, 30, light=0.05)
    fx(c, 45, light=0.12)
    geode(c, 0, mode=DIM, flicker=0.3, i="const")
    geode(c, 36, mode=CALM, flicker=0.0, i="const")
    limb_follow(c, 1.0)
    crystal_follow(c, 1.2)
    return c


def sleep_enter():
    c = Clip("sleep_enter", 60, False, 1, "S B M",
             "Sits down heavily on its round bottom, feet out in front, hugs itself, the eyes close in two heavy "
             "blinks and the crystals fold in and start to breathe")
    stand(c)
    rest_face(c)
    body(c, 0, z=0.0, lean=0.0, tilt=0.0)
    # anticipation: a little rise, then the drop onto its bottom
    body(c, 6, z=0.006, lean=-2.0, i="ease")
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 10, w=1.0, off=(0, 0, 0))
    plant_both(c, 14, off=(0.02, -0.06, 0.04))           # the feet step out in front as it sits
    sit(c, 18, lean=4.0, i="in")
    thud(c, 0, 1.0)
    thud(c, 18, 0.98, i="in")
    thud(c, 22, 1.0)
    sit(c, 24, lean=1.5)
    sit(c, 60, lean=6.0, tilt=3.0)
    arms(c, 0, raise_=0.0, hand=0.0)
    arms(c, 16, raise_=22.0, hand=10.0, i="snap")
    arms(c, 24, raise_=-6.0, hand=-6.0)
    reach(c, "L", 44, 0.15, 0.27, bend=-20.0)
    reach(c, "R", 48, 0.15, 0.27, bend=-20.0)
    reach(c, "L", 60, 0.14, 0.265, bend=-24.0)
    reach(c, "R", 60, 0.14, 0.265, bend=-24.0)
    lids(c, 0, up=0.05)
    lids(c, 20, up=0.0, shape=4, i="const")
    lids(c, 23, up=0.3, shape=0, i="const")
    lids(c, 30, up=0.55)
    lids(c, 34, up=1.0, i="in")
    lids(c, 38, up=0.6)
    lids(c, 44, up=0.7)
    lids(c, 48, up=1.0, i="in")
    lids(c, 50, up=1.0, shape=2, i="const")
    mouth(c, 20, shape=1, open_=0.25, i="const")
    mouth(c, 26, shape=0, open_=0.0, width=0.0, i="const")
    mouth(c, 50, shape=1, open_=0.08, width=-0.2, i="const")
    gaze(c, 30, 0.0, -0.2)
    fx(c, 0, blush=0.25, light=0.12)
    fx(c, 60, blush=0.35, light=0.3)
    geode(c, 0, bristle=0.0, mode=CALM, i="const")
    geode(c, 18, bristle=0.0)
    geode(c, 22, bristle=0.15, i="snap")
    geode(c, 30, bristle=0.0)
    geode(c, 52, bristle=-0.5, mode=BREATHE)
    geode(c, 60, bristle=-0.5)
    rattle(c, 18, 10, amp=2.0)
    c.event("clunk", 18)
    c.event("dust_puff", 18)
    limb_follow(c, 0.6)
    return c


def _sleeping(c, f, i="ease"):
    sit(c, f, lean=6.0, tilt=3.0, i=i)
    reach(c, "L", f, 0.14, 0.265, bend=-24.0, i=i)
    reach(c, "R", f, 0.14, 0.265, bend=-24.0, i=i)
    lids(c, f, up=1.0, low=0.0, shape=2, brow=0.0, i=i)
    mouth(c, f, shape=1, open_=0.08, width=-0.2, i=i)
    gaze(c, f, 0.0, -0.2, i=i)
    geode(c, f, bristle=-0.5, flicker=0.0, mode=BREATHE, i=i)


def sleep_loop():
    c = Clip("sleep_loop", 120, True, 1, "B M",
             "Curled up asleep on its bottom, hugging itself: 4 s breaths rock it back and up a little, the "
             "mittens rise with each, the crystals breathe light in and out with them, the mouth puffs")
    _sleeping(c, 0)
    for f0 in (0, 60):
        # a stone breathes by rocking on its round bottom, not by swelling
        body(c, f0, z=0.0, lean=0.0, layer="br")
        body(c, f0 + 26, z=0.007, lean=-2.6, layer="br")
        body(c, f0 + 34, z=0.007, lean=-2.6, layer="br")
        body(c, f0 + 60, z=0.0, lean=0.0, layer="br")
        for side, sg in (("L", 1.0), ("R", -1.0)):
            c.k("arm_%s_01" % side, f0, rot=(0.0, 0.0, 0.0), layer="br")
            c.k("arm_%s_01" % side, f0 + 28, rot=(0.0, -sg * 5.0, 0.0), layer="br")
            c.k("arm_%s_01" % side, f0 + 60, rot=(0.0, 0.0, 0.0), layer="br")
        fx(c, f0, blush=0.35, light=0.18, inner=0.08)
        fx(c, f0 + 28, light=0.5, inner=0.24)
        mouth(c, f0 + 28, open_=0.16)
        mouth(c, f0 + 50, open_=0.06)
    return c


def sleepy_yawn():
    c = Clip("sleepy_yawn", 60, False, 2, "S B M",
             "A big yawn: leans back, little arms up in a stretch, mouth wide, eyes squeezed, then sinks a little "
             "with heavy lids and dim crystals")
    stand(c)
    rest_face(c)
    body(c, 0, lean=0.0, z=0.0)
    body(c, 8, lean=2.0, z=-0.004)
    body(c, 20, lean=-7.0, z=0.008, i="ease")
    body(c, 34, lean=-8.0, z=0.009)
    body(c, 44, lean=3.0, z=-0.012, i="ease")
    body(c, 60, lean=2.0, z=-0.010)
    arms(c, 0, raise_=0.0, hand=0.0)
    arms(c, 8, raise_=-8.0, hand=-6.0)
    arms_up(c, 20, raise_=104.0, hand=20.0, ls=1.3)
    arms_up(c, 34, raise_=110.0, hand=26.0, ls=1.35, up=0.095)
    arm(c, "L", 44, raise_=-10.0, hand=-8.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arm(c, "R", 44, raise_=-10.0, hand=-8.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arms(c, 60, raise_=-12.0, hand=-8.0, ls=1.0)
    mouth(c, 0, shape=0, open_=0.0)
    mouth(c, 10, shape=4, open_=0.2, i="const")
    mouth(c, 22, open_=1.0)
    mouth(c, 34, open_=0.95)
    mouth(c, 42, open_=0.2)
    mouth(c, 46, shape=0, open_=0.0, width=-0.1, i="const")
    lids(c, 10, up=0.3)
    lids(c, 18, up=1.0, shape=2, i="const")
    lids(c, 40, up=0.6, shape=0, i="const")
    lids(c, 50, up=0.55, low=0.1)
    lids(c, 60, up=0.5, low=0.1)
    fx(c, 40, light=0.12)
    fx(c, 60, light=0.04)
    geode(c, 44, mode=DIM, i="const")
    geode(c, 40, bristle=0.0)
    geode(c, 50, bristle=-0.3)
    limb_follow(c, 0.8)
    crystal_follow(c)
    return c


def pet_loop():
    c = Clip("pet_loop", 40, True, 1, "L S Q R B",
             "Rubbed: leans into the hand, rocking a little with it, ^^ eyes, a deep blush, the crystals glowing "
             "and twinkling, the feet tapping")
    stand(c)
    for f, ry, rz in ((0, 6.0, 4.0), (10, 9.0, 6.0), (20, 6.0, 4.0), (30, 3.5, 2.0)):
        body(c, f, tilt=ry, turn=rz, lean=2.0, i="smooth")
    body(c, 0, z=0.0, layer="br")
    body(c, 10, z=0.004, layer="br")
    body(c, 20, z=0.0, layer="br")
    body(c, 30, z=0.004, layer="br")
    reach(c, "L", 0, 0.16, 0.27, out=0.05, bend=-25.0, i="smooth")
    reach(c, "L", 20, 0.15, 0.28, bend=-28.0, i="smooth")
    reach(c, "R", 0, 0.15, 0.28, bend=-28.0, i="smooth")
    reach(c, "R", 20, 0.16, 0.27, out=0.05, bend=-25.0, i="smooth")
    for f, side in ((4, "L"), (24, "R")):
        sg = 1 if side == "L" else -1
        c.plant(side, f, off=(0, 0, 0), i="out")
        c.plant(side, f + 4, off=(0, -0.01, 0.022), i="in")
        c.plant(side, f + 8, off=(0, 0, 0), i="out")
        del sg
    lids(c, 0, up=0.0, low=0.0, shape=1)
    mouth(c, 0, shape=3, open_=0.35, width=0.3)
    mouth(c, 20, shape=3, open_=0.45, width=0.35)
    gaze(c, 0, 0.3, 0.2)
    fx(c, 0, blush=0.9, light=0.65, inner=0.2)
    fx(c, 20, blush=1.0, light=0.85, inner=0.3)
    geode(c, 0, bristle=0.25, flicker=0.0, mode=TWINKLE)
    geode(c, 20, bristle=0.35)
    return c


def _dangle(c, f, i="ease"):
    legs(c, f, out=8.0, kick=4.0, lift=-0.012, foot_up=-30.0, i=i)
    lids(c, f, up=0.15, low=0.0, shape=0, brow=12.0, i=i)
    mouth(c, f, shape=2, open_=0.12, width=-0.3, i=i)
    gaze(c, f, 0.0, -0.45, pupil=0.85, i=i)


def grabbed_kick():
    c = Clip("grabbed_kick", 30, False, 1, "P S",
             "Picked up: a start (eyes popping, the crystals bristling), then panic, eyes shut tight, arms flailing "
             "and legs running in the air, the crystals flickering; then it peeks down and goes still")
    rest_face(c)
    legs(c, 0, out=0.0, kick=0.0, foot_up=0.0)
    legs(c, 3, out=12.0, kick=8.0, lift=-0.012, foot_up=-22.0, i="snap")
    paddle(c, 3, 22, period=5.0, amp=38.0)
    _dangle(c, 30)
    arms(c, 0, raise_=0.0, hand=0.0)
    arms(c, 2, raise_=34.0, hand=24.0, i="snap")            # the start: mittens fly up
    flail(c, 4, 23, period=5.0, amp=32.0, base=34.0)
    arms(c, 24, raise_=30.0, hand=10.0)
    arms(c, 30, raise_=18.0, hand=8.0)
    body(c, 0, lean=0.0, tilt=0.0)
    osc(c, "cog", "rot", 1, 5.0, 5, f0=3, f1=23, env=decay(3, 26))
    body(c, 0, lean=0.0, tilt=0.0, turn=0.0, layer="osc")
    osc(c, "cog", "rot", 2, 3.0, 7, f0=3, f1=23, env=decay(3, 26), phase=0.9)
    lids(c, 0, up=0.0, low=0.0, shape=0, brow=0.0, i="const")
    lids(c, 1, up=0.0, low=0.0, shape=4, brow=12.0, i="const")   # eyes popping
    lids(c, 4, up=1.0, low=0.0, shape=2, brow=16.0, i="const")   # and squeezed shut
    lids(c, 22, up=0.0, shape=4, brow=14.0, i="const")
    mouth(c, 1, shape=1, open_=0.6, width=0.0, i="const")
    mouth(c, 4, shape=1, open_=0.95, width=0.0, i="const")
    mouth(c, 22, shape=2, open_=0.15, width=-0.3, i="const")
    gaze(c, 1, 0.0, 0.1, pupil=0.6, i="snap")
    gaze(c, 22, 0.0, -0.6, pupil=0.7, i="snap")
    fx(c, 0, blush=0.25, light=0.12)
    fx(c, 2, blush=0.35, light=0.8, i="snap")
    fx(c, 24, light=0.3)
    geode(c, 0, bristle=0.0, flicker=0.0, mode=CALM, i="const")
    geode(c, 1, bristle=0.9, flicker=0.4, mode=FLASH, i="snap")
    geode(c, 4, bristle=0.6, flicker=1.0, mode=FLICKER, i="const")
    geode(c, 22, bristle=0.3, flicker=0.4)
    geode(c, 30, bristle=0.2, flicker=0.25)
    rattle(c, 2, 20, amp=3.0, period=4)
    return c


def grabbed_dangle():
    c = Clip("grabbed_dangle", 60, True, 1, "P S",
             "Held up: dangling, worried, the little legs paddling slowly, the mittens clutched, a look down, "
             "the crystals flickering now and then")
    _dangle(c, 0)
    paddle(c, 0, 60, period=30.0, amp=14.0, loop=True)
    arm(c, "L", 0, raise_=18.0, hand=10.0, fwd=10.0, i="smooth")
    arm(c, "R", 0, raise_=14.0, hand=8.0, fwd=8.0, i="smooth")
    arm(c, "L", 30, raise_=12.0, hand=6.0, fwd=6.0, i="smooth")
    arm(c, "R", 30, raise_=20.0, hand=12.0, fwd=12.0, i="smooth")
    osc(c, "cog", "rot", 1, 2.0, 60)
    gaze(c, 0, 0.0, -0.45)
    gaze(c, 20, 0.35, -0.6, i="snap")
    gaze(c, 34, -0.3, -0.5, i="snap")
    gaze(c, 50, 0.0, -0.45)
    blink(c, 44, base=0.15)
    fx(c, 0, blush=0.5, light=0.3)
    fx(c, 30, light=0.45)
    geode(c, 0, bristle=0.2, flicker=0.25, mode=FLICKER)
    return c


def fall_tumble():
    c = Clip("fall_tumble", 20, True, 1, "S Q M",
             "Falling: arms and legs flung out, mouth an o, eyes wide, the crystals bristling and flickering; the "
             "runtime spins it")
    flail(c, 0, 20, period=10.0, amp=18.0, base=72.0, loop=True)
    legs(c, 0, out=30.0, kick=10.0, foot_up=-15.0)
    paddle(c, 0, 20, period=10.0, amp=14.0, loop=True)
    lids(c, 0, up=0.0, low=0.0, shape=4, brow=12.0)
    gaze(c, 0, 0.0, 0.0, pupil=0.6)
    mouth(c, 0, shape=1, open_=0.85, width=0.0)
    fx(c, 0, blush=0.4, light=0.7)
    geode(c, 0, bristle=0.8, flicker=0.8, mode=FLICKER)
    return c


def cling_wall_loop():
    c = Clip("cling_wall_loop", 60, True, 1, "S B",
             "Pressed flat to a wall on its left (+X), both arms gripping up the wall, the feet scrabbling, "
             "worried glances down")
    body(c, 0, x=0.006, tilt=4.0, turn=8.0, i="smooth")
    body(c, 30, x=0.006, tilt=3.0, turn=7.0, i="smooth")
    arm(c, "L", 0, raise_=70.0, hand=25.0, ls=1.25, i="smooth")
    arm(c, "L", 30, raise_=64.0, hand=18.0, ls=1.25, i="smooth")
    reach(c, "R", 0, 0.13, 0.34, out=0.05, bend=-30.0, i="smooth")      # the other mitten clutched to its cheek
    reach(c, "R", 30, 0.12, 0.35, out=0.05, bend=-36.0, i="smooth")
    leg(c, "L", 0, out=28.0, lift=0.02, foot_roll=40.0, i="smooth")
    leg(c, "L", 15, out=32.0, lift=0.03, foot_roll=45.0, i="smooth")
    leg(c, "L", 30, out=28.0, lift=0.02, foot_roll=40.0, i="smooth")
    leg(c, "L", 45, out=30.0, lift=0.035, foot_roll=48.0, i="smooth")
    leg(c, "R", 0, out=10.0, kick=6.0, foot_up=-20.0, i="smooth")
    leg(c, "R", 30, out=16.0, kick=12.0, foot_up=-26.0, i="smooth")
    lids(c, 0, up=0.15, low=0.0, shape=0, brow=14.0)
    mouth(c, 0, shape=2, open_=0.1, width=-0.4)
    gaze(c, 0, 0.3, -0.6, i="smooth")
    gaze(c, 20, 0.35, -0.65, i="smooth")
    gaze(c, 34, -0.2, 0.1, i="snap")
    gaze(c, 48, 0.3, -0.6, i="smooth")
    blink(c, 38, base=0.15)
    fx(c, 0, blush=0.4, light=0.3)
    geode(c, 0, bristle=0.25, flicker=0.3, mode=FLICKER)
    return c


def wall_hop_down():
    c = Clip("wall_hop_down", 24, False, 1, "S Q F",
             "Pushes off the wall, half a turn back to the user, drops and lands with a thud and a dust puff")
    rest_face(c)
    body(c, 0, x=0.006, tilt=4.0, turn=8.0)
    body(c, 4, x=0.012, tilt=8.0, turn=10.0)
    body(c, 9, x=0.0, tilt=-10.0, turn=-6.0, i="snap")
    body(c, 15, x=0.0, tilt=3.0, turn=0.0, i="in")
    body(c, 19, tilt=-1.5)
    body(c, 24, tilt=0.0)
    thud_track(c, [(0, 1.0, "ease"), (15, 1.0, "in"), (16, 0.975, "out"), (20, 1.0, "ease")])
    arm(c, "L", 0, raise_=70.0, hand=25.0, ls=1.25)
    arm(c, "R", 0, raise_=40.0, hand=10.0, ls=1.0)
    arms(c, 5, raise_=-10.0, hand=-6.0, ls=1.0, i="snap")
    arms(c, 11, raise_=70.0, hand=20.0, ls=1.15, i="snap")
    arms(c, 16, raise_=-16.0, hand=-12.0, ls=1.0, i="snap")
    arms(c, 22, raise_=0.0, hand=0.0, ls=1.0)
    legs(c, 0, out=0.0, foot_up=0.0)
    leg(c, "L", 0, out=28.0, lift=0.02, foot_roll=40.0)
    leg(c, "R", 0, out=10.0, kick=6.0, foot_up=-20.0)
    legs(c, 10, out=12.0, kick=4.0, foot_up=-20.0)
    legs(c, 15, out=0.0, kick=0.0, lift=0.0, foot_up=0.0, foot_roll=0.0, i="in")
    plant_both(c, 0, w=0.0, off=(0, 0, 0))
    plant_both(c, 14, w=0.0)
    plant_both(c, 15, w=1.0, i="in")
    lids(c, 0, up=0.15, brow=14.0)
    lids(c, 6, up=0.0, shape=4, brow=6.0, i="const")
    lids(c, 15, up=0.0, shape=2, i="const")
    lids(c, 18, up=0.1, shape=0, brow=0.0, i="const")
    mouth(c, 6, shape=1, open_=0.5, i="const")
    mouth(c, 18, shape=0, open_=0.0, width=0.1, i="const")
    rattle(c, 15, 9, amp=2.5)
    c.event("push_off", 5)
    c.event("land", 15)
    c.event("dust_puff", 15)
    limb_follow(c, 0.8)
    return c


# ---------------------------------------------------------------- hanging from the top edge by a mitten
# No stem to hook: it grips the edge with its left mitten, the arm stretched up, the stone tipped over under
# it (its left flank up) so its crystals stay under the edge, and the mitten is the highest point it has
# (the runtime raises it until that point is on the top edge: motion `hang_hook`).
HANG_TILT, HANG_LEAN = -38.0, -4.0
HANG_EDGE_CLEAR = 0.035          # the mitten's tip this far over the highest crystal point


def _hang_rot():
    return CA.world_rot_matrix((HANG_LEAN, HANG_TILT, 0.0))


def hang_world(p):
    """A cog-space rest point where the hang's tipped stone puts it."""
    centre = Vector((0.0, 0.0, S.ZC))
    return centre + _hang_rot() @ (Vector(p) - centre)


def hang_local(p):
    """The cog-space rest point the hang's tipped stone puts at world `p`."""
    centre = Vector((0.0, 0.0, S.ZC))
    return centre + _hang_rot().transposed() @ (Vector(p) - centre)


def hang_grip():
    """(root, mitten centre) of the gripping left arm, cog space: the root high on the left flank, just
    in front, the mitten straight over it, its tip HANG_EDGE_CLEAR over the highest crystal point."""
    a = math.radians(12.0)
    d = Vector((math.cos(a), -0.12, math.sin(a))).normalized()
    surface = Vector(S.shell_point(tuple(d)))
    root = surface + (Vector((0.0, 0.0, S.ZC)) - surface).normalized() * 0.018
    top = max(hang_world(S._add(g[1], g[2], g[5] + g[6])).z for g in S.CRYSTAL_GEOM)
    root_w = hang_world(root)
    tip_z = top + HANG_EDGE_CLEAR
    centre_w = Vector((root_w.x - 0.012, root_w.y, tip_z - S.HAND_R))
    return tuple(root), tuple(hang_local(centre_w))


def hang_pose(c, f, i="ease"):
    """Hung by its left mitten: the stone tipped, the left arm up to the edge, the right one dangling,
    the legs hanging straight down under the tipped stone."""
    root, grip = hang_grip()
    body(c, f, tilt=HANG_TILT, lean=HANG_LEAN, i=i)
    arm_to(c, "L", f, grip, root=root, bend=0.0, i=i)
    arm(c, "R", f, raise_=-10.0, fwd=14.0, hand=-12.0, i=i)
    leg(c, "L", f, out=HANG_TILT + 4.0, lift=-0.01, foot_up=-25.0, i=i)
    leg(c, "R", f, out=-HANG_TILT + 4.0, lift=-0.01, foot_up=-25.0, i=i)


def hang_top_loop():
    c = Clip("hang_top_loop", 60, True, 1, "S P",
             "Hanging from the top edge by one mitten: the stone tipped over under it, the arm stretched up, "
             "the other arm dangling and pawing, legs paddling, crystals folded in, a worried look up")
    hang_pose(c, 0)
    # the free arm paws the air, swinging out from the stone; the legs run in the air
    osc(c, "arm_R_01", "rot", 1, 9.0, 20.0, base=-6.0, layer="reach")
    osc(c, "arm_R_01", "rot", 0, 10.0, 30.0, phase=0.5, layer="reach")
    osc(c, "hand_R", "rot", 1, 18.0, 10.0, phase=0.8, layer="reach")
    paddle(c, 0, 60, period=15.0, amp=22.0, loop=True)
    gaze(c, 0, 0.25, 0.8)
    gaze(c, 30, 0.35, 0.7, i="smooth")
    lids(c, 0, up=0.1, low=0.0, shape=0, brow=14.0)
    mouth(c, 0, shape=2, open_=0.15, width=-0.1)
    blink(c, 40, base=0.1)
    fx(c, 0, blush=0.45, light=0.4)
    geode(c, 0, bristle=-0.4, flicker=0.35, mode=FLICKER)
    return c


def hang_snap_drop():
    c = Clip("hang_snap_drop", 30, False, 1, "S Q",
             "The mitten slips off the edge with a squeak: it drops, the stone righting itself, arms up, eyes "
             "wide, the crystals ringing")
    rest_face(c)
    hang_pose(c, 0)
    body(c, 3, tilt=HANG_TILT * 0.6, lean=4.0, i="snap")
    body(c, 14, tilt=4.0, lean=-2.0)
    body(c, 30, tilt=0.0, lean=0.0)
    arms_up(c, 4, raise_=114.0, hand=20.0, ls=1.4, up=0.11, i="snap")
    arms_up(c, 30, raise_=85.0, hand=12.0, ls=1.2, up=0.06)
    legs(c, 6, out=20.0, kick=8.0, lift=0.0, foot_up=-30.0, i="snap")
    legs(c, 30, out=14.0, kick=4.0, foot_up=-20.0)
    lids(c, 0, up=0.1, brow=14.0)
    lids(c, 2, up=0.0, shape=4, brow=10.0, i="const")
    gaze(c, 0, 0.25, 0.8)
    gaze(c, 2, 0.0, 0.5, pupil=0.6, i="snap")
    mouth(c, 2, shape=1, open_=0.8, i="const")
    fx(c, 0, light=0.4)
    fx(c, 2, light=1.0, i="snap")
    fx(c, 16, light=0.4)
    geode(c, 0, bristle=-0.4, flicker=0.35, mode=FLICKER, i="const")
    geode(c, 2, bristle=0.9, flicker=0.0, mode=FLASH, i="snap")
    geode(c, 14, bristle=0.5, mode=CALM, i="const")
    rattle(c, 2, 14, amp=4.0, period=3)
    c.event("snap", 1)
    return c


def chase_hoop_jump():
    c = Clip("chase_hoop_jump", 36, False, 1, "L S Q M",
             "A crouch and a heavy leap up at the pointer, both mittens clapping round it at the top, a thud "
             "landing (no hole: it catches the pointer between its hands)")
    stand(c)
    rest_face(c)
    body(c, 0, z=0.0, lean=0.0)
    body(c, 6, z=-0.034, lean=4.0, i="ease")            # a deep crouch: a stone needs a big push
    body(c, 8, z=0.0, lean=-3.0, i="snap")
    body(c, 14, lean=-5.0)
    body(c, 21, z=0.0, lean=4.0, i="in")
    body(c, 25, lean=-2.0)
    body(c, 30, lean=0.5)
    body(c, 36, lean=0.0)
    hop(c, 0, 0.0)
    jump(c, 7, 14, 21, 0.26)
    thud_track(c, [(0, 1.0, "ease"), (21, 1.0, "in"), (22, 0.97, "out"), (26, 1.0, "ease")])
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 7, w=1.0)
    plant_both(c, 8, w=0.0)
    plant_both(c, 20, w=0.0)
    plant_both(c, 21, w=1.0, i="in")
    legs(c, 0, out=0.0, kick=0.0, foot_up=0.0)
    legs(c, 8, out=0.0, kick=0.0, foot_up=0.0)
    legs(c, 10, out=6.0, kick=-6.0, foot_up=-30.0, i="snap")
    legs(c, 16, out=10.0, kick=8.0, foot_up=-15.0)
    legs(c, 21, out=0.0, kick=0.0, foot_up=0.0, i="in")
    arms(c, 0, raise_=0.0, hand=0.0, ls=1.0)
    arms(c, 6, raise_=-20.0, hand=-10.0, ls=1.0)
    arms_up(c, 10, raise_=105.0, hand=10.0, ls=1.35, i="snap")
    arms_up(c, 14, raise_=128.0, hand=-40.0, ls=1.5, up=0.11)   # the clap: mittens meet over its brow
    arms_up(c, 18, raise_=100.0, hand=-10.0, ls=1.3)
    arm(c, "L", 22, raise_=-18.0, hand=-12.0, slide=(0, 0, 0), ls=1.0, hls=1.0, i="snap")
    arm(c, "R", 22, raise_=-18.0, hand=-12.0, slide=(0, 0, 0), ls=1.0, hls=1.0, i="snap")
    arms(c, 30, raise_=0.0, hand=0.0, ls=1.0)
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 4, 0.0, 0.8, pupil=1.2, i="snap")
    gaze(c, 22, 0.0, 0.0)
    lids(c, 6, up=0.0, shape=0, brow=-8.0)
    lids(c, 14, shape=1, brow=0.0, i="const")
    lids(c, 22, shape=0, i="const")
    mouth(c, 6, shape=0, open_=0.0, width=-0.2)
    mouth(c, 10, shape=3, open_=0.6, width=0.3, i="const")
    mouth(c, 26, shape=0, open_=0.0, width=0.2, i="const")
    fx(c, 13, light=0.12)
    fx(c, 14, light=1.0, blush=0.6, i="snap")
    fx(c, 30, light=0.3, blush=0.4)
    geode(c, 13, bristle=0.0, mode=CALM, i="const")
    geode(c, 14, bristle=0.8, mode=FLASH, i="const")
    geode(c, 24, bristle=0.0, mode=CALM, i="const")
    rattle(c, 21, 10, amp=2.5)
    c.event("launch", 7)
    c.event("through_hoop", 14)
    c.event("land", 21)
    c.event("dust_puff", 21)
    c.event("film_formed", 30)
    c.event("branch", 36)
    limb_follow(c, 0.7)
    crystal_follow(c, 1.0)
    return c


def eat_berry():
    c = Clip("eat_berry", 84, False, 1, "L S M",
             "Takes a berry from the dish, a little toss into its mouth, three crunchy chews (a stone eats "
             "loudly), a swallow that lights the geode from inside, a tiny sparkle burp")
    stand(c)
    rest_face(c)
    # reach down to the dish by its left hand (socket_hand_L), pick, look at it, toss
    body(c, 0, lean=0.0, tilt=0.0, turn=0.0)
    body(c, 10, lean=6.0, tilt=6.0, turn=8.0)
    body(c, 18, lean=0.0, tilt=0.0, turn=4.0)
    body(c, 22, lean=-5.0, tilt=-2.0, turn=0.0, i="snap")
    body(c, 28, lean=2.0, tilt=0.0)
    arm(c, "L", 0, raise_=0.0, fwd=0.0, hand=0.0)
    arm(c, "L", 12, raise_=-24.0, fwd=30.0, hand=-20.0)
    arm(c, "L", 16, raise_=-22.0, fwd=34.0, hand=-30.0)
    reach(c, "L", 21, 0.085, 0.35, out=0.05, bend=-30.0)
    arm(c, "L", 24, raise_=60.0, fwd=20.0, hand=30.0, i="snap")
    arm(c, "L", 32, raise_=0.0, fwd=0.0, hand=0.0)
    arm(c, "R", 0, raise_=0.0)
    arm(c, "R", 20, raise_=10.0, hand=6.0)
    arm(c, "R", 32, raise_=0.0)
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 6, 0.45, -0.6, i="snap")
    gaze(c, 18, 0.25, -0.1)
    gaze(c, 23, 0.0, 0.5, i="snap")
    gaze(c, 28, 0.0, 0.0)
    mouth(c, 0, shape=0, open_=0.0)
    mouth(c, 20, shape=1, open_=0.6, i="const")
    mouth(c, 28, shape=0, open_=0.0, width=-0.1, i="const")
    lids(c, 0, up=0.0)
    lids(c, 28, up=0.0, shape=1, i="const")
    # three crunchy chews: the stone jolts on each bite, the crystals ring
    for k, f in enumerate((32, 40, 48)):
        mouth(c, f, shape=1, open_=0.35, i="const")
        mouth(c, f + 3, shape=6, open_=0.0, width=-0.1, i="const")
        body(c, f + 3, z=0.0, layer="chew")
        body(c, f + 4, z=-0.004, i="snap", layer="chew")
        body(c, f + 7, z=0.0, layer="chew")
    body(c, 0, z=0.0, layer="chew")
    rattle(c, 35, 18, amp=1.5)
    # the swallow: a gulp down, the bowl lights from inside, the crystals flash
    lids(c, 54, shape=0, up=0.1, i="const")
    mouth(c, 54, shape=7, open_=0.0, i="const")
    body(c, 54, lean=0.0, z=0.0, layer="gulp")
    body(c, 57, lean=2.0, z=-0.005, layer="gulp")
    body(c, 63, lean=-3.0, z=0.003, layer="gulp")
    body(c, 70, lean=0.0, z=0.0, layer="gulp")
    body(c, 0, lean=0.0, z=0.0, layer="gulp")
    fx(c, 0, light=0.12, inner=0.0)
    fx(c, 56, inner=0.0)
    fx(c, 62, inner=1.0, light=0.9, i="snap")
    fx(c, 76, inner=0.2, light=0.35)
    fx(c, 84, inner=0.0, light=0.2)
    geode(c, 61, mode=CALM, bristle=0.0, i="const")
    geode(c, 62, mode=FLASH, bristle=0.5, i="snap")
    geode(c, 72, mode=TWINKLE, bristle=0.1, i="const")
    # the burp: a hop of surprise, eyes wide, a sparkle out of the mouth, then a sheepish blush
    mouth(c, 72, shape=1, open_=0.5, i="const")
    lids(c, 72, shape=4, up=0.0, i="const")
    mouth(c, 77, shape=0, open_=0.0, width=0.2, i="const")
    lids(c, 77, shape=1, i="const")
    lids(c, 84, shape=1)
    fx(c, 0, blush=0.25)
    fx(c, 74, blush=0.25)
    fx(c, 80, blush=0.8)
    c.event("berry_grab", 16)
    c.event("berry_toss", 23)
    c.event("berry_in_mouth", 27)
    c.event("swallow", 56)
    c.event("film_flash", 62)
    c.event("crystal_flash", 62)
    c.event("burp_bubble", 73)
    limb_follow(c, 0.6)
    crystal_follow(c)
    return c


def play_marble():
    c = Clip("play_marble", 120, False, 2, "L S M",
             "Bats the marble, catches it, sets it on its crystals and balances it there with tiny steps, tips "
             "it off with a giggle and goes after it")
    stand(c)
    rest_face(c)
    # the bat
    body(c, 0, lean=0.0, tilt=0.0, turn=0.0)
    body(c, 8, tilt=-5.0, turn=-6.0)
    body(c, 13, tilt=7.0, turn=10.0, i="snap")
    body(c, 20, tilt=0.0, turn=4.0)
    arm(c, "L", 0, raise_=0.0, fwd=0.0, hand=0.0)
    arm(c, "L", 8, raise_=-10.0, fwd=-20.0, hand=-10.0)
    arm(c, "L", 13, raise_=10.0, fwd=40.0, hand=30.0, i="snap")
    # the catch (through_hole): both mittens together in front
    reach(c, "L", 22, 0.10, 0.29, out=0.06, bend=-25.0)
    reach(c, "R", 22, 0.10, 0.29, out=0.06, bend=-25.0)
    arm(c, "R", 0, raise_=0.0, fwd=0.0, hand=0.0)
    arm(c, "R", 12, raise_=6.0, fwd=0.0, hand=0.0)
    # up onto the crystals (on_loop): arms high, the marble on top
    arms_up(c, 40, raise_=125.0, hand=-40.0, ls=1.5, up=0.11)
    arms_up(c, 50, raise_=100.0, hand=-10.0, ls=1.3)
    # balance: tiny shuffles, the stone tilting under it, arms out like a tightrope walker
    arms_up(c, 56, raise_=60.0, hand=10.0, ls=1.0, up=0.0)
    for f, ry in ((50, 0.0), (56, 4.0), (62, -5.0), (68, 3.0), (74, -6.0)):
        body(c, f, tilt=ry, turn=0.0, i="smooth")
    arm(c, "L", 62, raise_=75.0, hand=20.0)
    arm(c, "R", 62, raise_=40.0, hand=0.0)
    arm(c, "L", 68, raise_=40.0, hand=0.0)
    arm(c, "R", 68, raise_=75.0, hand=20.0)
    # the drop: a tilt lets it roll off, a giggle
    body(c, 76, tilt=12.0, i="snap")
    body(c, 86, tilt=-2.0)
    body(c, 94, tilt=0.0)
    arms(c, 76, raise_=20.0, hand=10.0, ls=1.0)
    arms(c, 86, raise_=0.0, hand=0.0)
    gaze(c, 0, 0.5, -0.4)
    gaze(c, 14, 0.8, -0.2, i="snap")
    gaze(c, 22, 0.0, -0.3)
    gaze(c, 40, 0.0, 0.85)
    gaze(c, 56, 0.1, 0.8)
    gaze(c, 76, 0.7, -0.4, i="snap")
    gaze(c, 104, 0.85, -0.2)
    lids(c, 0, up=0.0)
    lids(c, 80, shape=1, i="const")
    lids(c, 96, shape=0, i="const")
    mouth(c, 0, shape=0, open_=0.0, width=0.2)
    mouth(c, 13, shape=3, open_=0.4, i="const")
    mouth(c, 24, shape=0, open_=0.0, width=0.3, i="const")
    mouth(c, 56, shape=7, open_=0.0, i="const")
    mouth(c, 80, shape=3, open_=0.55, width=0.3, i="const")
    mouth(c, 96, shape=0, open_=0.0, width=0.3, i="const")
    fx(c, 0, light=0.12, blush=0.25)
    fx(c, 50, light=0.5)
    fx(c, 80, light=0.7, blush=0.5)
    fx(c, 110, light=0.2, blush=0.3)
    geode(c, 0, mode=CALM, i="const")
    geode(c, 50, mode=TWINKLE, i="const")
    geode(c, 96, mode=CALM, i="const")
    # the chase: turns toward it, starts to trot
    body(c, 100, turn=4.0)
    body(c, 106, turn=14.0, lean=4.0, i="snap")
    body(c, 120, turn=16.0, lean=5.0)
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 104, w=1.0)
    c.plant("L", 108, off=(0.0, -0.02, 0.03), i="in")
    c.plant("L", 112, off=(0.0, -0.02, 0.0), i="out")
    c.plant("R", 112, off=(0.0, 0.0, 0.0))
    c.plant("R", 116, off=(0.0, -0.02, 0.03), i="in")
    c.plant("R", 120, off=(0.0, -0.02, 0.0), i="out")
    c.event("bat", 13)
    c.event("through_hole", 24)
    c.event("on_loop", 50)
    c.event("drop", 76)
    c.event("chase", 106)
    limb_follow(c, 0.7)
    crystal_follow(c)
    return c


def suds_hiccup():
    c = Clip("suds_hiccup", 48, False, 1, "S Q",
             "Two small hiccups jolt the stone (the crystals clink), a big one drops a clump of foam")
    stand(c)
    rest_face(c)
    for f, size in ((7, 0.5), (18, 0.7), (31, 1.0)):
        body(c, f, z=0.0, lean=0.0, layer="hic")
        body(c, f + 1, z=0.014 * size, lean=-4.0 * size, i="snap", layer="hic")
        body(c, f + 4, z=0.0, lean=1.5 * size, i="in", layer="hic")
        body(c, f + 9, z=0.0, lean=0.0, layer="hic")
        lids(c, f + 1, shape=4, up=0.0, i="const")
        lids(c, f + 5, shape=0, i="const")
        mouth(c, f + 1, shape=1, open_=0.45 * size, i="const")
        mouth(c, f + 6, shape=0, open_=0.0, i="const")
        rattle(c, f + 1, 6, amp=2.5 * size, layer="rattle%d" % f)
        fx(c, f, light=0.12)
        fx(c, f + 1, light=0.7 * size, i="snap")
        fx(c, f + 7, light=0.12)
    body(c, 0, z=0.0, lean=0.0, layer="hic")
    # the big one: leans forward, mouth open, the foam drops
    body(c, 0, lean=0.0)
    body(c, 30, lean=0.0)
    body(c, 33, lean=7.0, i="snap")
    body(c, 42, lean=-1.0)
    body(c, 48, lean=0.0)
    mouth(c, 32, shape=3, open_=0.7, i="const")
    mouth(c, 38, shape=2, open_=0.1, width=-0.2, i="const")
    lids(c, 38, up=0.25, brow=8.0, i="const")
    gaze(c, 36, 0.4, -0.6)
    fx(c, 40, blush=0.6)
    arms(c, 0, raise_=0.0)
    arms(c, 8, raise_=8.0, i="snap")
    arms(c, 14, raise_=0.0)
    arms(c, 32, raise_=14.0, i="snap")
    arms(c, 42, raise_=0.0)
    c.event("hiccup_1", 7)
    c.event("hiccup_2", 18)
    c.event("foam_drop", 33)
    limb_follow(c, 0.8)
    return c


def think_loop():
    c = Clip("think_loop", 90, True, 1, "S B M",
             "Thinking: a mitten at its chin, eyes up and aside, a slow sway, the crystals chasing a light round "
             "and round (a loading ring)")
    stand(c)
    reach(c, "L", 0, 0.085, 0.335, out=0.05, bend=-35.0, i="smooth")
    reach(c, "L", 45, 0.085, 0.34, out=0.05, bend=-40.0, i="smooth")
    arm(c, "R", 0, raise_=-4.0, hand=0.0)
    for f, ry, rz in ((0, -3.0, -4.0), (45, -1.0, -2.0)):
        body(c, f, tilt=ry, turn=rz, i="smooth")
    gaze(c, 0, -0.35, 0.65, i="smooth")
    gaze(c, 45, -0.15, 0.7, i="smooth")
    lids(c, 0, up=0.15, low=0.05, brow=-4.0)
    blink(c, 60, base=0.15)
    mouth(c, 0, shape=7, open_=0.0, width=0.0)
    for k in range(2):   # one turn of the light round the crystals every 1.5 s
        fx(c, 45 * k, light=1.0, i="linear")
        fx(c, 45 * k + 44, light=1.0 + 44.0 / 45.0, i="const")
    fx(c, 0, blush=0.25, inner=0.0)
    geode(c, 0, bristle=0.1, flicker=0.0, mode=TWINKLE)
    return c


def proud_bubble():
    c = Clip("proud_bubble", 54, False, 1, "S Q M",
             "Done! The crystals light up all at once, a tiny happy hop with its arms up, a thud and a puff of "
             "dust; then chin up, mittens on its hips, the crystals twinkling, a sparkle rising off them, a proud "
             "little nod")
    stand(c)
    rest_face(c)
    body(c, 0, lean=0.0, z=0.0, tilt=0.0)
    body(c, 5, lean=3.0, z=-0.026)
    body(c, 7, lean=-3.0, z=0.0, i="snap")
    body(c, 15, lean=2.0, z=0.0, i="in")
    body(c, 17, lean=-1.0, z=-0.008, i="out")
    body(c, 22, lean=-7.0, z=0.006)
    body(c, 42, lean=-6.0, z=0.006)
    body(c, 54, lean=0.0, z=0.0)
    jump(c, 6, 10, 15, 0.07)
    thud_track(c, [(0, 1.0, "ease"), (15, 1.0, "in"), (16, 0.975, "out"), (20, 1.0, "ease")])
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 6, w=1.0)
    plant_both(c, 7, w=0.0)
    plant_both(c, 14, w=0.0)
    plant_both(c, 15, w=1.0, i="in")
    legs(c, 0, foot_up=0.0, kick=0.0)
    legs(c, 7, foot_up=0.0, kick=0.0)
    legs(c, 9, foot_up=-30.0, kick=6.0, i="snap")
    legs(c, 15, foot_up=0.0, kick=0.0, i="in")
    for f in (44, 49):
        body(c, f, lean=0.0, layer="nod")
        body(c, f + 2, lean=6.0, layer="nod")
    body(c, 0, lean=0.0, layer="nod")
    body(c, 54, lean=0.0, layer="nod")
    arms(c, 0, raise_=0.0, hand=0.0)
    arms(c, 5, raise_=-16.0, hand=-8.0)
    arms_up(c, 8, raise_=104.0, hand=20.0, ls=1.35, up=0.09, i="snap")
    arm(c, "L", 16, raise_=-10.0, hand=-8.0, slide=(0, 0, 0), ls=1.0, hls=1.0, i="snap")
    arm(c, "R", 16, raise_=-10.0, hand=-8.0, slide=(0, 0, 0), ls=1.0, hls=1.0, i="snap")
    for side in ("L", "R"):
        arm(c, side, 22, raise_=-24.0, hand=-45.0, fwd=-8.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
        arm(c, side, 44, raise_=-22.0, hand=-40.0, fwd=-8.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arms(c, 52, raise_=0.0, hand=0.0, fwd=0.0)
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 22, 0.15, 0.25)
    gaze(c, 44, 0.0, 0.0)
    lids(c, 4, up=0.0, low=0.3, shape=1, i="const")
    lids(c, 22, up=0.3, low=0.0, shape=0, brow=-6.0, i="const")
    lids(c, 34, shape=1, up=0.0, brow=0.0, i="const")
    lids(c, 50, shape=0, up=0.0, i="const")
    mouth(c, 4, shape=3, open_=0.6, width=0.35, i="const")
    mouth(c, 22, shape=0, open_=0.0, width=0.6, i="const")
    mouth(c, 50, width=0.2)
    fx(c, 0, light=0.12)
    fx(c, 3, light=1.0, blush=0.5, i="snap")
    fx(c, 20, light=0.7)
    fx(c, 40, light=0.55, blush=0.5)
    fx(c, 54, light=0.2, blush=0.35)
    geode(c, 2, bristle=0.0, mode=CALM, i="const")
    geode(c, 3, bristle=0.8, mode=FLASH, i="snap")
    geode(c, 15, bristle=0.4)
    geode(c, 16, bristle=0.0, mode=TWINKLE, i="snap")
    geode(c, 30, bristle=0.4)
    geode(c, 54, bristle=0.0, mode=CALM, i="const")
    rattle(c, 15, 10, amp=3.0)
    c.event("crystal_flash", 3)
    c.event("jump", 6)
    c.event("land", 15)
    c.event("dust_puff", 15)
    c.event("bubble_grow", 19)
    c.event("sparkle", 20)
    c.event("proud_bubble_spawn", 31)
    limb_follow(c, 0.7)
    return c


def sad_droop():
    c = Clip("sad_droop", 45, False, 1, "S B M",
             "Slumps: the stone tips forward and sinks, the arms hang, eyes wet, a frown, the crystals fold and "
             "go dim (holds its last frame)", hold_last=True)
    stand(c)
    rest_face(c)
    body(c, 0, lean=0.0, z=0.0, tilt=0.0)
    body(c, 4, lean=-1.5, z=0.003)
    body(c, 24, lean=8.0, z=-0.016, tilt=-2.0, i="ease")
    body(c, 44, lean=9.0, z=-0.018, tilt=-2.5)
    arms(c, 0, raise_=0.0, hand=0.0)
    arms(c, 24, raise_=-22.0, hand=-10.0)
    arms(c, 44, raise_=-24.0, hand=-12.0)
    gaze(c, 10, 0.1, -0.5, wet=0.0)
    gaze(c, 30, 0.1, -0.55, wet=1.0)
    gaze(c, 44, 0.1, -0.55, wet=1.0)
    lids(c, 8, up=0.25, low=0.0, brow=14.0)
    lids(c, 44, up=0.35, low=0.1, brow=16.0)
    mouth(c, 8, shape=0, open_=0.0, width=-0.6)
    mouth(c, 44, width=-0.7)
    fx(c, 0, light=0.12)
    fx(c, 30, light=0.03, blush=0.15)
    geode(c, 6, bristle=0.0, mode=CALM, i="const")
    geode(c, 8, mode=DIM, i="const")
    geode(c, 30, bristle=-0.8)
    geode(c, 44, bristle=-0.85)
    c.event("drip", 40)
    return c


def nudge_knock():
    c = Clip("nudge_knock", 30, False, 1, "L S R",
             "A hop toward you, two knocks on the glass with its mitten, the crystals twinkling: something waits")
    stand(c)
    rest_face(c)
    body(c, 0, z=0.0, lean=0.0)
    body(c, 4, z=-0.016, lean=-2.0)
    body(c, 8, z=0.0, lean=6.0, i="snap")
    body(c, 12, lean=4.0)
    body(c, 26, lean=4.0)
    body(c, 30, lean=0.0)
    hop(c, 0, 0.0)
    jump(c, 5, 8, 11, 0.04)
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 5, w=1.0, off=(0, 0, 0))
    plant_both(c, 6, w=0.0, off=(0, 0, 0))
    plant_both(c, 10, w=0.0, off=(0, -0.03, 0))
    plant_both(c, 11, w=1.0, off=(0, -0.03, 0), i="in")
    legs(c, 0, foot_up=0.0)
    legs(c, 6, foot_up=0.0)
    legs(c, 8, foot_up=-20.0)
    legs(c, 11, foot_up=0.0, i="in")
    arm(c, "R", 0, raise_=0.0)
    arm(c, "R", 14, raise_=6.0)
    arm(c, "L", 0, raise_=0.0, fwd=0.0, hand=0.0)
    arm(c, "L", 10, raise_=40.0, fwd=60.0, hand=20.0)
    for f in (15, 19):
        arm(c, "L", f - 2, raise_=48.0, fwd=50.0, hand=36.0, i="ease")
        arm(c, "L", f, raise_=40.0, fwd=72.0, hand=0.0, i="snap")
    arm(c, "L", 22, raise_=44.0, fwd=60.0, hand=20.0)
    arm(c, "L", 30, raise_=0.0, fwd=0.0, hand=0.0)
    gaze(c, 0, 0.0, 0.2, pupil=1.1)
    lids(c, 12, up=0.0, shape=0, brow=4.0)
    mouth(c, 8, shape=0, open_=0.0, width=0.3)
    fx(c, 12, light=0.6)
    fx(c, 30, light=0.3)
    geode(c, 12, mode=TWINKLE, i="const")
    c.event("knock_1", 15)
    c.event("knock_2", 19)
    limb_follow(c, 0.6)
    return c


def surprised_pop():
    c = Clip("surprised_pop", 24, False, 1, "S Q M",
             "A start: a jump on the spot, eyes wide, mouth an o, the crystals bristling open, and a thud down")
    stand(c)
    rest_face(c)
    hop(c, 0, 0.0)
    jump(c, 2, 7, 12, 0.06)
    body(c, 0, lean=0.0)
    body(c, 3, lean=-6.0, i="snap")
    body(c, 12, lean=3.0, i="in")
    body(c, 17, lean=-1.0)
    body(c, 24, lean=0.0)
    thud_track(c, [(0, 1.0, "ease"), (12, 1.0, "in"), (13, 0.98, "out"), (16, 1.0, "ease")])
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 2, w=1.0)
    plant_both(c, 3, w=0.0)
    plant_both(c, 11, w=0.0)
    plant_both(c, 12, w=1.0, i="in")
    legs(c, 0, out=0.0, foot_up=0.0)
    legs(c, 3, out=0.0, foot_up=0.0)
    legs(c, 5, out=10.0, foot_up=-25.0, i="snap")
    legs(c, 12, out=0.0, foot_up=0.0, i="in")
    arms(c, 0, raise_=0.0, hand=0.0)
    arms_up(c, 3, raise_=88.0, hand=30.0, ls=1.2, up=0.06, i="snap")
    arm(c, "L", 14, raise_=40.0, hand=10.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arm(c, "R", 14, raise_=40.0, hand=10.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arms(c, 24, raise_=8.0, hand=2.0)
    lids(c, 2, shape=4, up=0.0, low=0.0, brow=8.0, i="const")
    lids(c, 18, shape=0, up=0.0, brow=4.0, i="const")
    gaze(c, 2, 0.0, 0.1, pupil=0.6, i="snap")
    gaze(c, 20, 0.0, 0.0, pupil=1.0)
    mouth(c, 2, shape=1, open_=0.85, i="const")
    mouth(c, 18, shape=1, open_=0.3, i="const")
    fx(c, 2, light=0.9, i="snap")
    fx(c, 20, light=0.3)
    geode(c, 0, bristle=0.0, mode=CALM, i="const")
    geode(c, 3, bristle=1.0, mode=FLASH, i="snap")
    geode(c, 14, bristle=0.5, mode=CALM, i="const")
    geode(c, 24, bristle=0.2)
    rattle(c, 12, 8, amp=2.0)
    c.event("film_pop", 2)
    c.event("jump", 3)
    c.event("land", 12)
    c.event("dust_puff", 12)
    limb_follow(c, 0.6)
    return c


def _sit_quiet(c, f, i="ease"):
    sit(c, f, lean=3.0, i=i)


def quiet_call_loop():
    c = Clip("quiet_call_loop", 120, True, 2, "L B",
             "Sits still during a call, a mitten over its mouth, the crystals dimmed, a slow breath")
    _sit_quiet(c, 0)
    reach(c, "L", 0, 0.07, 0.37, out=0.045, bend=-30.0)
    arm(c, "R", 0, raise_=-6.0, hand=-4.0)
    body(c, 0, z=0.0, layer="br")
    body(c, 55, z=0.0025, layer="br")
    body(c, 120, z=0.0, layer="br")
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 40, 0.25, 0.05, i="smooth")
    gaze(c, 80, -0.1, 0.0, i="smooth")
    lids(c, 0, up=0.2, low=0.0, shape=0)
    blink(c, 64, base=0.2)
    mouth(c, 0, shape=6, open_=0.0, width=-0.3)
    fx(c, 0, blush=0.25, light=0.08, inner=0.0)
    geode(c, 0, bristle=-0.3, flicker=0.0, mode=DIM)
    return c


def focus_loop():
    c = Clip("focus_loop", 180, True, 1, "B",
             "Sits calm and still while a Focus is on: half lids, 6 s breaths, the crystals breathing slowly")
    sit(c, 0, lean=2.0)
    arms(c, 0, raise_=-8.0, hand=-6.0)
    for f0 in (0, 90):
        body(c, f0, z=0.0, layer="br")
        body(c, f0 + 40, z=0.003, layer="br")
        fx(c, f0, light=0.12)
        fx(c, f0 + 42, light=0.32)
    body(c, 180, z=0.0, layer="br")
    lids(c, 0, up=0.45, low=0.1, shape=0)
    gaze(c, 0, 0.0, -0.1)
    mouth(c, 0, shape=0, open_=0.0, width=-0.1)
    fx(c, 0, blush=0.2, inner=0.0)
    geode(c, 0, bristle=-0.15, flicker=0.0, mode=BREATHE)
    return c


def recolor_wash():
    c = Clip("recolor_wash", 48, False, 2, "S M",
             "A new colour: the crystals flash, a shiver runs through the stone as the colour washes over it, a "
             "pleased look at itself")
    stand(c)
    rest_face(c)
    body(c, 0, lean=0.0)
    body(c, 10, lean=3.0, z=-0.006)
    body(c, 15, lean=-4.0, z=0.004, i="snap")
    body(c, 22, lean=0.0, z=0.0)
    osc(c, "cog", "rot", 2, 5.0, 4, f0=22, f1=34, env=decay(22, 12))
    body(c, 48, lean=0.0)
    arms(c, 0, raise_=0.0)
    arms(c, 14, raise_=40.0, hand=20.0, i="snap")
    arms(c, 30, raise_=10.0, hand=4.0)
    arms(c, 48, raise_=0.0)
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 34, 0.3, -0.5)
    gaze(c, 44, 0.0, 0.0)
    lids(c, 14, shape=2, i="const")
    lids(c, 20, shape=0, up=0.0, i="const")
    lids(c, 36, shape=1, i="const")
    lids(c, 46, shape=0, i="const")
    mouth(c, 14, shape=1, open_=0.3, i="const")
    mouth(c, 22, shape=3, open_=0.4, width=0.3, i="const")
    mouth(c, 42, shape=0, open_=0.0, width=0.3, i="const")
    fx(c, 13, light=0.1)
    fx(c, 15, light=1.0, i="snap")
    fx(c, 34, light=0.3, blush=0.5)
    geode(c, 13, bristle=0.0, mode=CALM, i="const")
    geode(c, 15, bristle=0.9, mode=FLASH, i="snap")
    geode(c, 30, bristle=0.0, mode=CALM, i="const")
    rattle(c, 22, 12, amp=2.5)
    c.event("film_pop", 14)
    c.event("crystal_flash", 15)
    c.event("wipe_start", 15)
    c.event("shake", 22)
    limb_follow(c, 0.7)
    return c


CORE = [idle_breathe, idle_lookaround, walk_waddle, roll_loop, dizzy, sleep_enter, sleep_loop, sleepy_yawn,
        pet_loop, grabbed_kick, grabbed_dangle, fall_tumble, land_bounce, cling_wall_loop, wall_hop_down,
        hang_top_loop, hang_snap_drop, chase_hoop_jump, eat_berry, play_marble, suds_hiccup, think_loop,
        proud_bubble, sad_droop, nudge_knock, surprised_pop, dance_loop, quiet_call_loop, focus_loop,
        recolor_wash]
