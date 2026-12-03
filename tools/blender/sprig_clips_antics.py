"""The antics, the ta-da and the hiding clips, re-acted as Sprig (the jelly's names and lengths: the behaviour
times them)."""

import math

from sprig_clips import (CLOSED, FLAT, HAPPY, O, OPEN, OPEN_SMILE, POUT, SMILE, SPARKLE, WIDE, WOBBLY, Clip, arm,
                         arm_to, arms_up, blink, body, bud, fingers, follow, front, fx, gaze, hands, hands_on_rim,
                         head, hop, joy, jump, lean_light, leaf, leaf_flap, leaf_pose, leaf_shiver, leg, legs, lids,
                         look, mouth, nod, osc, plant_both, relaxed_arms, rest_face, shoulder, shoulder_at, squash,
                         squash_track, stand, stem, step_up, sunny, tiptoe, toe_tap, tucked_arms, wave_hand, worried)
from sprig_clips_core import idle_start


def idle_stretch():
    c = Clip("idle_stretch", 75, False, 2, "S B F",
             "A big stretch: up on its toes, tall, the mittens up and the leaves reaching up and out, a little "
             "quiver at the top; it flops back down and gives its whole plant a happy shake")
    idle_start(c)
    tiptoe(c, 0, 0.0)
    tiptoe(c, 22, 22.0)
    tiptoe(c, 40, 22.0)
    tiptoe(c, 46, 0.0, i="in")
    squash_track(c, [(0, 1.0, "ease"), (8, 0.96, "ease"), (22, 1.065, "out"), (40, 1.06, "ease"), (46, 0.95, "in"),
                     (52, 1.02, "ease"), (60, 1.0, "ease")])
    # the mittens come up from its front, elbows bent, push up over its rim, and come down the same way: never
    # swept out level at its sides
    for side in ("L", "R"):
        arm(c, side, 10, raise_=34.0, fwd=50.0, elbow=96.0, wrist=-16.0)
        arm(c, side, 46, raise_=60.0, fwd=44.0, elbow=96.0, wrist=-6.0)
        fingers(c, side, 10, "relaxed")
    arms_up(c, 22, k=1.0)
    arms_up(c, 40, k=1.0)
    relaxed_arms(c, 54)
    leaf_pose(c, 8, "rest")
    leaf_pose(c, 22, "fan", k=1.0, i="out")
    leaf_pose(c, 40, "fan", k=1.0)
    leaf_pose(c, 48, "droop", k=0.3, i="in")
    leaf_pose(c, 56, "rest")
    stem(c, 22, lean=-4.0)
    stem(c, 46)
    head(c, 22, down=-10.0)
    head(c, 46, down=4.0)
    head(c, 56, down=0.0)
    osc(c, "cog", "rot", 1, 1.6, 4, f0=28, f1=40, layer="quiver")
    lids(c, 18, up=1.0, shape=CLOSED, tilt=-4.0)
    mouth(c, 18, shape=O, open_=0.5)
    lids(c, 46, up=0.9, shape=HAPPY)
    mouth(c, 46, shape=OPEN_SMILE, open_=0.35)
    leaf_shiver(c, 52, 66, amp=11.0)
    for f, a in ((52, 1.0), (54, -1.0), (56, 1.0), (58, -0.6), (60, 0.0)):
        body(c, f, tilt=5.0 * a, i="smooth", layer="shake")
    body(c, 0, tilt=0.0, layer="shake")
    sunny(c, 66)
    c.event("shake", 52)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.4)
    return c


