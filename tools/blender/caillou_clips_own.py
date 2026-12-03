"""The clips only Caillou has: its roll in and out, the stumble, the heavy landing, the shy play with the
pointer (peek, hide, dare a touch), the blush, the glow, the bristle, the panic, the dust-off, a toss in its
sleep and its rare idle scenes (polishing a crystal, tipping over backwards)."""

import math

from caillou_clips import (BREATHE, CALM, DIM, FLASH, FLICKER, TWINKLE, arm, arms, arms_up, blink,  # noqa: F401
                           body, cover_eyes, crystal_follow, crystals, decay, flail, fx, gaze, geode, hop, jump, leg,
                           legs, lids, limb_follow, mouth, osc, own_clip, paddle, plant_both, rattle, reach, arm_rest,
                           rest_face, rest_pose, rock, sit, sit_z, stand, thud, thud_track, tiptoe, tuck)
from caillou_clips_core import _sleeping


def _roll_pose(c, f, i="ease"):
    tuck(c, f, 1.0, i=i)
    geode(c, f, bristle=-1.0, flicker=0.0, mode=CALM, i=i)
    lids(c, f, up=0.0, low=0.0, shape=2, brow=6.0, i=i)
    mouth(c, f, shape=2, open_=0.1, width=-0.2, i=i)
    gaze(c, f, 0.0, 0.0, i=i)
    fx(c, f, blush=0.4, light=0.25, inner=0.0, i=i)


def roll_start():
    c = own_clip("roll_start", 14, False, 1, "S",
                 "In a hurry: a crouch, a lean into the way it goes, and in two blinks the limbs pull in, the crystals "
                 "fold and the eyes shut: a pebble ready to roll (ends in roll_loop's pose)")
    rest_face(c)
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 4, w=1.0)
    plant_both(c, 7, w=0.0)
    body(c, 0, z=0.0, tilt=0.0, lean=0.0)
    body(c, 4, z=-0.022, tilt=-4.0, lean=3.0)          # anticipation: back a little
    body(c, 8, z=0.004, tilt=6.0, lean=0.0, i="snap")   # tips into the roll
    # the legs gone, the shell drops onto the floor (where roll_loop has it, lowered by the runtime)
    body(c, 11, z=sit_z(0.0, 12.0), tilt=12.0, lean=0.0, x=0.0045 * 12.0, i="in")
    body(c, 14, z=sit_z(0.0, 0.0), tilt=0.0, lean=0.0, x=0.0)
    tuck(c, 0, 0.0)
    tuck(c, 5, 0.0)
    tuck(c, 11, 1.0, i="snap")
    _roll_pose(c, 14)
    arms(c, 0, raise_=0.0, hand=0.0)
    arms(c, 4, raise_=-20.0, hand=-10.0)
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 2, 0.7, -0.1, i="snap")
    lids(c, 2, up=0.0, low=0.0, shape=0, brow=-10.0, i="const")
    lids(c, 8, shape=2, brow=6.0, i="const")
    mouth(c, 2, shape=6, open_=0.0, width=-0.1, i="const")
    mouth(c, 8, shape=2, open_=0.1, width=-0.2, i="const")
    geode(c, 5, bristle=0.0)
    geode(c, 11, bristle=-1.0, i="snap")
    c.event("push_off", 7)
    return c


def roll_stop():
    c = own_clip("roll_stop", 24, False, 1, "S Q F",
                 "Out of a roll: the limbs pop out, it lands on its feet with a clunk and a puff of dust, rocks to "
                 "and fro, blinks the dizziness away, the crystals spring back up")
    rest_pose(c, 0)
    _roll_pose(c, 0)
    body(c, 0, z=0.012, tilt=8.0)
    body(c, 5, z=0.0, tilt=-4.0, i="in")
    thud_track(c, [(0, 1.0, "ease"), (5, 1.0, "in"), (6, 0.975, "out"), (10, 1.0, "ease")])
    rock(c, 6, 6.0, 9, 3, comp=1, layer="rock")
    body(c, 10, tilt=0.0)
    tuck(c, 2, 1.0)
    tuck(c, 6, 0.0, i="snap")
    plant_both(c, 0, w=0.0, off=(0, 0, 0))
    plant_both(c, 4, w=0.0)
    plant_both(c, 5, w=1.0, i="in")
    arms(c, 7, raise_=50.0, hand=20.0, i="snap")
    arms(c, 14, raise_=-8.0, hand=-6.0)
    arms(c, 22, raise_=0.0, hand=0.0)
    lids(c, 5, up=0.0, shape=3, brow=0.0, i="const")
    lids(c, 14, up=0.4, shape=0, brow=6.0, i="const")
    lids(c, 17, up=1.0, i="in")
    lids(c, 20, up=0.05, brow=0.0)
    mouth(c, 6, shape=2, open_=0.15, width=-0.1, i="const")
    mouth(c, 18, shape=0, open_=0.0, width=0.1, i="const")
    geode(c, 4, bristle=-1.0)
    geode(c, 9, bristle=0.3, i="snap")
    geode(c, 18, bristle=0.0)
    fx(c, 24, blush=0.3, light=0.12)
    rattle(c, 6, 10, amp=3.0)
    c.event("clunk", 5)
    c.event("dust_puff", 5)
    limb_follow(c, 0.8)
    return c