def idle_wave():
    c = Clip("idle_wave", 60, False, 2, "L S B F",
             "A wave at the pointer: it turns to it with a bright face, raises a mitten and waves it, the leaf on "
             "that side waving along, a little bob; the mitten comes down")
    idle_start(c)
    look(c, 2, 0.55, 0.2, turn=14.0, tilt=3.0)
    body(c, 8, turn=6.0)
    wave_hand(c, "L", 10)
    for k, f in enumerate(range(14, 42, 6)):
        a = 1.0 if k % 2 == 0 else -1.0
        c.k("hand_L", f, rot=(0.0, 16.0 * a, 0.0), i="smooth", layer="wave")
        leaf(c, "L", f, lift=10.0 + 10.0 * a, roll=6.0, i="smooth", layer="wave")
    c.k("hand_L", 0, rot=(0, 0, 0), layer="wave")
    c.k("hand_L", 44, rot=(0, 0, 0), layer="wave")
    leaf(c, "L", 0, layer="wave")
    leaf(c, "L", 44, layer="wave")
    wave_hand(c, "L", 40)
    relaxed_arms(c, 52)
    squash_track(c, [(0, 1.0, "ease"), (12, 1.02, "ease"), (20, 0.99, "ease"), (30, 1.02, "ease"), (44, 1.0, "ease")])
    joy(c, 10, open_=0.3)
    sunny(c, 48)
    look(c, 48, 0.0, 0.0, turn=0.0, tilt=0.0)
    body(c, 54, turn=0.0)
    fx(c, 12, blush=0.3)
    fx(c, 52, blush=0.12)
    follow(c, plant=1.0, leaves_=0.9, limbs=0.3)
    return c


def idle_sneeze():
    c = Clip("idle_sneeze", 66, False, 2, "S B",
             "A sneeze: it builds (ah, ah), the pot tipping back and the leaves lifting, then CHOO: the whole pot "
             "jolts forward, the leaves fly and the bud wobbles on its stem; a sniff and a sheepish smile")
    idle_start(c)
    for f, k in ((4, 0.4), (12, 0.7), (22, 1.0)):
        head(c, f, down=-8.0 * k)
        body(c, f, lean=-4.0 * k)
        lids(c, f, up=0.5 * k, low=0.3 * k, tilt=-4.0)
        mouth(c, f, shape=O, open_=0.3 * k)
        leaf_pose(c, f, "perky", k=0.8 * k)
    squash_track(c, [(0, 1.0, "ease"), (22, 1.04, "ease"), (26, 0.93, "snap"), (32, 1.02, "ease"),
                     (40, 1.0, "ease")])
    head(c, 26, down=14.0, i="snap")
    body(c, 26, lean=8.0, i="snap")
    lids(c, 25, up=1.0, shape=CLOSED, tilt=6.0)
    mouth(c, 26, shape=OPEN_SMILE, open_=0.8)
    leaf_pose(c, 27, "fan", k=0.8, i="out")
    stem(c, 26, lean=16.0, i="snap")
    bud(c, 26, nod=20.0, i="snap")
    stem(c, 34, lean=-4.0)
    bud(c, 34, nod=-6.0)
    stem(c, 44)
    bud(c, 44)
    head(c, 36, down=0.0)
    body(c, 36, lean=0.0)
    leaf_pose(c, 40, "rest")
    arm(c, "L", 26, raise_=26.0, fwd=10.0, elbow=30.0, wrist=0.0, i="snap")
    arm(c, "R", 26, raise_=26.0, fwd=10.0, elbow=30.0, wrist=0.0, i="snap")
    relaxed_arms(c, 38)
    lids(c, 36, up=0.2, low=0.1, shape=OPEN)
    mouth(c, 40, shape=FLAT, width=0.1)
    head(c, 44, down=0.0, layer="sniff")
    head(c, 46, down=-4.0, i="out", layer="sniff")
    head(c, 50, down=0.0, layer="sniff")
    mouth(c, 52, shape=SMILE, width=0.5)
    fx(c, 46, blush=0.45)
    fx(c, 64, blush=0.12)
    c.event("sneeze", 26)
    follow(c, plant=1.3, leaves_=1.3, limbs=0.4)
    return c


def idle_peek():
    c = Clip("idle_peek", 84, False, 2, "S B F",
             "Looking out for something: a mitten shading its eyes, up on its toes it peers one way, then the other, "
             "its bud turning with it like a little periscope; nothing there, a shrug of its leaves")
    idle_start(c)
    shade = dict(root=shoulder_at(30.0, 0.38), pole=(0.8, 0.2, -0.5), hand=(-0.7, -0.1, 0.3), thumb=(0.0, -1.0, 0.0),
                 clamp=True, fingers_="open")
    arm_to(c, "L", 10, (0.10, -0.30, 0.42), **shade)
    arm_to(c, "L", 60, (0.10, -0.30, 0.42), **shade)
    relaxed_arms(c, 70)
    tiptoe(c, 0, 0.0)
    tiptoe(c, 12, 16.0)
    tiptoe(c, 60, 16.0)
    tiptoe(c, 68, 0.0)
    look(c, 14, -0.7, 0.2, turn=-18.0, tilt=-3.0)
    bud(c, 0, turn=0.0)
    bud(c, 18, turn=-26.0, tilt=-8.0)
    body(c, 20, turn=-8.0, tilt=-4.0)
    look(c, 38, 0.75, 0.2, turn=18.0, tilt=3.0)
    bud(c, 42, turn=26.0, tilt=8.0)
    body(c, 44, turn=8.0, tilt=4.0)
    look(c, 62, 0.0, 0.0, turn=0.0, tilt=0.0)
    bud(c, 66, turn=0.0, tilt=0.0)
    body(c, 66, turn=0.0, tilt=0.0)
    lids(c, 14, up=0.3, low=0.2, tilt=-3.0)
    lids(c, 62, up=0.08, low=0.0, tilt=0.0)
    mouth(c, 14, shape=FLAT, width=0.0)
    # the shrug of its leaves
    leaf_pose(c, 64, "rest")
    leaf_pose(c, 68, "perky", k=1.3, i="out")
    leaf_pose(c, 76, "rest")
    squash_track(c, [(0, 1.0, "ease"), (64, 1.0, "ease"), (68, 1.03, "out"), (76, 1.0, "ease")])
    mouth(c, 68, shape=SMILE, width=0.3)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.3)
    return c


def idle_hop():
    c = Clip("idle_hop", 36, False, 2, "S Q",
             "A tiny happy hop: a crouch, up it pops with the leaves flapping up and the mittens out, lands with a "
             "bob and a little shimmy of its leaves")
    idle_start(c)
    squash_track(c, [(0, 1.0, "ease"), (6, 0.94, "ease"), (8, 1.06, "snap"), (17, 1.0, "ease"), (19, 0.93, "out"),
                     (24, 1.02, "ease"), (30, 1.0, "ease")])
    jump(c, 8, 13, 19, 0.10)
    plant_both(c, 7, w=1.0)
    plant_both(c, 9, w=0.0)
    plant_both(c, 18, w=0.0)
    plant_both(c, 19, w=1.0, off=(0, 0, 0))
    legs(c, 9)
    legs(c, 13, kick=-8.0, out=6.0, foot_up=-26.0)
    legs(c, 18)
    leaf_pose(c, 6, "droop", k=0.2)
    leaf_pose(c, 10, "fan", k=0.7, i="out")
    leaf_pose(c, 19, "droop", k=0.3)
    leaf_pose(c, 24, "perky", k=0.8)
    leaf_pose(c, 32, "rest")
    for side in ("L", "R"):
        arm(c, side, 10, raise_=44.0, fwd=6.0, elbow=24.0, wrist=0.0, i="out")
    relaxed_arms(c, 22)
    joy(c, 8)
    sunny(c, 32)
    c.event("jump", 8)
    c.event("land", 19)
    follow(c, plant=1.2, leaves_=1.2, limbs=0.4)
    return c