def stumble_catch():
    c = own_clip("stumble_catch", 40, False, 1, "S B F",
                 "Mid-walk a toe catches: the heavy stone lurches forward, arms windmilling, one quick foot shoots out "
                 "and saves it; a wobble back, a relieved puff, on it goes")
    stand(c)
    rest_face(c)
    body(c, 0, lean=3.0, tilt=0.0, z=0.0)
    body(c, 4, lean=-1.0, tilt=0.0)
    body(c, 9, lean=17.0, tilt=5.0, z=-0.010, i="in")
    body(c, 13, lean=20.0, tilt=3.0, z=-0.014)
    body(c, 17, lean=6.0, tilt=-3.0, z=-0.004)
    body(c, 22, lean=-5.0, tilt=1.0, z=0.0)
    body(c, 28, lean=2.0, tilt=0.0)
    body(c, 34, lean=-0.5)
    body(c, 40, lean=3.0)
    c.plant("L", 0, w=1.0, off=(0, 0, 0))
    c.plant("R", 0, w=1.0, off=(0, 0, 0))
    c.plant("R", 4, off=(0, 0, 0))
    c.plant("R", 7, off=(0, 0.015, 0.02), i="out")         # snags
    c.plant("R", 11, off=(0.02, -0.06, 0.04))
    c.plant("R", 14, off=(0.02, -0.09, 0.0), i="in")       # the save
    c.plant("R", 26, off=(0.02, -0.09, 0.0))
    c.plant("R", 31, off=(0.01, -0.04, 0.03), i="out")
    c.plant("R", 35, off=(0, 0, 0), i="in")
    c.k("foot_R", 0, rot=(0, 0, 0)).k("foot_R", 4, rot=(0, 0, 0)).k("foot_R", 7, rot=(-30, 0, 0))
    c.k("foot_R", 14, rot=(0, 0, 0), i="in")
    c.k("foot_R", 20, rot=(0, 0, 0))
    arms(c, 0, raise_=0.0, hand=0.0)
    flail(c, 8, 22, period=5.0, amp=42.0, base=62.0)
    arms(c, 24, raise_=8.0, hand=4.0)
    arms(c, 34, raise_=0.0, hand=0.0)
    gaze(c, 6, 0.0, -0.75, pupil=0.7, i="snap")
    gaze(c, 22, 0.0, -0.2, pupil=1.0)
    gaze(c, 34, 0.25, 0.0)
    lids(c, 6, shape=4, up=0.0, brow=12.0, i="const")
    lids(c, 22, shape=0, up=0.35, brow=8.0, i="const")
    lids(c, 26, up=1.0, shape=2, i="const")
    lids(c, 32, up=0.05, shape=0, brow=0.0, i="const")
    mouth(c, 6, shape=1, open_=0.7, i="const")
    mouth(c, 22, shape=1, open_=0.25, width=-0.3, i="const")    # the relieved puff
    mouth(c, 30, shape=0, open_=0.0, width=0.1, i="const")
    fx(c, 6, light=0.12, blush=0.25)
    fx(c, 8, light=0.6, i="snap")
    fx(c, 24, light=0.15, blush=0.6)
    geode(c, 7, flicker=0.0, mode=CALM, i="const")
    geode(c, 8, flicker=0.9, mode=FLICKER, bristle=0.4, i="const")
    geode(c, 22, flicker=0.0, mode=CALM, bristle=0.0, i="const")
    rattle(c, 14, 10, amp=3.0)
    c.event("clunk", 14)
    c.event("dust_puff", 14)
    limb_follow(c, 0.8)
    crystal_follow(c)
    return c


def fall_brace():
    c = own_clip("fall_brace", 8, False, 1, "S",
                 "The floor rushing up: it braces for the hit, eyes squeezed shut, mittens up and back, legs reaching "
                 "down, the crystals folding in (played the last instant of a fall; holds its last frame)",
                 hold_last=True)
    rest_pose(c, 0)
    # frame 0: the tumble's flung-out pose, so the fade in from fall_tumble does not travel
    arms(c, 0, raise_=72.0, hand=0.0)
    legs(c, 0, out=30.0, kick=10.0, foot_up=-15.0)
    body(c, 0, lean=0.0, tilt=0.0)
    arms_up(c, 3, raise_=118.0, hand=-25.0, ls=1.25, up=0.07, fwd=-12.0, i="snap")
    arms_up(c, 7, raise_=112.0, hand=-20.0, ls=1.25, up=0.07, fwd=-12.0)
    legs(c, 3, out=6.0, kick=-4.0, lift=-0.022, foot_up=6.0, i="snap")
    legs(c, 7, out=6.0, kick=-3.0, lift=-0.022, foot_up=4.0)
    body(c, 3, lean=-5.0, i="snap")
    body(c, 7, lean=-4.0)
    lids(c, 0, up=0.0, low=0.0, shape=4, brow=12.0, i="const")
    lids(c, 2, up=1.0, low=0.0, shape=2, brow=18.0, i="const")
    mouth(c, 0, shape=1, open_=0.85, width=0.0, i="const")
    mouth(c, 2, shape=6, open_=0.0, width=-0.35, i="const")
    gaze(c, 0, 0.0, 0.0, pupil=0.6)
    fx(c, 0, blush=0.4, light=0.7)
    fx(c, 6, light=0.45)
    geode(c, 0, bristle=0.8, flicker=0.8, mode=FLICKER, i="const")
    geode(c, 5, bristle=-0.5, flicker=0.5)
    geode(c, 7, bristle=-0.55, flicker=0.5)
    return c


def land_heavy():
    c = own_clip("land_heavy", 40, False, 1, "S Q R F",
                 "A hard landing: the thud (3 percent) and a big dust puff, the little legs buckle and it plonks down "
                 "on its round bottom, rocking side to side, dizzy; shakes its head clear and heaves itself back up "
                 "onto its feet")
    stand(c)
    rest_face(c)
    thud_track(c, [(0, 0.97, "ease"), (2, 0.99, "out"), (4, 0.978, "in"), (7, 1.0, "out"), (40, 1.0, "ease")])
    # the legs take the hit, then buckle: down onto its bottom, the feet shooting out in front
    body(c, 0, z=-0.030, lean=0.0, tilt=0.0)
    body(c, 2, z=-0.036, lean=2.0, i="out")
    plant_both(c, 2, off=(0.01, -0.05, 0.03), i="out")       # the feet kick out as the legs buckle
    sit(c, 5, lean=4.0, i="in")
    # rocking on its round bottom, each swing smaller
    sit(c, 9, lean=1.0, tilt=13.0)
    sit(c, 13, lean=4.0, tilt=-9.0)
    sit(c, 17, lean=2.0, tilt=5.5)
    sit(c, 21, lean=3.0, tilt=-2.5)
    sit(c, 24, lean=2.0, tilt=0.0)
    # a shake of the head to clear it
    body(c, 0, turn=0.0, layer="shake")
    body(c, 22, turn=0.0, layer="shake")
    for f, t in ((24, 16.0), (27, -15.0), (30, 9.0), (33, -3.5), (35, 0.0)):
        body(c, f, turn=t, layer="shake", i="ease")
    # and up it heaves: a lean forward over its feet, a push, up, a heavy settle
    sit(c, 30, lean=8.0)
    sit(c, 32, lean=11.0)
    plant_both(c, 32, w=1.0, off=(0.015, -0.05, 0.035), i="out")   # the feet hop in under it
    plant_both(c, 34, w=1.0, off=(0, 0, 0), i="in")
    body(c, 37, z=0.006, lean=-2.5, tilt=0.0, x=0.0, y=0.0, i="out")
    for side in ("L", "R"):
        c.k("foot_" + side, 32, rot=(-8.0, 0.0, 0.0))
        c.k("foot_" + side, 34, rot=(0.0, 0.0, 0.0), i="in")
    body(c, 39, z=-0.003, lean=1.0)
    body(c, 40, z=0.0, lean=0.0)
    arms(c, 0, raise_=100.0, hand=-15.0)
    arms(c, 2, raise_=-24.0, hand=-14.0, i="snap")
    arms(c, 6, raise_=22.0, hand=10.0)
    arms(c, 11, raise_=-6.0, hand=-4.0)
    arms(c, 22, raise_=4.0, hand=0.0)
    arms(c, 30, raise_=-28.0, fwd=22.0, hand=-20.0)       # mittens down on the floor, pushing
    arms(c, 35, raise_=26.0, fwd=0.0, hand=12.0, i="snap")
    arms(c, 40, raise_=0.0, hand=0.0)
    lids(c, 0, up=1.0, shape=2, brow=14.0, i="const")
    lids(c, 7, up=0.0, shape=3, brow=0.0, i="const")       # seeing stars
    lids(c, 23, up=1.0, shape=2, brow=8.0, i="const")      # squeezed for the shake
    lids(c, 33, up=0.3, shape=0, brow=10.0, i="const")
    lids(c, 36, up=0.05, brow=4.0)
    lids(c, 40, up=0.0, brow=0.0)
    mouth(c, 0, shape=6, open_=0.0, width=-0.3, i="const")
    mouth(c, 7, shape=2, open_=0.18, i="const")
    mouth(c, 24, shape=2, open_=0.08, width=-0.3, i="const")
    mouth(c, 31, shape=6, width=-0.2, i="const")          # the effort
    mouth(c, 37, shape=0, open_=0.0, width=0.1, i="const")
    fx(c, 0, light=0.5, blush=0.3)
    fx(c, 20, light=0.12)
    fx(c, 40, blush=0.3, light=0.12)
    geode(c, 0, flicker=1.0, mode=FLICKER, bristle=0.3, i="const")
    geode(c, 14, flicker=0.3, bristle=0.0)
    geode(c, 24, flicker=0.0, mode=CALM, i="const")
    rattle(c, 0, 16, amp=4.0, period=3)
    rattle(c, 25, 9, amp=2.0, period=2, layer="rattle2")
    c.event("impact", 0)
    c.event("dust_puff", 0)
    c.event("clunk", 5)
    c.event("clunk_2", 36)
    limb_follow(c, 0.8)
    crystal_follow(c, 1.0)
    return c