def idle_hum():
    c = Clip("idle_hum", 120, False, 2, "S F",
             "Humming with its eyes closed: a slow sway from foot to foot, the leaves swaying after it like a little "
             "dance, the bud bobbing in time; one eye peeks open to see if you listened, and a pleased smile")
    idle_start(c)
    for k, f in enumerate(range(10, 100, 15)):
        a = 1.0 if k % 2 == 0 else -1.0
        body(c, f, tilt=4.0 * a, turn=3.0 * a, i="smooth")
        head(c, f, tilt=-2.0 * a, i="smooth")
        leaf(c, "L", f, lift=6.0 + 6.0 * a, roll=4.0, i="smooth")
        leaf(c, "R", f, lift=6.0 - 6.0 * a, roll=4.0, i="smooth")
        bud(c, f, tilt=8.0 * a, i="smooth")
        step_up(c, "L" if a > 0 else "R", f - 2, f + 8, h=0.012)
    body(c, 106, tilt=0.0, turn=0.0)
    head(c, 106, tilt=0.0)
    leaf_pose(c, 108, "rest")
    bud(c, 108)
    lids(c, 8, up=1.0, shape=CLOSED)
    mouth(c, 8, shape=O, open_=0.12, width=-0.2)
    for f in range(20, 96, 15):
        mouth(c, f, shape=O, open_=0.08, width=-0.2, i="smooth")
        mouth(c, f + 7, shape=O, open_=0.16, width=-0.3, i="smooth")
    lids(c, 92, up=1.0, shape=CLOSED, side="L")
    lids(c, 96, up=0.3, low=0.1, shape=OPEN, side="L")
    gaze(c, 96, 0.3, 0.0)
    lids(c, 106, up=0.9, shape=HAPPY)
    mouth(c, 104, shape=SMILE, width=0.75)
    lids(c, 116, up=0.08, shape=OPEN)
    gaze(c, 116, 0.0, 0.0)
    fx(c, 100, blush=0.4)
    fx(c, 118, blush=0.12)
    relaxed_arms(c, 60)
    follow(c, plant=0.9, leaves_=0.8, limbs=0.3)
    return c


def idle_trip():
    c = Clip("idle_trip", 78, False, 2, "S B",
             "Trips over nothing: a stumble forward, the pot tipping and the arms out to catch itself, the leaves "
             "flung forward; it rights itself with a wobble, glances round, blushing, and whistles as if nothing "
             "happened")
    idle_start(c)
    c.plant("L", 8, w=1.0, off=(0, 0, 0))
    c.plant("L", 12, w=1.0, off=(0.02, -0.05, 0.025))
    c.plant("L", 17, w=1.0, off=(0.02, -0.08, 0.0))
    c.plant("L", 40, w=1.0, off=(0.02, -0.08, 0.0))
    c.plant("L", 48, w=1.0, off=(0.0, -0.02, 0.02))
    c.plant("L", 52, w=1.0, off=(0, 0, 0))
    body(c, 10, lean=4.0)
    body(c, 16, lean=18.0, z=-0.01, i="in")
    body(c, 22, lean=9.0, tilt=-5.0)
    body(c, 28, lean=-3.0, tilt=3.0)
    body(c, 34, lean=1.0, tilt=0.0)
    head(c, 16, down=10.0)
    head(c, 26, down=-4.0)
    head(c, 34, down=0.0)
    for side in ("L", "R"):
        arm(c, side, 16, raise_=60.0, fwd=40.0, elbow=10.0, wrist=0.0, i="out")
    relaxed_arms(c, 30)
    leaf_pose(c, 10, "rest")
    leaf_pose(c, 16, {"L": (-20, 30, 0), "R": (-20, 30, 0), "B": (30, 0, 0)}, i="out")
    leaf_pose(c, 26, "perky", k=0.6)
    leaf_pose(c, 34, "rest")
    stem(c, 16, lean=20.0, i="out")
    stem(c, 26, lean=-6.0)
    stem(c, 34)
    lids(c, 14, up=0.0, shape=WIDE)
    mouth(c, 14, shape=O, open_=0.5)
    # a look round and a whistle
    look(c, 38, -0.6, 0.0, turn=-10.0)
    look(c, 50, 0.6, 0.0, turn=10.0)
    look(c, 62, 0.0, 0.4, turn=0.0, tilt=4.0)
    lids(c, 36, up=0.2, low=0.15, shape=OPEN)
    mouth(c, 44, shape=POUT, open_=0.2, width=-0.4)
    mouth(c, 70, shape=SMILE, width=0.4)
    fx(c, 36, blush=0.7)
    fx(c, 74, blush=0.15)
    head(c, 72, tilt=0.0, layer="look")
    bud(c, 44, tilt=0.0)
    bud(c, 54, tilt=10.0, i="smooth")
    bud(c, 64, tilt=-6.0, i="smooth")
    bud(c, 72, tilt=0.0)
    follow(c, plant=1.2, leaves_=1.2, limbs=0.4)
    return c


def idle_balance():
    c = Clip("idle_balance", 90, False, 2, "S B",
             "Balancing on one foot: the other foot lifted, the arms and the leaves out wide for balance, a wobble "
             "one way and the other, the bud tipping as a counterweight; down again, a proud little nod")
    idle_start(c)
    c.plant("R", 0, w=1.0, off=(0, 0, 0))
    c.plant("R", 10, w=1.0, off=(0, 0, 0))
    c.plant("R", 13, w=1.0, off=(0.0, -0.004, 0.02))
    c.plant("R", 16, w=0.0)
    c.plant("R", 66, w=0.0)
    c.plant("R", 72, w=1.0, off=(0, 0, 0))
    leg(c, "R", 0)
    leg(c, "R", 12)
    leg(c, "R", 16, kick=20.0, out=24.0, lift=0.03, foot_up=-20.0)
    leg(c, "R", 66, kick=20.0, out=24.0, lift=0.03, foot_up=-20.0)
    leg(c, "R", 72)
    body(c, 14, tilt=5.0, x=0.02)
    for k, f in enumerate(range(20, 64, 11)):
        a = 1.0 if k % 2 == 0 else -1.0
        body(c, f, tilt=5.0 + 4.0 * a, x=0.02, i="smooth")
        bud(c, f, tilt=-14.0 * a, i="smooth")
        leaf(c, "L", f, lift=-4.0 - 7.0 * a, swing=10.0, roll=-6.0, i="smooth")
        leaf(c, "R", f, lift=-10.0 + 8.0 * a, swing=10.0, roll=10.0, i="smooth")
    body(c, 72, tilt=0.0, x=0.0)
    bud(c, 72, tilt=0.0)
    leaf_pose(c, 10, "rest")
    leaf_pose(c, 74, "rest")
    # its mittens up for balance, elbows bent, one higher then the other with each wobble: never held out level
    for side in ("L", "R"):
        arm(c, side, 16, raise_=52.0, fwd=30.0, elbow=78.0, wrist=-18.0)
        arm(c, side, 64, raise_=52.0, fwd=30.0, elbow=78.0, wrist=-18.0)
        fingers(c, side, 16, "spread")
    for k, f in enumerate(range(20, 64, 11)):
        a = 1.0 if k % 2 == 0 else -1.0
        arm(c, "L", f, raise_=52.0 - 14.0 * a, fwd=30.0, elbow=78.0 + 10.0 * a, wrist=-18.0, i="smooth")
        arm(c, "R", f, raise_=52.0 + 14.0 * a, fwd=30.0, elbow=78.0 - 10.0 * a, wrist=-18.0, i="smooth")
    relaxed_arms(c, 74)
    lids(c, 16, up=0.2, low=0.1, tilt=-2.0)
    mouth(c, 16, shape=FLAT, width=-0.1)
    mouth(c, 72, shape=SMILE, width=0.7)
    lids(c, 74, up=0.9, shape=HAPPY)
    lids(c, 86, up=0.08, shape=OPEN)
    nod(c, 76, amp=7.0, dur=8)
    follow(c, plant=1.0, leaves_=0.9, limbs=0.3)
    return c


def idle_slow_blink():
    c = Clip("idle_slow_blink", 54, False, 2, "L S B F",
             "A slow, fond blink at you: it turns to you, its eyes close slowly and open again, its leaves relaxing "
             "open, a soft blush and a warm smile")
    idle_start(c)
    look(c, 2, 0.0, 0.1, turn=0.0, tilt=4.0)
    lids(c, 8, up=0.08)
    lids(c, 22, up=1.0, shape=HAPPY, i="smooth")
    lids(c, 34, up=1.0, shape=HAPPY)
    lids(c, 46, up=0.08, shape=OPEN, i="smooth")
    mouth(c, 16, shape=SMILE, width=0.85)
    leaf_pose(c, 10, "rest")
    leaf_pose(c, 28, "spread", k=0.6, i="smooth")
    leaf_pose(c, 48, "rest")
    fx(c, 16, blush=0.12)
    fx(c, 28, blush=0.55, i="smooth")
    fx(c, 50, blush=0.15)
    squash_track(c, [(0, 1.0, "ease"), (26, 1.012, "smooth"), (46, 1.0, "smooth")])
    follow(c, plant=0.8, leaves_=0.8, limbs=0.3)
    return c