def shy_peek():
    c = own_clip("shy_peek", 84, False, 1, "L S B",
                 "Shy of the pointer: it notices it, freezes, hides its face behind both mittens and turns away; one "
                 "mitten slides down and an eye peeks; caught looking, it hides again with a blush; then dares to "
                 "come out")
    stand(c)
    rest_face(c)
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 4, 0.7, 0.35, pupil=1.15, i="snap")             # notices it
    lids(c, 4, shape=4, up=0.0, i="const")
    lids(c, 10, shape=0, i="const")
    body(c, 0, lean=0.0, turn=0.0, tilt=0.0)
    body(c, 6, lean=-3.0, turn=3.0)                          # a startled freeze
    body(c, 16, lean=7.0, turn=-14.0, tilt=-5.0)             # hides, turned away, face down
    body(c, 44, lean=6.0, turn=-12.0, tilt=-4.0)
    body(c, 52, lean=8.0, turn=-15.0, tilt=-5.0, i="snap")
    body(c, 66, lean=7.0, turn=-13.0, tilt=-4.0)
    body(c, 78, lean=0.0, turn=4.0, tilt=0.0)
    body(c, 84, lean=0.0, turn=0.0, tilt=0.0)
    arms(c, 0, raise_=0.0, hand=0.0)
    cover_eyes(c, 15, i="snap")
    cover_eyes(c, 26)
    cover_eyes(c, 32, side="L", peek=1.0)                    # the left mitten slides down
    cover_eyes(c, 32, side="R")
    cover_eyes(c, 44, side="L", peek=1.0)
    cover_eyes(c, 48, side="L", i="snap")                    # caught: hides again
    cover_eyes(c, 66)
    arm(c, "L", 78, raise_=8.0, hand=4.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arm(c, "R", 78, raise_=8.0, hand=4.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arms(c, 84, raise_=0.0, hand=0.0)
    gaze(c, 14, 0.0, -0.4)
    gaze(c, 34, 0.75, 0.25, i="snap")                        # the peek, at the pointer
    gaze(c, 46, 0.75, 0.25)
    gaze(c, 48, -0.3, -0.4, i="snap")
    gaze(c, 72, 0.4, 0.15)
    gaze(c, 82, 0.2, 0.0)
    lids(c, 14, up=0.4, low=0.2, brow=10.0)
    lids(c, 34, up=0.1, low=0.0, brow=6.0)
    lids(c, 48, up=1.0, shape=2, i="const")
    lids(c, 66, up=0.2, shape=0, brow=8.0, i="const")
    lids(c, 80, up=0.05, brow=4.0)
    mouth(c, 4, shape=1, open_=0.3, i="const")
    mouth(c, 14, shape=2, open_=0.08, width=-0.3, i="const")
    mouth(c, 72, shape=0, open_=0.0, width=0.25, i="const")
    fx(c, 4, blush=0.3, light=0.12)
    fx(c, 16, blush=0.6)
    fx(c, 36, blush=0.7, light=0.3)
    fx(c, 50, blush=1.0, light=0.5)
    fx(c, 84, blush=0.6, light=0.2)
    geode(c, 4, bristle=0.4, flicker=0.3, mode=FLICKER, i="snap")
    geode(c, 16, bristle=-0.3, flicker=0.0, mode=CALM)
    geode(c, 50, bristle=-0.4, mode=TWINKLE, i="const")
    geode(c, 80, bristle=0.0, mode=CALM, i="const")
    limb_follow(c, 0.5)
    crystal_follow(c)
    return c


def shy_hide_loop():
    c = own_clip("shy_hide_loop", 60, True, 1, "L S B",
                 "Hiding its face from the pointer behind both mittens, turned away, fidgeting; now and then one "
                 "mitten slides down for a quick peek")
    stand(c)
    body(c, 0, lean=7.0, turn=-13.0, tilt=-4.0, i="smooth")
    body(c, 30, lean=6.0, turn=-12.0, tilt=-5.0, i="smooth")
    cover_eyes(c, 0, side="R", i="smooth")
    cover_eyes(c, 0, side="L", i="smooth")
    cover_eyes(c, 34, side="L", i="smooth")
    cover_eyes(c, 40, side="L", peek=1.0, i="snap")
    cover_eyes(c, 48, side="L", peek=1.0)
    cover_eyes(c, 51, side="L", i="snap")
    body(c, 0, z=0.0, layer="fidget")
    body(c, 15, z=0.003, tilt=1.5, layer="fidget")
    body(c, 30, z=0.0, tilt=0.0, layer="fidget")
    c.plant("L", 0, w=1.0, off=(0, 0, 0))
    c.plant("R", 0, w=1.0, off=(0, 0, 0))
    c.plant("R", 10, off=(0, 0, 0))
    c.plant("R", 14, off=(0, 0, 0.015))
    c.plant("R", 18, off=(0, 0, 0))
    gaze(c, 0, -0.2, -0.4)
    gaze(c, 40, 0.7, 0.25, i="snap")
    gaze(c, 51, -0.2, -0.4, i="snap")
    lids(c, 0, up=0.45, low=0.2, shape=0, brow=10.0)
    lids(c, 40, up=0.05, low=0.0)
    lids(c, 51, up=0.45, low=0.2)
    mouth(c, 0, shape=2, open_=0.06, width=-0.3)
    fx(c, 0, blush=0.75, light=0.2)
    fx(c, 44, blush=1.0, light=0.4)
    fx(c, 54, blush=0.8, light=0.2)
    geode(c, 0, bristle=-0.3, flicker=0.0, mode=CALM)
    return c


def dare_touch():
    c = own_clip("dare_touch", 72, False, 1, "L S B F",
                 "Gathers its courage (a gulp, a frown of resolve), a brave little hop closer, leans and slowly "
                 "stretches a mitten to the pointer (the runtime aims it there), taps it, startles with its crystals flashing and hops back, peeks at it from behind its "
                 "mitten, then beams, proud of itself, and shuffles back")
    stand(c)
    rest_face(c)
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 4, 0.7, 0.4, i="snap")
    gaze(c, 60, 0.4, 0.2)
    body(c, 0, lean=0.0, tilt=0.0, turn=0.0)
    body(c, 8, lean=2.0, z=-0.004)                              # the gulp
    body(c, 12, lean=-2.0, z=0.0)
    body(c, 22, tilt=6.0, turn=12.0, lean=-3.0)                 # leans toward it
    body(c, 38, tilt=10.0, turn=16.0, lean=-5.0, i="in")
    body(c, 42, tilt=-6.0, turn=4.0, lean=4.0, i="snap")        # startles back
    body(c, 50, tilt=2.0, turn=8.0, lean=-1.0)
    body(c, 60, tilt=0.0, turn=6.0, lean=-4.0)                  # proud
    body(c, 72, tilt=0.0, turn=0.0, lean=0.0)
    arms(c, 0, raise_=0.0, hand=0.0)
    arm(c, "R", 10, raise_=-8.0, hand=-6.0)
    arm(c, "R", 40, raise_=-8.0, hand=-6.0)
    arm(c, "R", 72, raise_=0.0, hand=0.0)
    arms_up(c, 16, raise_=40.0, hand=10.0, ls=1.0, up=0.03, side="L")
    arms_up(c, 30, raise_=82.0, fwd=20.0, hand=-10.0, ls=1.45, up=0.06, side="L", i="ease")
    arms_up(c, 38, raise_=96.0, fwd=24.0, hand=-30.0, ls=1.6, up=0.07, side="L", i="in")    # tap
    arms_up(c, 42, raise_=10.0, fwd=0.0, hand=20.0, ls=1.0, up=0.0, side="L", i="snap")
    arm(c, "L", 60, raise_=-20.0, hand=-40.0, fwd=-8.0, slide=(0, 0, 0), ls=1.0, hls=1.0)  # hand on hip
    arm(c, "L", 72, raise_=0.0, hand=0.0, fwd=0.0)
    lids(c, 4, up=0.0, brow=8.0)
    lids(c, 12, up=0.15, brow=-10.0)                             # resolve
    lids(c, 36, up=0.25, brow=-12.0)
    lids(c, 41, shape=4, up=0.0, brow=10.0, i="const")
    lids(c, 46, shape=0, up=0.1, brow=10.0, i="const")
    lids(c, 56, shape=1, brow=0.0, i="const")
    lids(c, 66, shape=0, i="const")
    mouth(c, 4, shape=7, i="const")
    mouth(c, 8, shape=1, open_=0.2, i="const")                   # gulp
    mouth(c, 12, shape=6, width=-0.2, i="const")
    mouth(c, 41, shape=1, open_=0.7, i="const")
    mouth(c, 46, shape=2, open_=0.08, i="const")
    mouth(c, 56, shape=3, open_=0.45, width=0.4, i="const")
    mouth(c, 64, shape=0, open_=0.0, width=0.5, i="const")
    fx(c, 4, blush=0.4, light=0.12)
    fx(c, 38, light=0.3)
    fx(c, 40, light=1.0, i="snap")
    fx(c, 54, light=0.6, blush=0.9)
    fx(c, 72, light=0.2, blush=0.5)
    geode(c, 39, bristle=0.0, mode=CALM, i="const")
    geode(c, 40, bristle=1.0, mode=FLASH, i="snap")
    geode(c, 50, bristle=0.4, mode=TWINKLE, i="const")
    geode(c, 70, bristle=0.0, mode=CALM, i="const")
    rattle(c, 40, 10, amp=3.0)
    c.plant("L", 0, w=1.0, off=(0, 0, 0))
    c.plant("R", 0, w=1.0, off=(0, 0, 0))
    # a brave little hop closer (the runtime carries it toward the pointer while its feet are off the floor)
    hop(c, 17, 0.0, i="out")
    hop(c, 20, 0.03, i="in")
    hop(c, 23, 0.0, i="in")
    for side in ("L", "R"):
        c.plant(side, 17, off=(0, 0, 0))
        c.plant(side, 20, off=(0, 0, 0.03), i="out")
        c.plant(side, 23, off=(0, 0, 0), i="in")
    c.plant("R", 26, off=(0, 0, 0.02))                           # up on one toe to reach
    c.plant("R", 38, off=(0, 0, 0.02))
    # the retreat: a startled hop back from the pointer, two quick shuffles, a peek from behind its mitten,
    # and only then the beam; it shuffles back to its place
    body(c, 0, x=0.0, layer="retreat")
    body(c, 41, x=0.0, layer="retreat")
    body(c, 46, x=-0.055, layer="retreat", i="out")
    body(c, 62, x=-0.055, layer="retreat")
    body(c, 70, x=0.0, layer="retreat")
    hop(c, 0, 0.0)
    hop(c, 41, 0.0, i="out")
    hop(c, 44, 0.035, i="in")
    hop(c, 47, 0.0, i="in")
    for side in ("L", "R"):
        c.plant(side, 41, off=(0, 0, 0))
        c.plant(side, 44, off=(-0.03, 0, 0.03), i="out")
        c.plant(side, 47, off=(-0.055, 0, 0.0), i="in")
        c.plant(side, 62, off=(-0.055, 0, 0.0))
    c.plant("L", 64, off=(-0.03, 0, 0.02), i="out")
    c.plant("L", 66, off=(0.0, 0, 0.0), i="in")
    c.plant("R", 66, off=(-0.055, 0, 0.0))
    c.plant("R", 68, off=(-0.03, 0, 0.02), i="out")
    c.plant("R", 70, off=(0.0, 0, 0.0), i="in")
    reach(c, "R", 46, 0.15, 0.37, out=0.05, bend=-20.0)         # peeks from behind it
    reach(c, "R", 54, 0.15, 0.37, out=0.05, bend=-20.0)
    arm(c, "R", 60, raise_=0.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    c.event("tap", 40)
    c.event("crystal_flash", 40)
    c.event("clunk", 47)
    limb_follow(c, 0.5)
    crystal_follow(c)
    return c


def happy_glow():
    c = own_clip("happy_glow", 48, False, 2, "L S B",
                 "Happy: its crystals light up softly from within and twinkle, ^^ eyes, a little hug of itself and a "
                 "contented sway")
    stand(c)
    rest_face(c)
    body(c, 0, tilt=0.0, z=0.0)
    for f, a in ((10, 4.0), (22, -4.0), (34, 3.0)):
        body(c, f, tilt=a, i="smooth")
    body(c, 46, tilt=0.0)
    arms(c, 0, raise_=0.0, hand=0.0)
    reach(c, "L", 10, 0.15, 0.27, bend=-24.0)
    reach(c, "R", 12, 0.15, 0.27, bend=-24.0)
    reach(c, "L", 36, 0.15, 0.27, bend=-24.0)
    reach(c, "R", 38, 0.15, 0.27, bend=-24.0)
    arm(c, "L", 46, raise_=0.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arm(c, "R", 47, raise_=0.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    lids(c, 6, shape=1, i="const")
    lids(c, 44, shape=0, i="const")
    mouth(c, 6, shape=0, width=0.5)
    fx(c, 0, light=0.12, blush=0.25, inner=0.0)
    fx(c, 18, light=0.9, blush=0.6, inner=0.5)
    fx(c, 36, light=0.75, inner=0.35)
    fx(c, 48, light=0.3, blush=0.4, inner=0.0)
    geode(c, 6, mode=TWINKLE, i="const")
    geode(c, 18, bristle=0.35)
    geode(c, 46, bristle=0.0, mode=CALM, i="const")
    limb_follow(c, 0.4)
    return c


def blush_shy():
    c = own_clip("blush_shy", 54, False, 2, "L S B F",
                 "Blushes deep: looks down and away, mittens together in front, scuffs a little foot, rocks on its "
                 "feet, a shy glance back")
    stand(c)
    rest_face(c)
    body(c, 0, lean=0.0, turn=0.0, tilt=0.0)
    body(c, 10, lean=6.0, turn=-10.0, tilt=-3.0)
    for f, a in ((18, -5.0), (28, -1.0), (38, -5.0)):
        body(c, f, tilt=a, i="smooth")
    body(c, 46, lean=3.0, turn=-4.0, tilt=-2.0)
    body(c, 54, lean=0.0, turn=0.0, tilt=0.0)
    arms(c, 0, raise_=0.0, hand=0.0)
    reach(c, "L", 10, 0.06, 0.24, out=0.05, bend=-20.0)
    reach(c, "R", 11, 0.06, 0.24, out=0.05, bend=-20.0)
    reach(c, "L", 44, 0.06, 0.24, out=0.05, bend=-20.0)
    reach(c, "R", 45, 0.06, 0.24, out=0.05, bend=-20.0)
    arm(c, "L", 54, raise_=0.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arm(c, "R", 54, raise_=0.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    c.plant("L", 0, w=1.0, off=(0, 0, 0))
    c.plant("R", 0, w=1.0, off=(0, 0, 0))
    c.plant("L", 18, off=(0, 0, 0))
    c.plant("L", 22, off=(0.0, -0.035, 0.02))           # the scuff
    c.plant("L", 25, off=(0.0, 0.0, 0.012))
    c.plant("L", 26, off=(0.0, 0.0, 0.0))
    c.plant("L", 30, off=(0.0, -0.035, 0.02))
    c.plant("L", 33, off=(0.0, 0.0, 0.012))
    c.plant("L", 34, off=(0.0, 0.0, 0.0))
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 8, -0.4, -0.6)
    gaze(c, 40, 0.6, 0.2, i="snap")                     # a shy glance back
    gaze(c, 46, -0.3, -0.5, i="snap")
    gaze(c, 54, 0.0, 0.0)
    lids(c, 8, up=0.35, low=0.15, brow=8.0)
    lids(c, 40, up=0.1, low=0.0)
    lids(c, 46, up=0.35, low=0.15)
    lids(c, 54, up=0.0, low=0.0, brow=0.0)
    mouth(c, 8, shape=0, open_=0.0, width=0.1)
    mouth(c, 20, shape=2, open_=0.05, width=-0.2, i="const")
    mouth(c, 50, shape=0, width=0.2, i="const")
    fx(c, 0, blush=0.25, light=0.12)
    fx(c, 12, blush=1.0, light=0.35)
    fx(c, 46, blush=1.0, light=0.3)
    fx(c, 54, blush=0.6, light=0.15)
    geode(c, 10, bristle=-0.25)
    geode(c, 50, bristle=0.0)
    limb_follow(c, 0.4)
    return c


def delighted_bristle():
    c = own_clip("delighted_bristle", 36, False, 1, "S Q",
                 "Delighted: the crystals snap open and bristle with a flash, a happy shiver runs through the stone, "
                 "sparkle eyes, arms up, a little bounce on its toes")
    stand(c)
    rest_face(c)
    body(c, 0, z=0.0, lean=0.0)
    body(c, 4, z=-0.016, lean=2.0)
    body(c, 7, z=0.010, lean=-5.0, i="snap")
    body(c, 14, z=0.004, lean=-3.0)
    body(c, 24, z=0.006, lean=-3.0)
    body(c, 32, z=0.0, lean=0.0)
    osc(c, "cog", "rot", 2, 3.0, 3, f0=7, f1=22, env=decay(7, 16))
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    tiptoe(c, 0, 0.0)
    tiptoe(c, 4, 0.0)
    tiptoe(c, 8, 14.0, i="snap")
    tiptoe(c, 28, 0.0)
    arms(c, 0, raise_=0.0, hand=0.0)
    arms(c, 4, raise_=-14.0, hand=-8.0)
    arms_up(c, 8, raise_=100.0, hand=20.0, ls=1.3, up=0.08, i="snap")
    arms_up(c, 24, raise_=96.0, hand=10.0, ls=1.25, up=0.08)
    arm(c, "L", 34, raise_=0.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arm(c, "R", 34, raise_=0.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    lids(c, 6, shape=5, up=0.0, low=0.15, i="const")
    lids(c, 30, shape=0, low=0.0, i="const")
    mouth(c, 6, shape=3, open_=0.6, width=0.35, i="const")
    mouth(c, 32, shape=0, open_=0.0, width=0.4, i="const")
    fx(c, 6, light=0.12, blush=0.25)
    fx(c, 7, light=1.0, blush=0.7, i="snap")
    fx(c, 24, light=0.7)
    fx(c, 36, light=0.3, blush=0.5)
    geode(c, 6, bristle=0.0, mode=CALM, i="const")
    geode(c, 7, bristle=1.0, mode=FLASH, i="snap")
    geode(c, 18, bristle=0.8, mode=TWINKLE, i="const")
    geode(c, 36, bristle=0.2)
    rattle(c, 7, 16, amp=3.0, period=3)
    c.event("crystal_flash", 7)
    c.event("sparkle", 8)
    limb_follow(c, 0.7)
    return c


def grabbed_panic_loop():
    c = own_clip("grabbed_panic_loop", 24, True, 1, "P S",
                 "Carried fast or shaken: full panic, eyes squeezed shut, the little arms windmilling in whole "
                 "circles from over its head down to its hips, out of step, legs kicking in the air, mouth wide, "
                 "the stone jolting and tipping, the crystals flickering hard and buzzing")
    # windmills: the raise swings from the hip (-6) to over the shoulder (126) while the arm sweeps toward and away
    # from the viewer a quarter turn later, so the mitten draws a circle; the right arm half a turn behind
    for side, sg, ph in (("L", 1.0, 0.0), ("R", -1.0, math.pi)):
        osc(c, "arm_%s_01" % side, "rot", 1, -sg * 66.0, 12.0, phase=ph, layer="flail", base=-sg * 60.0)
        osc(c, "arm_%s_01" % side, "rot", 2, -sg * 38.0, 12.0, phase=ph - math.pi / 2, layer="flail")
        # the root climbs high up its flank as the arm goes up (the mitten over its shoulder), so it swings
        # clear of the stone, and the arm stretches in its panic
        osc(c, "arm_%s_01" % side, "loc", 2, 0.06, 12.0, phase=ph, layer="flail", base=0.06)
        c.k("arm_%s_01" % side, 0, lscale=(1.0, 1.35, 1.0))
        osc(c, "hand_" + side, "rot", 1, -sg * 25.0, 6.0, phase=ph, layer="flail", base=-sg * 15.0)
    paddle(c, 0, 24, period=6.0, amp=52.0, loop=True)
    legs(c, 0, out=16.0, kick=10.0, lift=-0.012, foot_up=-20.0)
    # the stone jolts: quick tips side to side and to and fro, a little jump in its grip
    osc(c, "cog", "rot", 1, 8.0, 6)
    osc(c, "cog", "rot", 0, 4.0, 4, phase=1.3)
    osc(c, "cog", "rot", 2, 5.0, 8, phase=0.7)
    osc(c, "cog", "loc", 2, 0.007, 4, phase=0.4)
    for k, b in enumerate(("crystal_mid", "crystal_L", "crystal_R", "crystal_back")):
        osc(c, b, "rot", k % 2, 5.0 if k % 2 == 0 else 4.0, 3, phase=0.8 * k, layer="rattle")
    lids(c, 0, up=1.0, low=0.0, shape=2, brow=18.0)
    for f, o, w in ((0, 0.95, 0.0), (4, 0.7, -0.15), (8, 0.95, 0.1), (12, 0.75, -0.1), (16, 1.0, 0.0),
                    (20, 0.7, -0.15)):
        mouth(c, f, shape=1, open_=o, width=w, i="smooth")   # an O of alarm, not a laugh
    gaze(c, 0, 0.0, 0.0)
    # the crystals' light stutters on top of the flicker mode
    for f, light in ((0, 0.95), (2, 0.45), (5, 1.0), (7, 0.5), (10, 0.9), (13, 0.4), (16, 1.0), (19, 0.55),
                     (22, 0.85)):
        fx(c, f, blush=0.35, light=light, i="smooth")
    geode(c, 0, bristle=0.7, flicker=1.0, mode=FLICKER)
    return c


def dust_off():
    c = own_clip("dust_off", 60, False, 2, "S B F",
                 "After a tumble: a look down at itself, three brisk pats (little puffs of dust), a brush of its "
                 "crystals, then chin up, proud, as if nothing happened")
    stand(c)
    rest_face(c)
    body(c, 0, lean=0.0, tilt=0.0, turn=0.0)
    body(c, 6, lean=8.0, tilt=0.0)
    body(c, 10, tilt=6.0, layer="pat")
    body(c, 18, tilt=-6.0, layer="pat")
    body(c, 26, tilt=4.0, layer="pat")
    body(c, 32, tilt=0.0, layer="pat")
    body(c, 0, tilt=0.0, layer="pat")
    body(c, 34, lean=-2.0, tilt=-10.0)        # tips its crystals toward the brushing mitten
    body(c, 42, lean=-2.0, tilt=-10.0)
    body(c, 48, lean=-8.0, tilt=0.0, turn=6.0)  # proud
    body(c, 60, lean=0.0, tilt=0.0, turn=0.0)
    arms(c, 0, raise_=0.0, hand=0.0)
    for f, side in ((8, "L"), (16, "R"), (24, "L")):
        sg = 1.0 if side == "L" else -1.0
        arm(c, side, f - 3, raise_=26.0, fwd=10.0, hand=30.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
        arm(c, side, f, raise_=-6.0, fwd=30.0, hand=-20.0, slide=(0, 0, 0), ls=1.0, hls=1.0, i="snap")
        arm(c, side, f + 4, raise_=0.0, fwd=10.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
        del sg
    arms_up(c, 32, raise_=118.0, hand=-30.0, ls=1.45, up=0.11, side="R")
    for f in (34, 38, 42):
        arms_up(c, f, raise_=124.0, hand=-50.0, ls=1.5, up=0.11, side="R", i="smooth")
        arms_up(c, f + 2, raise_=114.0, hand=-10.0, ls=1.45, up=0.11, side="R", i="smooth")
    arm(c, "R", 48, raise_=-24.0, hand=-45.0, fwd=-8.0, slide=(0, 0, 0), ls=1.0, hls=1.0)   # hands on hips
    arm(c, "L", 48, raise_=-24.0, hand=-45.0, fwd=-8.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arms(c, 58, raise_=0.0, hand=0.0, fwd=0.0)
    gaze(c, 4, 0.0, -0.7)
    gaze(c, 32, -0.6, 0.5)
    gaze(c, 48, 0.3, 0.2)
    gaze(c, 58, 0.0, 0.0)
    lids(c, 4, up=0.3, brow=4.0)
    lids(c, 32, up=0.2, brow=-4.0)
    lids(c, 48, up=0.4, low=0.0, shape=0, brow=-8.0)
    lids(c, 58, up=0.0, brow=0.0)
    mouth(c, 4, shape=7, i="const")
    mouth(c, 48, shape=0, open_=0.0, width=0.5, i="const")
    fx(c, 40, light=0.12, blush=0.3)
    fx(c, 44, light=0.7, i="snap")
    fx(c, 58, light=0.2, blush=0.4)
    geode(c, 44, mode=TWINKLE, i="const")
    geode(c, 56, mode=CALM, i="const")
    rattle(c, 34, 12, amp=1.5)
    c.event("pat_1", 8)
    c.event("pat_2", 16)
    c.event("pat_3", 24)
    c.event("sparkle", 44)
    limb_follow(c, 0.6)
    return c


def sleep_turn():
    c = own_clip("sleep_turn", 90, False, 2, "B M",
                 "Asleep, it stirs: rocks over onto one side with a sigh, smacks its lips, the crystals flare and "
                 "settle, and rocks back into its curl (starts and ends in sleep_loop's pose)")
    rest_pose(c, 0)
    _sleeping(c, 0)
    fx(c, 0, blush=0.35, light=0.18, inner=0.08)
    sit(c, 20, lean=6.0, tilt=3.0)
    sit(c, 38, lean=4.0, tilt=20.0, i="ease")
    sit(c, 60, lean=4.0, tilt=18.0)
    sit(c, 76, lean=6.0, tilt=3.0, i="ease")
    sit(c, 90, lean=6.0, tilt=3.0)
    mouth(c, 40, shape=5, open_=0.2, i="const")
    mouth(c, 52, shape=1, open_=0.08, width=-0.2, i="const")
    fx(c, 30, light=0.2)
    fx(c, 44, light=0.55, inner=0.25)
    fx(c, 70, light=0.18, inner=0.08)
    lids(c, 46, up=0.85, shape=0, i="const")
    lids(c, 50, up=1.0, shape=2, i="const")
    rattle(c, 38, 8, amp=1.0)
    return c


def wake_shy():
    c = own_clip("wake_shy", 66, False, 1, "S B F",
                 "Waking up shy (from sleep_loop's pose): a stir, one eye opens, then the other, it sees you watching, "
                 "blushes, hides behind its mittens and peeks, then heaves itself up onto its feet with a shy smile "
                 "while its crystals brighten")
    rest_pose(c, 0)
    _sleeping(c, 0)
    gaze(c, 0, pupil=1.0)
    fx(c, 0, blush=0.35, light=0.18, inner=0.08)
    # a stir: a deeper breath and a smack of the lips
    body(c, 0, z=0.0, lean=0.0, layer="br")
    body(c, 7, z=0.006, lean=-2.0, layer="br")
    body(c, 14, z=0.0, lean=0.0, layer="br")
    body(c, 66, z=0.0, lean=0.0, layer="br")
    mouth(c, 6, shape=5, open_=0.2, i="const")
    mouth(c, 11, shape=1, open_=0.06, width=-0.2, i="const")
    # one eye, then the other, heavy with sleep
    lids(c, 14, up=1.0, shape=2, side="L", i="const")
    lids(c, 15, up=0.75, shape=0, side="L", i="const")
    lids(c, 19, up=0.45, side="L")
    gaze(c, 15, -0.3, -0.2, i="snap")
    lids(c, 21, up=1.0, shape=2, side="R", i="const")
    lids(c, 22, up=0.7, shape=0, side="R", i="const")
    lids(c, 25, up=0.45, side="R")
    blink(c, 27, base=0.45)
    # it sees you: eyes wide, a tiny start, a deep blush
    gaze(c, 32, 0.0, 0.05, pupil=1.15, i="snap")
    lids(c, 32, up=0.0, low=0.0, brow=6.0, i="snap")
    sit(c, 30, lean=6.0, tilt=3.0)
    sit(c, 33, lean=2.0, tilt=0.0, i="snap")
    fx(c, 31, blush=0.35, light=0.2)
    fx(c, 37, blush=1.0, light=0.35)
    geode(c, 0, bristle=-0.5, flicker=0.0, mode=BREATHE, i="const")
    geode(c, 32, bristle=0.25, mode=CALM, i="const")
    geode(c, 40, bristle=0.0)
    # behind its mittens, a peek over them, a look away
    reach(c, "L", 24, 0.14, 0.265, bend=-24.0)
    reach(c, "R", 24, 0.14, 0.265, bend=-24.0)
    cover_eyes(c, 37, i="snap")
    cover_eyes(c, 42, peek=0.8, side="L")
    cover_eyes(c, 42, side="R")
    gaze(c, 41, 0.15, 0.0, i="snap")
    gaze(c, 45, -0.6, -0.25, i="snap")
    sit(c, 40, lean=4.0, tilt=0.0, turn=0.0)
    sit(c, 45, lean=5.0, tilt=0.0, turn=-9.0)
    reach(c, "L", 45, 0.20, 0.27, out=0.07, bend=-12.0)      # out in front, clear of the stone
    reach(c, "R", 45, 0.20, 0.27, out=0.07, bend=-12.0)
    # and up onto its feet, heavily, still a little shy
    sit(c, 48, lean=12.0, tilt=0.0, turn=-6.0)
    sit(c, 50, lean=13.0, tilt=0.0, turn=-6.0)
    plant_both(c, 50, w=1.0, off=(0.015, -0.05, 0.035), i="out")   # the feet hop in under it
    plant_both(c, 52, w=1.0, off=(0, 0, 0), i="in")
    body(c, 56, z=0.006, lean=-2.0, tilt=0.0, turn=-4.0, x=0.0, y=0.0, i="out")
    for side in ("L", "R"):
        c.k("foot_" + side, 50, rot=(-8.0, 0.0, 0.0))
        c.k("foot_" + side, 52, rot=(0.0, 0.0, 0.0), i="in")
    body(c, 59, z=-0.003, lean=1.0, turn=-3.0)
    body(c, 66, z=0.0, lean=0.0, turn=0.0)
    arm(c, "L", 47, raise_=-24.0, fwd=24.0, hand=-20.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arm(c, "R", 47, raise_=-24.0, fwd=24.0, hand=-20.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arm(c, "L", 55, raise_=18.0, fwd=0.0, hand=8.0, slide=(0, 0, 0), ls=1.0, hls=1.0, i="snap")
    arm(c, "R", 55, raise_=18.0, fwd=0.0, hand=8.0, slide=(0, 0, 0), ls=1.0, hls=1.0, i="snap")
    # fingers fidgeting in front of it, a shy smile back at you
    reach(c, "L", 60, 0.10, 0.20, out=0.075, bend=-10.0)
    reach(c, "R", 60, 0.10, 0.20, out=0.075, bend=-10.0)
    reach(c, "L", 63, 0.09, 0.21, out=0.075, bend=-16.0)
    reach(c, "R", 63, 0.09, 0.21, out=0.075, bend=-16.0)
    arm_rest(c, "L", 66)
    arm_rest(c, "R", 66)
    lids(c, 47, up=0.15, brow=6.0)
    gaze(c, 55, 0.05, 0.0, pupil=1.0)
    lids(c, 58, up=0.25, low=0.2, shape=0, brow=4.0)
    blink(c, 60, base=0.2)
    lids(c, 66, up=0.05, low=0.0, brow=0.0)
    mouth(c, 37, shape=1, open_=0.2, width=-0.3, i="const")
    mouth(c, 50, shape=6, open_=0.0, width=-0.2, i="const")
    mouth(c, 56, shape=0, open_=0.0, width=0.35, i="const")
    fx(c, 56, blush=0.8, light=0.4)
    fx(c, 66, blush=0.5, light=0.2)
    geode(c, 56, mode=TWINKLE, i="const")
    geode(c, 65, mode=CALM, i="const")
    limb_follow(c, 0.6)
    return c


def idle_polish():
    c = own_clip("idle_polish", 96, False, 2, "S B F",
                 "A rare moment of vanity: tips its crystals toward its mitten, breathes on one (hah), polishes it "
                 "round and round, admires it; it sparkles; a proud little smile")
    stand(c)
    rest_face(c)
    body(c, 0, tilt=0.0, lean=0.0)
    body(c, 14, tilt=16.0, lean=-3.0)
    body(c, 24, tilt=18.0, lean=-6.0)          # hah
    body(c, 28, tilt=16.0, lean=-2.0)
    body(c, 62, tilt=16.0, lean=-3.0)
    body(c, 72, tilt=4.0, lean=-6.0)           # admires
    body(c, 86, tilt=2.0, lean=-5.0)
    body(c, 96, tilt=0.0, lean=0.0)
    arms(c, 0, raise_=0.0, hand=0.0)
    arms_up(c, 14, raise_=104.0, hand=-30.0, ls=1.35, up=0.11, side="L")
    for k, f in enumerate(range(30, 62, 6)):
        arms_up(c, f, raise_=116.0, hand=-60.0, fwd=10.0, ls=1.45, up=0.12, side="L", i="smooth")
        arms_up(c, f + 3, raise_=108.0, hand=-20.0, fwd=-6.0, ls=1.4, up=0.12, side="L", i="smooth")
    arms_up(c, 66, raise_=60.0, hand=10.0, ls=1.0, up=0.04, side="L")
    arm(c, "L", 80, raise_=0.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arm(c, "R", 0, raise_=0.0, hand=0.0)
    arm(c, "R", 20, raise_=-10.0, hand=-30.0, fwd=-6.0)
    arm(c, "R", 80, raise_=0.0, hand=0.0, fwd=0.0)
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 12, 0.5, 0.8)
    gaze(c, 66, 0.4, 0.8)
    gaze(c, 82, 0.2, 0.1)
    lids(c, 12, up=0.2, brow=-4.0)
    lids(c, 30, up=0.4, brow=-6.0)
    lids(c, 70, up=0.0, shape=5, brow=0.0, i="const")
    lids(c, 84, shape=1, i="const")
    lids(c, 94, shape=0, i="const")
    mouth(c, 18, shape=1, open_=0.55, i="const")      # hah
    mouth(c, 28, shape=7, open_=0.0, i="const")
    mouth(c, 70, shape=3, open_=0.35, width=0.3, i="const")
    mouth(c, 84, shape=0, open_=0.0, width=0.45, i="const")
    fx(c, 18, light=0.12)
    fx(c, 22, light=0.35)
    fx(c, 30, light=0.15)
    fx(c, 68, light=0.15, blush=0.25)
    fx(c, 70, light=1.0, i="snap")
    fx(c, 86, light=0.35, blush=0.45)
    geode(c, 69, bristle=0.0, mode=CALM, i="const")
    geode(c, 70, bristle=0.6, mode=FLASH, i="snap")
    geode(c, 80, bristle=0.2, mode=TWINKLE, i="const")
    geode(c, 94, bristle=0.0, mode=CALM, i="const")
    c.event("sparkle", 70)
    limb_follow(c, 0.5)
    return c


def idle_rock_back():
    c = own_clip("idle_rock_back", 90, False, 2, "S B",
                 "Tries to sit down, overdoes it and tips over backwards onto its round back, little legs waving in "
                 "the air; rocks, rocks harder, and with a heave rolls back up onto its feet; a glance round, a blush")
    stand(c)
    rest_face(c)
    body(c, 0, lean=0.0, z=0.0)
    body(c, 8, lean=2.0, z=0.004)
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 10, w=1.0)
    sit(c, 16, lean=-6.0, i="in")
    plant_both(c, 20, w=1.0)
    plant_both(c, 22, w=1.0, off=(0.03, -0.13, 0.06))     # the feet come up as it tips
    plant_both(c, 24, w=0.0)
    # over it goes, onto its back: the shell rolls on its curve, the feet come up
    for f, lean in ((24, -30.0), (28, -36.0), (36, -30.0), (44, -37.0), (52, -24.0)):
        body(c, f, lean=lean, tilt=0.0, x=0.0, z=sit_z(lean, 0.0), i="ease")
    body(c, 58, lean=-38.0, z=sit_z(-38.0, 0.0), i="ease")             # the big rock back
    body(c, 66, lean=6.0, z=sit_z(6.0, 0.0), i="out")                  # and the heave forward
    body(c, 70, lean=4.0, z=0.0, i="out")                               # up on its feet
    body(c, 76, lean=-2.0, z=0.0)
    body(c, 82, lean=0.0, z=0.0)
    plant_both(c, 67, w=0.0)
    plant_both(c, 70, w=1.0, off=(0, 0, 0), i="in")
    legs(c, 0, kick=0.0, out=0.0, foot_up=0.0)
    legs(c, 18, kick=0.0, out=0.0, foot_up=0.0)
    legs(c, 22, kick=75.0, out=10.0, foot_up=-20.0)     # the feet fly up as it tips
    legs(c, 26, kick=60.0, out=10.0, foot_up=-20.0)
    paddle(c, 26, 56, period=8.0, amp=26.0)
    legs(c, 60, kick=88.0, out=8.0, foot_up=-30.0)
    legs(c, 66, kick=86.0, out=6.0, foot_up=-30.0)
    legs(c, 68, kick=52.0, out=4.0, foot_up=-10.0)
    legs(c, 70, kick=0.0, out=0.0, foot_up=0.0, i="in")
    arms(c, 0, raise_=0.0, hand=0.0)
    arms(c, 20, raise_=50.0, hand=20.0, i="snap")
    flail(c, 26, 50, period=12.0, amp=20.0, base=10.0)
    arms(c, 56, raise_=-30.0, hand=-10.0)
    arms_up(c, 64, raise_=90.0, hand=20.0, ls=1.2, up=0.06, i="snap")
    arm(c, "L", 72, raise_=0.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arm(c, "R", 72, raise_=0.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    gaze(c, 18, 0.0, 0.5, pupil=0.75, i="snap")
    gaze(c, 30, 0.0, -0.6, pupil=1.0)
    gaze(c, 56, 0.0, -0.4)
    gaze(c, 74, -0.6, 0.1, i="snap")
    gaze(c, 80, 0.6, 0.1, i="snap")
    gaze(c, 88, 0.0, 0.0)
    lids(c, 18, shape=4, up=0.0, brow=10.0, i="const")
    lids(c, 28, shape=0, up=0.15, brow=12.0, i="const")
    lids(c, 56, up=0.4, brow=-10.0)                                    # the effort
    lids(c, 70, up=0.0, brow=6.0)
    lids(c, 88, up=0.0, brow=0.0)
    mouth(c, 18, shape=1, open_=0.5, i="const")
    mouth(c, 28, shape=2, open_=0.12, width=-0.2, i="const")
    mouth(c, 56, shape=6, width=-0.2, i="const")
    mouth(c, 72, shape=0, open_=0.0, width=0.1, i="const")
    fx(c, 18, light=0.12, blush=0.25)
    fx(c, 20, light=0.5, i="snap")
    fx(c, 40, light=0.2, blush=0.5)
    fx(c, 76, blush=1.0)
    fx(c, 90, blush=0.55, light=0.12)
    geode(c, 18, flicker=0.0, mode=CALM, i="const")
    geode(c, 20, flicker=0.6, mode=FLICKER, i="const")
    geode(c, 40, flicker=0.0, mode=CALM, i="const")
    rattle(c, 22, 10, amp=2.0)
    rattle(c, 70, 10, amp=2.5, layer="rattle2")
    c.event("clunk", 22)
    c.event("clunk_2", 70)
    c.event("dust_puff", 70)
    limb_follow(c, 0.7)
    return c


OWN = [roll_start, roll_stop, stumble_catch, fall_brace, land_heavy, shy_peek, shy_hide_loop, dare_touch, happy_glow, blush_shy,
       delighted_bristle, grabbed_panic_loop, dust_off, sleep_turn, wake_shy, idle_polish, idle_rock_back]