def idle_check_time():
    c = Clip("idle_check_time", 72, False, 2, "S B F",
             "A meeting soon: it lifts its mitten and looks at it as at a watch, the bud bending over to look too; "
             "eyes wide, a look at you, a little earnest nod")
    idle_start(c)
    watch = dict(root=shoulder_at(25.0, 0.36), pole=(0.7, 0.3, -0.6), hand=(-0.6, -0.4, 0.4),
                 thumb=(0.0, -0.6, 0.8), clamp=True, fingers_="relaxed")
    arm_to(c, "L", 14, (0.20, -0.32, 0.33), **watch)
    arm_to(c, "L", 44, (0.20, -0.32, 0.33), **watch)
    relaxed_arms(c, 56)
    head(c, 16, down=10.0, tilt=6.0)
    bud(c, 0, nod=0.0)
    bud(c, 20, nod=24.0, tilt=10.0)
    stem(c, 20, lean=8.0, tilt=6.0)
    gaze(c, 14, 0.5, -0.6)
    lids(c, 28, up=0.0, low=0.0, shape=WIDE)
    mouth(c, 28, shape=O, open_=0.4)
    look(c, 36, 0.0, 0.1, turn=0.0, tilt=0.0)
    head(c, 40, down=0.0, tilt=0.0)
    bud(c, 42, nod=0.0, tilt=0.0)
    stem(c, 42)
    nod(c, 50, amp=8.0, dur=9)
    lids(c, 48, up=0.08, shape=OPEN)
    mouth(c, 50, shape=SMILE, width=0.4)
    leaf_pose(c, 26, "rest")
    leaf_pose(c, 30, "perky", k=1.2, i="out")
    leaf_pose(c, 44, "rest")
    follow(c, plant=1.0, leaves_=1.0, limbs=0.3)
    return c


def come_back_tada():
    c = Clip("come_back_tada", 40, False, 2, "S Q",
             "Ta-da! back from hiding: a bob and the mittens flung up and out, the leaves fanned up like jazz hands, "
             "a beaming face; a little bow of its bud")
    idle_start(c)
    squash_track(c, [(0, 1.0, "ease"), (5, 0.95, "ease"), (9, 1.05, "snap"), (16, 1.0, "ease")])
    for side in ("L", "R"):
        arm(c, side, 9, raise_=130.0, fwd=16.0, elbow=22.0, wrist=-12.0, i="snap")
        fingers(c, side, 9, "spread")
        arm(c, side, 28, raise_=124.0, fwd=16.0, elbow=26.0, wrist=-10.0)
    relaxed_arms(c, 38)
    leaf_pose(c, 5, "droop", k=0.2)
    leaf_pose(c, 9, "fan", k=1.0, i="snap")
    leaf_shiver(c, 12, 26, amp=6.0)
    leaf_pose(c, 30, "fan", k=0.8)
    leaf_pose(c, 38, "rest")
    bud(c, 26, nod=0.0)
    bud(c, 30, nod=26.0, i="out")
    bud(c, 36, nod=0.0)
    head(c, 9, down=-8.0, i="snap")
    head(c, 30, down=6.0)
    head(c, 38, down=0.0)
    joy(c, 9, open_=0.55)
    sunny(c, 36)
    fx(c, 9, blush=0.4, glow=0.3, i="snap")
    fx(c, 38, blush=0.12, glow=0.0)
    c.event("tada", 9)
    follow(c, plant=1.1, leaves_=1.0, limbs=0.4)
    return c


def hide_burrow():
    c = Clip("hide_burrow", 30, False, 1, "S",
             "Into the floor like a plant into its earth: a crouch with a mischievous grin, a hop (the "
             "behaviour's) with its mittens up hugging its rim, and it sinks straight down, the pot first, its "
             "leaves last, folded up like a closing plant")
    idle_start(c)
    squash_track(c, [(0, 1.0, "ease"), (8, 0.94, "ease"), (10, 1.05, "snap"), (15, 1.02, "ease")])
    body(c, 8, lean=3.0, z=-0.008)
    plant_both(c, 0, w=1.0)
    plant_both(c, 9, w=1.0)
    plant_both(c, 11, w=0.0)
    legs(c, 11)
    legs(c, 16, kick=-4.0, foot_up=-30.0)
    legs(c, 30, kick=-4.0, foot_up=-30.0)
    body(c, 12, lean=-2.0, z=0.0, i="out")
    hands_on_rim(c, 13)
    hands_on_rim(c, 30)
    body(c, 0, z=0.0, layer="plunge")
    body(c, 15, z=0.0, layer="plunge", i="in")
    # sunk to where its folded leaves still stick out, as they do when it peeks: played backwards to pop out of a
    # peek, it rises from there without a dip
    body(c, 30, z=-0.25, layer="plunge", i="in")
    leaf_pose(c, 8, "rest")
    leaf_pose(c, 12, "perky", k=1.0)
    leaf_pose(c, 24, "fold", k=0.8)
    leaf_pose(c, 30, "fold", k=0.9)
    lean_light(c, 14, 0.0, 0.0, held=1.0)
    mouth(c, 4, shape=SMILE, width=0.9, i="const")
    lids(c, 4, up=0.35, low=0.1, tilt=-4.0)
    lids(c, 14, up=1.0, shape=CLOSED)
    c.event("tap", 8)
    follow(c, plant=1.0, leaves_=0.6, limbs=0.0)
    return c


def hide_dive():
    c = Clip("hide_dive", 24, False, 1, "S",
             "Off the side edge: a little hop backwards round it, the mittens hugging its rim, the leaves folding "
             "up as it goes")
    idle_start(c)
    body(c, 0, z=0.0, tilt=0.0)
    body(c, 6, z=-0.01, tilt=4.0)
    body(c, 10, z=0.0, tilt=-14.0, i="snap")
    body(c, 24, z=0.0, tilt=-34.0)
    squash_track(c, [(0, 1.0, "ease"), (6, 0.94, "ease"), (9, 1.05, "snap"), (16, 1.0, "ease")])
    jump(c, 8, 13, 24, 0.06)
    plant_both(c, 0, w=1.0)
    plant_both(c, 7, w=1.0)
    plant_both(c, 9, w=0.0)
    legs(c, 8)
    legs(c, 14, out=14.0, kick=8.0, foot_up=-20.0)
    legs(c, 24, out=16.0, kick=10.0, foot_up=-20.0)
    hands_on_rim(c, 10)
    hands_on_rim(c, 24)
    leaf_pose(c, 6, "rest")
    leaf_pose(c, 20, "fold", k=0.8)
    lean_light(c, 10, 0.0, 0.0, held=1.0)
    mouth(c, 4, shape=SMILE, width=0.9, i="const")
    lids(c, 4, up=0.35, low=0.1, tilt=-4.0)
    c.event("tap", 8)
    follow(c, plant=1.0, leaves_=0.8, limbs=0.0)
    return c


PEEK_LIFT = 0.32       # in the floor, its rim just under it when it peeks least: only its leaves and bud show


def peek_loop():
    c = Clip("peek_loop", 120, True, 1, "L S B",
             "Sunk into the floor like a plant in the earth: only its leaves and its bud stick out (it rides 0.32 m "
             "up in the floor), the leaves swaying as in a breeze, the bud turning round like a periscope; risen to "
             "look, its eyes over the floor, its mittens on its rim")
    plant_both(c, 0, w=0.0)
    body(c, 0, z=PEEK_LIFT, layer="lift")
    for f, a in ((0, -3.0), (30, 3.0), (60, 4.0), (90, -3.0)):
        body(c, f, tilt=a, turn=1.5 * a, i="smooth")
        head(c, f, turn=2.0 * a, down=-3.0, i="smooth")
    for f, t, n in ((0, -22.0, -10.0), (30, 24.0, -6.0), (60, 26.0, 4.0), (90, -20.0, -8.0)):
        bud(c, f, turn=t, tilt=0.4 * t, nod=n, i="smooth")
    for f, a in ((0, 1.0), (20, -1.0), (40, 1.0), (60, -1.0), (80, 1.0), (100, -1.0), (120, 1.0)):
        leaf_pose(c, f, {"L": (18 + 6 * a, 4, 6), "R": (18 - 6 * a, 4, 6), "B": (12, 3 * a, 0)}, i="smooth")
    stem(c, 0, lean=-4.0)
    for f, x in ((0, -0.6), (22, -0.6), (32, 0.65), (50, 0.65), (58, 0.0), (68, 0.0), (80, 0.7), (100, -0.6)):
        gaze(c, f, x, 0.35, i="smooth")
    gaze(c, 0, pupil=1.0)
    lids(c, 0, up=0.1, low=0.05, shape=OPEN)
    blink(c, 40, base=0.1)
    blink(c, 104, base=0.1)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.5)
    for side in ("L", "R"):
        arm_to(c, side, 0, (0.170, -0.192, 0.516 + PEEK_LIFT), root=shoulder_at(30.0, 0.40), pole=(1.0, 0.1, 0.2),
               hand=(-0.35, -0.25, 1.0), thumb=(-0.2, -1.0, -0.2), body=dict(z=PEEK_LIFT), clamp=True,
               fingers_="grip")
    for f0 in (10, 70):
        for k, n in enumerate(("pinky", "middle", "index")):
            c.k("%s_L" % n, f0 + 2 * k, rot=(0, 0, 0), i="smooth", layer="drum")
            c.k("%s_L" % n, f0 + 2 * k + 2, rot=(-24.0, 0, 0), i="smooth", layer="drum")
            c.k("%s_L" % n, f0 + 2 * k + 4, rot=(0, 0, 0), i="smooth", layer="drum")
    fx(c, 0, blush=0.15, glow=0.0, wet=0.0)
    follow(c, plant=0.6, leaves_=0.5, limbs=0.0)
    return c


def peek_side_loop():
    c = Clip("peek_side_loop", 90, True, 1, "L S B",
             "Round a side edge (on its left): its near leaf comes round first, held out level past the edge like "
             "a hand feeling the air, then one curious eye; a mitten on the edge, the bud leaning out to look, a "
             "slow blink")
    stand(c)
    osc(c, "cog", "rot", 1, 2.0, 45, base=20.0, layer="bob")
    body(c, 0, turn=6.0, z=0.0, x=0.08)
    body(c, 45, turn=6.0, z=0.004, x=0.08)
    body(c, 90, turn=6.0, z=0.0, x=0.08)
    head(c, 0, tilt=6.0, turn=10.0)
    head(c, 90, tilt=6.0, turn=10.0)
    relaxed_arms(c, 0)
    arm_to(c, "L", 0, (0.34, -0.10, 0.44), root=shoulder(0.0, 0.05, 0.0), pole=(0.4, 0.3, -0.8),
           hand=(0.2, -0.2, 1.0), thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="grip")
    relaxed_arms(c, 90)
    arm_to(c, "L", 90, (0.34, -0.10, 0.44), root=shoulder(0.0, 0.05, 0.0), pole=(0.4, 0.3, -0.8),
           hand=(0.2, -0.2, 1.0), thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="grip")
    for f, x in ((0, 0.55), (40, 0.4), (60, 0.65), (90, 0.55)):
        gaze(c, f, x, 0.1, i="smooth")
    gaze(c, 0, pupil=1.1)
    lids(c, 0, up=0.1, low=0.05, shape=OPEN)
    blink(c, 28, base=0.1, dur=8)
    blink(c, 72, base=0.1, dur=8)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.5)
    # the near leaf round the edge first, perked up and leaning out past it
    leaf_pose(c, 0, {"L": (-12, 10, -22), "R": (4, 0, 0), "B": (10, 10, 0)})
    leaf_pose(c, 90, {"L": (-12, 10, -22), "R": (4, 0, 0), "B": (10, 10, 0)})
    osc(c, "leaf_L_02", "rot", 1, 5.0, 45, layer="sway")
    bud(c, 0, tilt=14.0, turn=10.0)
    bud(c, 90, tilt=14.0, turn=10.0)
    stem(c, 0, tilt=10.0)
    stem(c, 90, tilt=10.0)
    fx(c, 0, blush=0.2, glow=0.0, wet=0.0)
    return c


ANTICS = [idle_stretch, idle_wave, idle_sneeze, idle_peek, idle_hop, idle_hum, idle_trip, idle_balance,
          idle_slow_blink, idle_check_time, come_back_tada, hide_burrow, hide_dive, peek_loop, peek_side_loop]
