"""Melow's version of the jelly's first 30 clips: same names, lengths, loops and layers, acted as a cool melon."""

import math

import melow_spec as S

from melow_clips import (CHEW, CLOSED, DIZZY, FLAT, HAPPY, O, OPEN, OPEN_SMILE, POUT, SMILE, SPARKLE,  # noqa: F401
                         WIDE, WOBBLY, YAWN, Clip, arm, arm_rest, arm_to, arms, arms_rest, asleep_face, blink, body,
                         attach, brow_raise, brows, bridge_point, chill, decay, finger_gun, fingers, floor_z, follow, front, fx,
                         gaze, glasses, hand_by_head, hand_on_hip, hands, hands_behind_back, hands_behind_head, head, hop, jump, leaf,
                         leaf_flick, leg, legs, juice_at_mouth, lens, lids, look, lounge_pose, mouth, nod, osc, plant_both, push_glasses,
                         relaxed_arms, rest_face, shoulder, shoulder_at, snap_fingers, squash, squash_track, stance,
                         stand, stem, ting, tiptoe, toe_tap)
from melow_clips import PUSH_HAND, PUSH_THUMB  # noqa: E402  (the hand that pushes its glasses up)
from melow_clips_walk import walk_waddle  # noqa: E402  (its stroll: melow_clips_walk.py)
from melow_clips_dance import dance_loop  # noqa: E402  (its dance: melow_clips_dance.py)


def idle_breathe():
    c = Clip("idle_breathe", 90, True, 1, "L S B F M",
             "Chilling: the weight on one foot, leaning back a touch, a slow deep breath that swells the melon, the "
             "head nodding to a beat only it hears, a toe tapping it; the leaf sways, one brow lifts")
    stand(c)
    body(c, 0, tilt=-3.0, lean=-3.0, x=0.006)
    squash(c, 0, 1.0, i="smooth")
    squash(c, 40, 1.022, i="smooth")
    squash(c, 70, 0.996, i="smooth")
    squash(c, 90, 1.0, i="smooth")
    head(c, 0, tilt=4.0, down=-2.0)
    # the beat: a lazy nod every 30 frames, the toe tapping with it
    for f0 in (0, 30, 60):
        head(c, f0, down=0.0, i="smooth", layer="nod")
        head(c, f0 + 6, down=3.5, i="smooth", layer="nod")
        head(c, f0 + 16, down=0.0, i="smooth", layer="nod")
        toe_tap(c, "L", f0, 16.0)
    hand_on_hip(c, "R", 0)
    arm(c, "L", 0, raise_=8.0, fwd=-6.0, elbow=16.0, wrist=10.0)
    fingers(c, "L", 0, "relaxed")
    osc(c, "arm_L_01", "rot", 1, 1.6, 90, phase=0.3)
    chill(c, 0)
    brows(c, 0, side="L", layer="raise")
    brows(c, 52, side="L", layer="raise")
    brows(c, 56, up=0.9, tilt=-6.0, side="L", i="out", layer="raise")
    brows(c, 72, up=0.0, tilt=0.0, side="L", layer="raise")
    glasses(c, 0, 0.0)
    gaze(c, 0, 0.05, 0.0, pupil=1.0)
    fx(c, 0, blush=0.15, sheen=0.0)
    lens(c, 0, glint=0.0, see=0.0)
    follow(c, stem_gain=0.8, limb_gain=0.4)
    return c


def idle_lookaround():
    c = Clip("idle_lookaround", 72, False, 2, "S B F",
             "Checks the scene: a lazy turn one way, the glasses slid down a little to look over them, the other "
             "way, a brow up at something; a finger pushes the glasses home and a little nod: all good")
    stand(c)
    rest_face(c)
    stance(c, 0)
    relaxed_arms(c, 0)
    for f, x, turn, tilt in ((4, -0.7, -16.0, -3.0), (26, 0.7, 16.0, 4.0), (46, 0.1, 2.0, 2.0)):
        look(c, f, x, 0.15, turn=turn, tilt=tilt, lag=5)
    head(c, 18, turn=-16.0, tilt=-3.0, layer="look")
    head(c, 40, turn=16.0, tilt=4.0, layer="look")
    head(c, 56, turn=0.0, tilt=0.0, layer="look")
    body(c, 10, turn=-5.0, tilt=-3.0, lean=-3.0, x=0.006)
    body(c, 32, turn=5.0, tilt=-3.0, lean=-3.0, x=0.006)
    body(c, 56, turn=0.0, tilt=-3.0, lean=-3.0, x=0.006)
    glasses(c, 0, 0.0)
    glasses(c, 8, 0.45)
    glasses(c, 40, 0.45)
    brow_raise(c, 30, side="R", up=1.0, dur=16)
    lids(c, 8, up=0.25, low=0.1, i="ease")
    blink(c, 22, base=0.25)
    # the push home: a finger on the bridge, up, away
    push_glasses(c, "L", 44, 0.45, head_rot=(0.0, 4.0, 16.0))
    glasses(c, 47, 0.45)
    push_glasses(c, "L", 51, 0.0, head_rot=(0.0, 1.0, 6.0), i="out")
    glasses(c, 51, 0.0, i="out")
    c.event("glasses_push", 50)
    relaxed_arms(c, 60)
    nod(c, 58, amp=6.0)
    chill(c, 60)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def roll_loop():
    c = Clip("roll_loop", 16, True, 1, "S Q",
             "A melon rolls well: tucked into a ball, one hand holding its glasses on, the other arm and the legs "
             "tucked, the leaf pressed flat, a calm smile; the runtime spins it (r = 0.31 m), the clip a little "
             "bump each half turn")
    plant_both(c, 0, w=0.0)
    push_glasses(c, "L", 0, 0.0, head_rot=(10.0, 0.0, 0.0))
    arm_to(c, "R", 0, (0.20, -0.28, 0.30), root=shoulder_at(30.0, 0.40), pole=(0.6, 0.2, -0.6), hand=(-0.6, -0.2, 0.3),
           thumb=(0.0, 0.0, 1.0), clamp=True, fingers_="fist")
    legs(c, 0, kick=40.0, out=-6.0, lift=0.05, foot_up=-30.0)
    head(c, 0, down=10.0)
    leaf(c, 0, lift=24.0, swing=-20.0)
    stem(c, 0, lean=-10.0)
    squash(c, 0, 0.97, i="smooth")
    squash(c, 4, 0.99, i="smooth")
    squash(c, 8, 0.97, i="smooth")
    squash(c, 12, 0.99, i="smooth")
    glasses(c, 0, 0.0)
    lids(c, 0, up=1.0, low=0.0, shape=CLOSED)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.5)
    brows(c, 0, up=0.2, tilt=-2.0)
    gaze(c, 0, 0.0, 0.0)
    fx(c, 0, blush=0.25, sheen=0.0)
    lens(c, 0, glint=0.0, see=0.0)
    return c


def dizzy():
    c = Clip("dizzy", 45, False, 2, "S Q B",
             "Woozy after a hard landing: the melon wobbles round, the glasses knocked crooked, the brows "
             "wobbling, the leaf flopping; a shake, a hand straightens the glasses, and it is cool again")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    glasses(c, 4, 0.5, tilt=-6.0, i="out")
    glasses(c, 30, 0.5, tilt=-6.0)
    for f, rx, ry in ((0, 0.0, 0.0), (5, 5.0, 8.0), (11, -2.0, 11.0), (17, -6.0, 0.0), (23, 0.0, -10.0),
                      (29, 4.0, -3.0), (32, 0.0, 0.0)):
        body(c, f, lean=0.6 * rx, tilt=0.6 * ry, i="smooth")
        head(c, f + 2, down=rx, tilt=ry * 1.1, i="smooth")
    osc(c, "crown", "rot", 2, 10.0, 6, f0=32, f1=41, env=decay(32, 10), layer="shake")
    c.k("crown", 0, rot=(0, 0, 0), layer="shake")
    lids(c, 4, shape=DIZZY, up=0.0, low=0.0, i="const")
    lids(c, 34, shape=OPEN, up=0.35, low=0.08, i="const")
    for f, a in ((4, 1.0), (10, -1.0), (16, 1.0), (22, -1.0), (28, 1.0)):
        brows(c, f, up=0.4 * a, tilt=8.0 * a, side="L", i="smooth")
        brows(c, f, up=-0.4 * a, tilt=-8.0 * a, side="R", i="smooth")
    brows(c, 33, up=-0.15, tilt=-4.0)
    mouth(c, 4, shape=WOBBLY, open_=0.15, width=0.0, i="const")
    mouth(c, 36, shape=SMILE, open_=0.0, width=0.4, i="const")
    # the hand straightens the glasses
    # (by the frame's outer end, the hand beside it: not on the lens)
    side = dict(root=shoulder_at(30.0, 0.48), pole=(0.8, 0.1, -0.6), hand=(-0.8, 0.05, 0.6), thumb=(0.0, -1.0, 0.1),
                clamp=True, fingers_="pinch")
    arm_to(c, "L", 31, bridge_point(0.5, (4.0, -3.3, 0.0), off=(0.235, 0.03, -0.015)), **side)
    arm_to(c, "L", 36, bridge_point(0.0, off=(0.235, 0.03, -0.015)), **side)
    glasses(c, 36, 0.0, tilt=0.0)
    relaxed_arms(c, 43)
    stance(c, 44)
    leaf(c, 0, lift=0.0)
    leaf(c, 6, lift=-20.0, swing=10.0)
    leaf(c, 30, lift=-20.0, swing=10.0)
    leaf(c, 40, lift=0.0)
    follow(c, stem_gain=1.3, limb_gain=0.6)
    return c


def sleep_enter():
    c = Clip("sleep_enter", 60, False, 1, "S B M",
             "Kicks back for a nap: leans back as into a deck chair, laces its hands behind its head, stretches its "
             "legs out and crosses them; the glasses slide down a little and its eyes close over the frame with a "
             "contented sigh")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    body(c, 10, lean=-8.0, tilt=0.0)
    # (the hands up by its head in front, then laced behind it: not spread out round its sides and flipped up)
    for s in ("L", "R"):
        hand_by_head(c, s, 13)
    hands_behind_head(c, 22)
    plant_both(c, 0, w=1.0)
    plant_both(c, 20, w=1.0)
    legs(c, 20)
    lounge_pose(c, 38, i="in", k=1.0)
    squash(c, 38, 0.95, i="out")
    squash(c, 44, 1.0)
    lounge_pose(c, 60)
    plant_both(c, 23, w=0.0)
    lids(c, 0, up=0.35)
    lids(c, 30, up=0.6, low=0.1)
    glasses(c, 44, 0.55)
    lids(c, 46, up=0.8)
    lids(c, 50, up=0.55)
    lids(c, 56, up=1.0, i="in")
    lids(c, 58, up=1.0, shape=CLOSED, i="const")
    asleep_face(c, 60)
    mouth(c, 40, shape=O, open_=0.25, width=-0.1, i="ease")
    mouth(c, 48, shape=SMILE, open_=0.0, width=0.3)
    brows(c, 40, up=0.3, tilt=2.0)
    fx(c, 60, blush=0.25)
    c.event("dust_puff", 38)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def sleep_loop():
    c = Clip("sleep_loop", 120, True, 1, "B M",
             "Asleep lounging back, hands behind its head, legs crossed, the glasses slid down over shut eyes: two "
             "slow breaths that swell it, a tiny snore at each, a twitch of the foot, the leaf lifting with each "
             "breath")
    lounge_pose(c, 0)
    asleep_face(c, 0)
    for f0 in (0, 60):
        squash(c, f0, 1.0, i="smooth")
        squash(c, f0 + 26, 1.028, i="smooth")
        squash(c, f0 + 42, 1.008, i="smooth")
        mouth(c, f0 + 24, shape=O, open_=0.22, i="smooth")
        mouth(c, f0 + 32, shape=O, open_=0.05, i="smooth")
        mouth(c, f0 + 52, shape=O, open_=0.08, i="smooth")
        leaf(c, f0, lift=0.0, i="smooth", layer="breath")
        leaf(c, f0 + 28, lift=8.0, i="smooth", layer="breath")
        c.event("snore" if f0 == 0 else "snore_2", f0 + 26)
    osc(c, "foot_R", "rot", 0, 10.0, 12, f0=84, f1=96, layer="twitch")
    c.k("foot_R", 0, rot=(0, 0, 0), layer="twitch")
    c.k("foot_R", 84, rot=(0, 0, 0), layer="twitch")
    return c


def sleepy_yawn():
    c = Clip("sleepy_yawn", 60, False, 2, "S B M",
             "A slow, enormous yawn behind a polite fist, the brows up, one arm stretching lazily up; the glasses "
             "slip a little and it leaves them there, eyes heavy over the frame")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    body(c, 10, lean=-6.0, tilt=-4.0)
    body(c, 26, lean=-10.0, tilt=-6.0)
    body(c, 46, lean=-2.0, tilt=-2.0)
    head(c, 10, down=-8.0)
    head(c, 26, down=-14.0, tilt=-4.0)
    head(c, 46, down=4.0, tilt=2.0)
    squash_track(c, [(0, 1.0, "ease"), (24, 1.05, "ease"), (44, 0.98, "ease"), (60, 1.0, "ease")])
    mouth(c, 8, shape=YAWN, open_=0.3)
    mouth(c, 24, shape=YAWN, open_=1.0)
    mouth(c, 40, shape=YAWN, open_=0.6)
    mouth(c, 46, shape=SMILE, open_=0.0, width=0.1)
    # a fist to the mouth, the other arm up and out
    arm_to(c, "R", 14, (0.07, -0.37, 0.33), root=shoulder_at(55.0, 0.44), pole=(0.6, 0.0, -0.8), hand=(0.3, -0.3, 1.0),
           thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="fist")
    arm_to(c, "R", 36, (0.07, -0.37, 0.33), root=shoulder_at(55.0, 0.44), pole=(0.6, 0.0, -0.8), hand=(0.3, -0.3, 1.0),
           thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="fist")
    arm_to(c, "L", 14, (0.42, -0.06, 0.62), root=shoulder(0.0, 0.06, 0.0), pole=(0.5, 0.5, 0.0), clamp=True,
           fingers_="spread")
    arm_to(c, "L", 34, (0.44, -0.04, 0.66), root=shoulder(0.0, 0.07, 0.0), pole=(0.5, 0.5, 0.0), clamp=True,
           fingers_="spread")
    relaxed_arms(c, 50)
    brows(c, 10, up=0.6, tilt=6.0)
    brows(c, 30, up=1.0, tilt=10.0)
    brows(c, 46, up=-0.3, tilt=2.0)
    glasses(c, 30, 0.0)
    glasses(c, 40, 0.4)
    lids(c, 10, up=0.6)
    lids(c, 20, up=1.0, shape=CLOSED, i="const")
    lids(c, 42, up=0.6, shape=OPEN, low=0.15, i="const")
    lids(c, 60, up=0.62, low=0.15)
    fx(c, 26, blush=0.3)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def pet_loop():
    c = Clip("pet_loop", 40, True, 1, "L S Q R B",
             "Enjoying a pat: it leans into the hand, hands behind its head, eyes shut happy (they show through "
             "the lenses), a big easy grin, a blush, the leaf wiggling, a slow sway")
    stand(c)
    body(c, 0, lean=-4.0, tilt=-3.0, i="smooth")
    body(c, 20, lean=-6.0, tilt=3.0, i="smooth")
    head(c, 0, tilt=-5.0, i="smooth")
    head(c, 20, tilt=5.0, i="smooth")
    squash(c, 0, 0.98, i="smooth")
    squash(c, 20, 1.01, i="smooth")
    hands_behind_head(c, 0)
    lids(c, 0, up=0.0, low=0.0, shape=HAPPY)
    lens(c, 0, glint=0.3, see=0.55)
    mouth(c, 0, shape=OPEN_SMILE, open_=0.3, width=0.6)
    brows(c, 0, up=0.35, tilt=3.0)
    fx(c, 0, blush=0.85, sheen=0.4)
    glasses(c, 0, 0.0)
    gaze(c, 0, 0.0, 0.0)
    osc(c, "leaf", "rot", 1, 10.0, 10, layer="wiggle")
    return c


def _held_chill(c, f, i="ease"):
    """Dangling by its stem, cool about it: hands behind its head, legs crossed, the face easy."""
    body(c, f, z=-0.012, lean=-2.0, i=i)
    hands_behind_head(c, f, i=i)
    # crossed at the ankles, the right shin over the left, the toes pointed easy
    leg(c, "L", f, kick=2.0, out=-34.0, foot_up=-26.0, foot_turn=10.0, i=i)
    leg(c, "R", f, kick=20.0, out=-38.0, lift=0.01, foot_up=-30.0, foot_turn=-4.0, i=i)


def grabbed_kick():
    c = Clip("grabbed_kick", 30, False, 1, "P S",
             "Picked up by its stem: a little jolt, the brows up, the feet paddling once; then it shrugs it off and "
             "settles in, hands behind its head, legs crossed: carry on")
    rest_face(c)
    plant_both(c, 0, w=1.0)
    plant_both(c, 2, w=0.0)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    body(c, 0, z=0.0)
    body(c, 3, z=0.02, lean=-4.0, i="snap")
    body(c, 10, z=-0.008, lean=0.0)
    squash(c, 0, 1.0)
    squash(c, 3, 1.08, i="snap")
    squash(c, 10, 1.03)
    squash(c, 30, 1.04)
    for k, f in enumerate((3, 6, 9)):
        s = 1.0 if k % 2 == 0 else -1.0
        leg(c, "L", f, kick=18.0 * s, out=6.0, foot_up=14.0 * s, i="smooth")
        leg(c, "R", f, kick=-18.0 * s, out=6.0, foot_up=-14.0 * s, i="smooth")
    arms(c, 3, raise_=40.0, fwd=10.0, elbow=30.0, i="snap")
    hands(c, 3, "spread", i="snap")
    _held_chill(c, 18, i="out")
    _held_chill(c, 30)
    brows(c, 2, up=1.0, tilt=4.0, i="snap")
    brows(c, 12, up=0.3, tilt=0.0)
    brows(c, 20, up=-0.15, tilt=-5.0)
    lids(c, 2, shape=WIDE, up=0.0, i="const")
    lids(c, 14, shape=OPEN, up=0.35, low=0.08, i="const")
    lens(c, 2, see=0.35, i="snap")
    lens(c, 12, see=0.0)
    mouth(c, 2, shape=O, open_=0.35, i="const")
    mouth(c, 12, shape=SMILE, width=0.3, i="const")
    mouth(c, 22, shape=SMILE, width=0.5)
    nod(c, 22, amp=6.0)
    follow(c, stem_gain=0.6, limb_gain=0.0)
    return c


def grabbed_dangle():
    c = Clip("grabbed_dangle", 60, True, 1, "P S",
             "Hanging by its stem like a ripe melon, totally relaxed: hands behind its head, legs crossed and "
             "swinging lazily, a slow look round, a small 'carry on' nod")
    plant_both(c, 0, w=0.0)
    _held_chill(c, 0)
    squash(c, 0, 1.04)
    osc(c, "leg_L", "rot", 0, 5.0, 60, layer="swing")
    osc(c, "leg_R", "rot", 0, 5.0, 60, phase=0.3, layer="swing")
    head(c, 0, turn=-8.0, tilt=3.0, i="smooth")
    head(c, 30, turn=8.0, tilt=-2.0, i="smooth")
    head(c, 44, down=6.0, turn=8.0, tilt=-2.0, i="smooth")
    head(c, 50, down=0.0, turn=4.0, i="smooth")
    chill(c, 0, smile=0.45)
    glasses(c, 0, 0.0)
    gaze(c, 0, -0.3, 0.0)
    fx(c, 0, blush=0.15, sheen=0.0)
    lens(c, 0, glint=0.0, see=0.0)
    return c


def fall_tumble():
    c = Clip("fall_tumble", 20, True, 1, "S Q M",
             "Falling, and keeping it together: one hand holds its glasses on, the other arm out for balance, the "
             "legs out, the brows up but the smile still there, the leaf flapping in the wind; the runtime spins it")
    plant_both(c, 0, w=0.0)
    push_glasses(c, "L", 0, 0.0)
    arm_to(c, "R", 0, (0.44, -0.10, 0.50), root=shoulder(0.0, 0.05, 0.0), pole=(0.3, 0.5, -0.8), clamp=True,
           fingers_="spread")
    osc(c, "arm_R_01", "rot", 1, 10.0, 10, layer="flap")
    legs(c, 0, out=20.0, kick=6.0, foot_up=-20.0)
    osc(c, "leg_L", "rot", 1, -7.0, 10, layer="flap", phase=1.5)
    osc(c, "leg_R", "rot", 1, 7.0, 10, layer="flap", phase=2.1)
    squash(c, 0, 1.04)
    osc(c, "leaf", "rot", 1, 22.0, 5, layer="flap")
    osc(c, "stem_03", "rot", 1, 12.0, 5, phase=1.0, layer="flap")
    glasses(c, 0, 0.0)
    brows(c, 0, up=1.0, tilt=6.0)
    lids(c, 0, shape=WIDE, up=0.0, low=0.0)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.2)
    gaze(c, 0, 0.0, -0.3, pupil=0.8)
    fx(c, 0, blush=0.2, sheen=0.0)
    lens(c, 0, glint=0.0, see=0.0)
    return c


def land_bounce():
    c = Clip("land_bounce", 24, False, 1, "S Q R F",
             "Lands soft as a skater: a round squash, the arms out level for balance, a little glide on the "
             "spot; up, smoothing its leaf back with a palm, cool")
    stand(c)
    rest_face(c)
    glasses(c, 0, 0.3)
    squash_track(c, [(0, 0.88, "ease"), (5, 1.04, "out"), (10, 0.98, "ease"), (16, 1.0, "ease")])
    body(c, 0, lean=10.0, z=-0.03)
    body(c, 5, lean=-3.0, z=0.0)
    body(c, 12, lean=1.0)
    body(c, 24, lean=-2.0, tilt=-2.0)
    # from fall_brace's hand holding the glasses on: the quick blend in never jumps
    push_glasses(c, "L", 0, 0.3)
    push_glasses(c, "L", 2, 0.3, approach=(0.03, 0.05, 0.02), i="out")    # off the bridge toward you first
    # its hand turned over on its way out, one way round (a half turn the short way either side could take)
    arm_to(c, "L", 3, (0.293, -0.239, 0.509), root=shoulder(0.0, 0.03, 0.0), pole=(0.3, 0.6, -0.6),
           hand=(-0.622, -0.161, 0.766), thumb=(-0.777, 0.01, -0.629), clamp=True)
    arm_to(c, "L", 5, (0.44, -0.09, 0.40), root=shoulder(0.0, 0.03, 0.0), pole=(0.3, 0.6, -0.6), clamp=True,
           fingers_="open", i="out")
    arm_to(c, "R", 0, (0.44, -0.10, 0.50), root=shoulder(0.0, 0.05, 0.0), pole=(0.3, 0.5, -0.8), clamp=True,
           fingers_="spread")         # fall_brace's other arm out, so the quick blend in never jumps
    arm_to(c, "R", 2, (0.44, -0.09, 0.40), root=shoulder(0.0, 0.03, 0.0), pole=(0.3, 0.6, -0.6), clamp=True,
           fingers_="open")
    for side in ("L", "R"):
        arm_to(c, side, 9, (0.44, -0.10, 0.38), root=shoulder(0.0, 0.03, 0.0), pole=(0.3, 0.6, -0.6), clamp=True,
               fingers_="open")
    # the leaf smoothed back with the right palm
    arm_to(c, "R", 15, (0.12, -0.06, 0.80), root=shoulder_at(20.0, 0.52), pole=(0.8, 0.2, 0.2), hand=(0.6, 0.3, 0.3),
           thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="open")
    arm_to(c, "R", 19, (0.20, 0.0, 0.76), root=shoulder_at(20.0, 0.52), pole=(0.8, 0.2, 0.2), hand=(0.8, 0.3, -0.2),
           thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="open")
    # (the right hand only on its way down off its head as the clip ends, not dropped in four frames: the
    # engine's fade lowers it the rest of the way)
    arm(c, "L", 23, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    fingers(c, "L", 23, "relaxed")
    arm(c, "R", 24, raise_=22.0, fwd=8.0, elbow=60.0, wrist=8.0)
    fingers(c, "R", 24, "relaxed")
    leaf(c, 0, lift=-30.0, swing=10.0)
    leaf(c, 15, lift=-25.0)
    leaf(c, 19, lift=6.0, i="out")
    leaf(c, 24, lift=0.0)
    glasses(c, 6, 0.0)
    plant_both(c, 0, w=1.0, off=(0.0, 0.0, 0.0))
    plant_both(c, 4, off=(0.012, 0.0, 0.0))
    plant_both(c, 12, off=(0.0, 0.0, 0.0))
    brows(c, 0, up=0.8, tilt=2.0, i="const")
    brows(c, 6, up=-0.15, tilt=-4.0)
    lids(c, 0, up=0.6, low=0.2, i="const")
    lids(c, 6, up=0.35, low=0.08)
    mouth(c, 0, shape=FLAT, width=-0.2, i="const")
    mouth(c, 6, shape=SMILE, width=0.45, i="const")
    c.event("dust_puff", 0)
    follow(c, stem_gain=1.2, limb_gain=0.5)
    return c


def cling_wall_loop():
    c = Clip("cling_wall_loop", 60, True, 1, "S B",
             "Stuck to a wall on its left, a hand flat on it, the other on its hip, unbothered: leaning on it "
             "like at a party, legs crossed; a lowered-glasses glance down at the drop, a raised brow, the "
             "glasses back up")
    plant_both(c, 0, w=0.0)
    body(c, 0, tilt=8.0, x=0.02)
    arm_to(c, "L", 0, (0.36, -0.04, 0.58), root=shoulder(0.0, 0.07, 0.0), pole=(0.3, 0.3, -0.9), hand=(0.2, 0.0, 1.0),
           thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="open")
    hand_on_hip(c, "R", 0)
    leg(c, "L", 0, out=-10.0, kick=4.0, foot_up=-26.0)
    leg(c, "R", 0, out=-24.0, kick=10.0, foot_up=-26.0, foot_turn=-6.0)
    head(c, 0, turn=-10.0, tilt=-4.0)
    head(c, 24, turn=-10.0, tilt=-4.0, down=12.0, i="smooth")
    head(c, 44, turn=-14.0, tilt=-4.0, down=0.0, i="smooth")
    glasses(c, 0, 0.0)
    glasses(c, 20, 0.0)
    glasses(c, 26, 0.8)
    glasses(c, 40, 0.8)
    glasses(c, 46, 0.0, i="out")
    lids(c, 0, up=0.3, low=0.1, shape=OPEN)
    gaze(c, 0, -0.3, -0.6)
    brows(c, 0, up=-0.15, tilt=-4.0)
    brows(c, 26, up=0.9, tilt=-6.0, side="R", i="out")
    brows(c, 26, up=0.0, tilt=-2.0, side="L")
    brows(c, 44, up=-0.15, tilt=-4.0)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.3)
    mouth(c, 28, shape=FLAT, width=-0.1, i="const")
    mouth(c, 44, shape=SMILE, width=0.35, i="const")
    fx(c, 0, blush=0.15, sheen=0.0)
    lens(c, 0, glint=0.0, see=0.0)
    return c


def wall_hop_down():
    c = Clip("wall_hop_down", 24, False, 1, "S Q F",
             "Pushes off the wall on its left with both feet, a smooth half spin in the air, lands light and slides "
             "a touch, dusting its hands")
    rest_face(c)
    plant_both(c, 0, w=0.0)
    glasses(c, 0, 0.0)
    body(c, 0, tilt=8.0, x=0.02)
    body(c, 4, tilt=16.0, x=0.04, lean=4.0)
    body(c, 7, tilt=-12.0, x=-0.02, lean=-4.0, turn=-40.0, i="snap")
    body(c, 12, tilt=-4.0, x=0.0, lean=6.0, turn=-10.0)
    body(c, 15, tilt=0.0, lean=12.0, turn=0.0, z=-0.03)
    body(c, 19, lean=-2.0, z=0.0)
    body(c, 24, lean=-2.0, tilt=-2.0)
    squash_track(c, [(0, 1.0, "ease"), (4, 0.93, "ease"), (7, 1.08, "snap"), (13, 1.02, "ease"),
                     (15, 0.9, "out"), (19, 1.03, "ease"), (24, 1.0, "ease")])
    legs(c, 0, out=-14.0, kick=4.0, foot_up=-30.0)
    legs(c, 4, out=-26.0, kick=10.0, foot_up=-30.0)
    legs(c, 8, out=14.0, kick=-8.0, foot_up=0.0, i="snap")
    legs(c, 13, out=4.0, kick=0.0)
    plant_both(c, 13, w=0.0)
    plant_both(c, 15, w=1.0, off=(0, 0, 0))
    plant_both(c, 19, off=(-0.01, 0, 0))
    arms(c, 0, raise_=32.0, elbow=50.0)
    arms(c, 7, raise_=58.0, fwd=10.0, elbow=56.0, i="snap")
    arms(c, 13, raise_=24.0, fwd=6.0, elbow=36.0)
    hands(c, 0, "open")
    for side, f in (("L", 18), ("R", 20)):
        arm_to(c, side, f, (0.06, -0.38, 0.26), root=shoulder_at(40.0, 0.42), pole=(0.6, 0.2, -0.7),
               hand=(-0.6, -0.2, 0.2), thumb=(0.0, 0.0, 1.0), clamp=True, fingers_="open")
    relaxed_arms(c, 24)
    brows(c, 4, up=0.4)
    brows(c, 16, up=-0.15, tilt=-4.0)
    lids(c, 4, up=0.2)
    lids(c, 16, up=0.35, low=0.08)
    mouth(c, 4, shape=FLAT, width=-0.1, i="const")
    mouth(c, 16, shape=SMILE, width=0.4, i="const")
    c.event("dust_puff", 15)
    follow(c, stem_gain=1.0, limb_gain=0.4)
    return c


HOOK = (0.047, 0.004, 0.792)


def hang_top_loop():
    c = Clip("hang_top_loop", 60, True, 1, "S P",
             "Hung from the top edge by its stem, the curl hooked over it like a coat hook: hands behind its head, "
             "legs crossed, swinging lazily from the stem, a little whistle; not a care in the world")
    plant_both(c, 0, w=0.0)
    # swinging about the stem's hook: the body's turn about its middle with the shift that keeps the hook put
    for f, a in ((0, 4.0), (15, 0.0), (30, -4.0), (45, 0.0)):
        r = math.radians(a)
        dz = HOOK[2] - 0.300
        body(c, f, tilt=a, x=-dz * math.sin(r), z=-dz * (1.0 - math.cos(r)), i="smooth")
    stem(c, 0, curl=6.0, lean=0.0)
    hands_behind_head(c, 0)
    leg(c, "L", 0, kick=8.0, out=-14.0, foot_up=-30.0, foot_turn=8.0)
    leg(c, "R", 0, kick=14.0, out=0.0, lift=0.02, foot_up=-30.0, foot_turn=-6.0)
    osc(c, "leg_R", "rot", 0, 6.0, 30, layer="swing")
    head(c, 0, tilt=-3.0, down=-4.0)
    chill(c, 0, smile=0.2)
    mouth(c, 0, shape=POUT, open_=0.2, width=0.0)
    mouth(c, 36, shape=SMILE, open_=0.0, width=0.4, i="const")
    mouth(c, 52, shape=POUT, open_=0.2, width=0.0, i="const")
    glasses(c, 0, 0.0)
    gaze(c, 0, 0.2, 0.2)
    fx(c, 0, blush=0.15, sheen=0.0)
    lens(c, 0, glint=0.0, see=0.0)
    return c


def hang_snap_drop():
    c = Clip("hang_snap_drop", 30, False, 1, "S Q",
             "Its stem slips off the edge (snap): the brows shoot up, one hand grabs its glasses, the other reaches "
             "out, the feet reach for the floor; a stiff little smile on the way down")
    rest_face(c)
    plant_both(c, 0, w=0.0)
    hands_behind_head(c, 0)
    body(c, 0, tilt=4.0)
    body(c, 4, tilt=0.0, z=0.02, i="snap")
    body(c, 18, z=0.04, i="in")
    body(c, 30, z=0.0)
    stem(c, 0, curl=6.0)
    stem(c, 2, curl=-14.0, lean=10.0, i="snap")
    stem(c, 12, curl=0.0)
    # over its shoulder and in front of its cheek on the way, never through it, the hand already turned to push
    arm_to(c, "L", 2, (0.33, -0.12, 0.58), root=shoulder_at(5.0, 0.47), pole=(0.6, 0.0, -0.8), hand=PUSH_HAND,
           thumb=PUSH_THUMB, clamp=True, i="in", fingers_="point")
    push_glasses(c, "L", 6, 0.0, approach=(0.09, 0.10, 0.05), root=shoulder_at(30.0, 0.46, 0.016))
    push_glasses(c, "L", 8, 0.0, i="snap")
    push_glasses(c, "L", 30, 0.0)
    arm_to(c, "R", 6, (0.44, -0.10, 0.52), root=shoulder(0.0, 0.05, 0.0), pole=(0.3, 0.5, -0.8), clamp=True,
           i="snap", fingers_="spread")
    arm_to(c, "R", 30, (0.42, -0.10, 0.44), root=shoulder(0.0, 0.05, 0.0), pole=(0.3, 0.5, -0.8), clamp=True,
           fingers_="spread")
    legs(c, 4, kick=6.0)
    legs(c, 12, out=16.0, kick=-6.0, foot_up=10.0)
    legs(c, 30, out=6.0, foot_up=16.0)
    squash(c, 0, 1.0)
    squash(c, 8, 1.06)
    glasses(c, 0, 0.0)
    leaf(c, 2, lift=-40.0, i="snap")
    leaf(c, 30, lift=-20.0)
    brows(c, 2, up=1.0, tilt=6.0, i="snap")
    lids(c, 2, shape=WIDE, up=0.0, i="const")
    lens(c, 2, see=0.4, i="snap")
    lens(c, 16, see=0.0)
    mouth(c, 2, shape=O, open_=0.3, i="const")
    mouth(c, 10, shape=SMILE, open_=0.0, width=0.1, i="const")
    gaze(c, 2, 0.0, 0.6, pupil=0.7)
    gaze(c, 12, 0.0, -0.5)
    c.event("snap", 1)
    follow(c, stem_gain=1.0, limb_gain=0.3)
    return c


def chase_hoop_jump():
    c = Clip("chase_hoop_jump", 36, False, 1, "L S Q M",
             "A cool hop through the hoop: a slow crouch, a smooth spring, a full lazy spin in the air with its "
             "arms tucked, a soft landing that slides into a finger gun")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    body(c, 5, lean=8.0, z=-0.02)
    squash_track(c, [(0, 1.0, "ease"), (5, 0.9, "ease"), (8, 1.1, "snap"), (14, 1.06, "ease"), (19, 1.0, "in"),
                     (21, 0.9, "out"), (26, 1.02, "ease"), (32, 1.0, "ease")])
    jump(c, 7, 14, 21, 0.30)
    body(c, 8, lean=-4.0, z=0.0, turn=0.0, i="snap")
    body(c, 20, lean=4.0, turn=360.0, i="ease")
    body(c, 21, lean=10.0, z=-0.03, turn=360.0)
    body(c, 27, lean=-2.0, z=0.0, turn=360.0)
    body(c, 36, lean=-2.0, tilt=-2.0, turn=360.0)
    plant_both(c, 8, w=1.0)
    plant_both(c, 10, w=0.0)
    plant_both(c, 20, w=0.0)
    plant_both(c, 21, w=1.0)
    legs(c, 8)
    legs(c, 11, kick=-10.0, foot_up=-30.0)
    legs(c, 18, kick=10.0, foot_up=10.0)
    legs(c, 21, kick=0.0, foot_up=0.0)
    for side in ("L", "R"):
        arm_to(c, side, 10, (0.20, -0.30, 0.36), root=shoulder_at(30.0, 0.44), pole=(0.6, 0.3, -0.6),
               hand=(-0.6, -0.2, 0.2), thumb=(0.0, 0.0, 1.0), clamp=True, fingers_="fist")
        arm_to(c, side, 18, (0.20, -0.30, 0.36), root=shoulder_at(30.0, 0.44), pole=(0.6, 0.3, -0.6),
               hand=(-0.6, -0.2, 0.2), thumb=(0.0, 0.0, 1.0), clamp=True, fingers_="fist")
    arms(c, 22, raise_=26.0, fwd=4.0, elbow=16.0)
    hands(c, 22, "open")
    finger_gun(c, "L", 28, i="snap")
    finger_gun(c, "L", 31, cock=18.0, i="snap")
    finger_gun(c, "L", 36)
    relaxed_arms(c, 28)
    head(c, 9, down=-10.0)
    head(c, 21, down=6.0)
    head(c, 28, down=-4.0, tilt=6.0)
    brows(c, 8, up=0.5)
    brows(c, 22, up=-0.15, tilt=-4.0)
    brow_raise(c, 28, side="L", up=1.0, dur=8)
    lids(c, 22, up=0.3, low=0.1, i="const")
    mouth(c, 10, shape=OPEN_SMILE, open_=0.4, width=0.4, i="const")
    mouth(c, 22, shape=SMILE, width=0.5, i="const")
    ting(c, 29, 35)
    c.event("dust_puff", 21)
    c.event("pew", 31)
    follow(c, stem_gain=1.0, limb_gain=0.3)
    return c


def eat_berry():
    c = Clip("eat_berry", 84, False, 1, "L S M",
             "Takes a juice box off its tray: a lean to it, the right hand picks one up (berry_grab) and brings it "
             "up for a look over its glasses, a brow up; the straw to its mouth (berry_in_mouth), a long sip, the "
             "cheeks working, a swallow (swallow); the empty box tucked away behind its back, an approving nod, "
             "a glint of its lenses, and a polite little burp behind its fist")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    # the reach: a lean to the tray on its right hand's side, the hand down to it
    body(c, 11, lean=8.0, tilt=-14.0, turn=-12.0, x=-0.02)
    body(c, 16, lean=7.0, tilt=-13.0, turn=-11.0, x=-0.02)
    body(c, 24, lean=-2.0, tilt=0.0, turn=0.0)
    pick = dict(root=shoulder(0.03, 0.0, 0.0), pole=(0.6, 0.4, -0.6), hand=(0.2, -0.3, -1.0),
                thumb=(-0.6, -0.6, 0.0), clamp=True)
    arm_to(c, "R", 11, (0.44, -0.20, 0.16), fingers_="open", **pick)
    arm_to(c, "R", 16, (0.44, -0.20, 0.15), fingers_="hold", **pick)
    # the box at its mouth (the right hand round its side), as the sip has it
    head_rot = (6.0, 2.0, 0.0)
    centre, loc = juice_at_mouth(head_rot)
    hold = dict(root=shoulder_at(55.0, 0.42), pole=(0.6, 0.0, -0.8), hand=(-0.25, -0.45, -0.85),
                thumb=(-0.9, 0.2, 0.0), clamp=True, fingers_="hold")
    palm = (-centre[0] + S.JUICE_SIZE[0] / 2 + 0.014, centre[1] - 0.004, centre[2] + 0.004)
    look_at = (palm[0] + 0.10, palm[1] - 0.10, palm[2] - 0.06)
    arm_to(c, "R", 21, look_at, **hold)
    arm_to(c, "R", 24, look_at, **hold)
    arm_to(c, "R", 28, palm, **hold)
    arm_to(c, "R", 50, palm, **hold)
    c.k("juice", 0, loc=(0, 0, 0), rot=(0, 0, 0))
    c.k("juice", 15, loc=(0, 0, 0), rot=(0, 0, 0), i="const")
    c.k("juice", 28, loc=loc, rot=(0.0, 0.0, 180.0))
    c.k("juice", 65, loc=(0, 0, 0), rot=(0, 0, 0), i="const")
    attach(c, "juice", "R", 16, 64, at=28)
    # the empty box behind its back, out of sight
    behind = dict(root=shoulder_at(-15.0, 0.43), pole=(1.0, 0.3, -0.2), hand=(-0.8, 0.35, -0.25),
                  thumb=(0.0, 0.0, 1.0), clamp=True, fingers_="hold")
    arm_to(c, "R", 52, (palm[0] + 0.10, palm[1] - 0.09, palm[2] - 0.03), **hold)
    # (round its side and behind its back over eight frames: the box never whisked through the melon)
    arm_to(c, "R", 56, (0.41, -0.06, 0.32), root=shoulder(0.0, 0.0, 0.0), pole=(0.8, 0.4, -0.4), fingers_="hold")
    arm_to(c, "R", 60, (0.17, 0.22, 0.28), **behind)
    arm_to(c, "R", 64, (0.17, 0.22, 0.27), **behind)
    arm(c, "R", 71, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    fingers(c, "R", 71, "relaxed")
    # a look at it over the glasses, then they go back up
    glasses(c, 18, 0.0)
    glasses(c, 21, 0.85)
    glasses(c, 24, 0.85)
    glasses(c, 27, 0.0, i="out")
    brows(c, 21, up=1.0, tilt=-8.0, side="R", i="out")
    brows(c, 21, up=-0.2, tilt=-4.0, side="L")
    gaze(c, 21, -0.35, -0.2)
    gaze(c, 27, 0.0, -0.1)
    head(c, 21, down=4.0, turn=-6.0)
    head(c, 25, down=head_rot[0], tilt=head_rot[1], turn=0.0)
    head(c, 50, down=head_rot[0], tilt=head_rot[1], turn=0.0)
    head(c, 58, down=0.0, tilt=0.0)
    # the sip: the cheeks working, eyes shut a moment, a swallow
    mouth(c, 26, shape=POUT, open_=0.15, i="const")
    for f in range(30, 48, 4):
        squash(c, f, 0.985, i="smooth")
        squash(c, f + 2, 1.0, i="smooth")
    lids(c, 30, up=1.0, shape=HAPPY, i="const")
    lids(c, 48, up=0.35, shape=OPEN, i="const")
    mouth(c, 52, shape=O, open_=0.3, i="const")
    mouth(c, 55, shape=SMILE, open_=0.0, width=0.5, i="const")
    squash_track(c, [(0, 1.0, "ease"), (11, 0.97, "ease"), (20, 1.0, "ease"), (48, 1.0, "ease"),
                     (55, 0.97, "out"), (60, 1.0, "ease")])
    brows(c, 30, up=0.3, tilt=2.0)
    nod(c, 58, amp=8.0, dur=10)
    ting(c, 61, 67)
    brows(c, 52, up=-0.15, tilt=-4.0)
    fx(c, 34, blush=0.35, sheen=0.3)
    fx(c, 76, blush=0.25, sheen=0.0)
    # the burp, behind a fist
    arm_to(c, "L", 70, (0.07, -0.37, 0.33), root=shoulder_at(55.0, 0.44), pole=(0.6, 0.0, -0.8), hand=(0.3, -0.3, 1.0),
           thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="fist")
    arm_to(c, "L", 77, (0.07, -0.37, 0.33), root=shoulder_at(55.0, 0.44), pole=(0.6, 0.0, -0.8), hand=(0.3, -0.3, 1.0),
           thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="fist")
    relaxed_arms(c, 84)
    mouth(c, 73, shape=O, open_=0.3, i="const")
    mouth(c, 77, shape=SMILE, width=0.4, i="const")
    squash(c, 72, 1.0)
    squash(c, 73, 1.04, i="snap")
    squash(c, 78, 1.0)
    brows(c, 73, up=0.6, i="snap")
    brows(c, 80, up=-0.15, tilt=-4.0)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def play_marble():
    c = Clip("play_marble", 120, False, 2, "L S M",
             "Plays it like a footbag: taps the marble up with its foot (bat), heads it, catches it on top in its "
             "stem's curl and balances it there, hands behind its head (on_loop); lets it roll off down its back "
             "(drop), a lazy point after it (chase)")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    # the kick
    body(c, 8, tilt=-6.0, lean=-4.0, x=0.01)
    c.plant("L", 0, w=1.0, off=(0, 0, 0))
    c.plant("L", 8, w=1.0, off=(0, 0, 0))
    c.plant("L", 10, w=0.0)
    leg(c, "L", 10, kick=10.0, lift=0.03, foot_up=10.0)
    leg(c, "L", 13, kick=40.0, lift=0.06, foot_up=26.0, i="snap")
    leg(c, "L", 18, kick=0.0, lift=0.0, foot_up=0.0)
    c.plant("L", 18, w=0.0)
    c.plant("L", 20, w=1.0, off=(0, 0, 0))
    arms(c, 12, raise_=30.0, elbow=20.0)
    # the header
    body(c, 20, tilt=0.0, lean=-10.0, x=0.0)
    body(c, 24, tilt=0.0, lean=6.0, i="snap")
    squash(c, 22, 1.0)
    squash(c, 24, 0.95, i="snap")
    squash(c, 30, 1.0)
    head(c, 20, down=-14.0)
    head(c, 24, down=6.0, i="snap")
    head(c, 32, down=-6.0)
    gaze(c, 14, 0.0, 0.8)
    # on the stem: hands behind its head, perfectly still and very pleased
    hands_behind_head(c, 34)
    hands_behind_head(c, 74)
    body(c, 40, lean=-4.0, tilt=0.0)
    head(c, 44, down=-4.0)
    head(c, 70, down=-4.0)
    stem(c, 30, curl=0.0)
    stem(c, 46, curl=10.0, lean=-6.0)
    stem(c, 72, curl=10.0, lean=-6.0)
    stem(c, 78, curl=-6.0, lean=12.0, i="snap")
    stem(c, 90, curl=0.0)
    osc(c, "cog", "rot", 1, 1.5, 20, f0=50, f1=70, layer="balance")
    c.k("cog", 0, rot=(0, 0, 0), layer="balance")
    chill(c, 40, smile=0.6)
    brow_raise(c, 52, side="L", up=1.0, dur=16)
    ting(c, 54, 60)
    # it rolls off; a lazy point after it
    body(c, 80, lean=6.0)
    head(c, 80, down=6.0, turn=-10.0)
    finger_gun(c, "L", 100, aim=(0.65, -0.70, -0.15))
    finger_gun(c, "L", 112, aim=(0.65, -0.70, -0.15))
    # (the arms in close while it leans after the marble: hanging out, they would leave its window)
    for f in (92, 118):
        arms(c, f, raise_=-3.0, fwd=-4.0, elbow=16.0, wrist=8.0)
        hands(c, f, "relaxed")
    head(c, 100, down=4.0, turn=14.0)
    head(c, 120, down=0.0, turn=0.0)
    body(c, 104, lean=-2.0, turn=10.0)
    body(c, 120, lean=-2.0, turn=0.0)
    gaze(c, 80, -0.4, -0.3)
    gaze(c, 100, 0.6, -0.2)
    mouth(c, 80, shape=O, open_=0.2, i="const")
    mouth(c, 96, shape=SMILE, width=0.5, i="const")
    follow(c, stem_gain=1.0, limb_gain=0.4)
    return c


def suds_hiccup():
    c = Clip("suds_hiccup", 48, False, 1, "S Q",
             "Hiccups: two little ones that bump its glasses up its face, a look of mild surprise; a big one brings "
             "up a clump of foam (foam_drop); a fist to its chest, 'pardon me', cool again")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    for f in (7, 18):
        squash(c, f - 1, 1.0)
        squash(c, f, 1.06, i="snap")
        squash(c, f + 4, 1.0)
        hop(c, f - 1, 0.0)
        hop(c, f + 1, 0.03, i="out")
        hop(c, f + 4, 0.0, i="in")
        glasses(c, f, 0.0)
        glasses(c, f + 1, -0.2, i="snap")
        glasses(c, f + 5, 0.0)
        brows(c, f, up=0.9, i="snap")
        brows(c, f + 6, up=0.2)
    squash(c, 0, 1.0)
    hop(c, 0, 0.0)
    squash_track(c, [(28, 0.94, "ease"), (33, 1.1, "snap"), (38, 1.0, "ease")])
    body(c, 28, lean=-6.0)
    body(c, 33, lean=12.0, i="snap")
    body(c, 40, lean=-2.0)
    head(c, 33, down=10.0, i="snap")
    head(c, 40, down=0.0)
    mouth(c, 6, shape=O, open_=0.2, i="const")
    mouth(c, 10, shape=SMILE, width=0.2, i="const")
    mouth(c, 17, shape=O, open_=0.2, i="const")
    mouth(c, 21, shape=FLAT, width=0.0, i="const")
    mouth(c, 32, shape=O, open_=0.9, i="const")
    mouth(c, 37, shape=SMILE, width=0.35, i="const")
    arm_to(c, "R", 36, (0.08, -0.36, 0.30), root=shoulder_at(50.0, 0.42), pole=(0.6, 0.0, -0.8), hand=(-0.3, -0.4, 1.0),
           thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="fist")
    arm_to(c, "R", 44, (0.08, -0.36, 0.30), root=shoulder_at(50.0, 0.42), pole=(0.6, 0.0, -0.8), hand=(-0.3, -0.4, 1.0),
           thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="fist")
    relaxed_arms(c, 48)
    brows(c, 32, up=1.0, tilt=6.0, i="snap")
    brows(c, 40, up=-0.15, tilt=-4.0)
    nod(c, 40, amp=5.0)
    fx(c, 34, blush=0.5)
    fx(c, 48, blush=0.2)
    follow(c, stem_gain=1.0, limb_gain=0.4)
    return c


def think_loop():
    c = Clip("think_loop", 90, True, 1, "S B M",
             "Mulling it over: chin on its fist, the glasses down a little so its eyes look up over them, one brow "
             "up, a finger tapping its cheek; a slow sway")
    stand(c)
    body(c, 0, tilt=-3.0, lean=-2.0, i="smooth")
    body(c, 45, tilt=-1.0, lean=-3.0, i="smooth")
    head(c, 0, tilt=6.0, down=-4.0, turn=4.0, i="smooth")
    head(c, 45, tilt=8.0, down=-6.0, turn=6.0, i="smooth")
    arm_to(c, "R", 0, (0.06, -0.36, 0.33), root=shoulder_at(55.0, 0.44), pole=(0.6, 0.0, -0.8), hand=(0.2, -0.1, 1.0),
           thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="fist")
    arm_to(c, "L", 0, (0.20, -0.34, 0.26), root=shoulder_at(40.0, 0.42), pole=(0.6, 0.2, -0.7), hand=(-0.7, -0.2, 0.3),
           thumb=(0.0, 0.0, 1.0), clamp=True, fingers_="relaxed")
    for f0 in (20, 30, 60):
        c.k("index_R", f0, rot=(0, 0, 0), i="smooth", layer="tap")
        c.k("index_R", f0 + 3, rot=(-20.0, 0, 0), i="smooth", layer="tap")
        c.k("index_R", f0 + 6, rot=(0, 0, 0), i="smooth", layer="tap")
    glasses(c, 0, 0.6)
    lids(c, 0, up=0.2, low=0.1, shape=OPEN)
    gaze(c, 0, 0.3, 0.7)
    gaze(c, 45, -0.2, 0.75, i="smooth")
    brows(c, 0, up=0.9, tilt=-6.0, side="L")
    brows(c, 0, up=-0.2, tilt=-4.0, side="R")
    mouth(c, 0, shape=FLAT, open_=0.0, width=-0.1)
    mouth(c, 45, shape=POUT, open_=0.0, width=0.0, i="smooth")
    fx(c, 0, blush=0.15, sheen=0.0)
    lens(c, 0, glint=0.0, see=0.0)
    follow(c, stem_gain=0.6, limb_gain=0.0)
    return c


def proud_bubble():
    c = Clip("proud_bubble", 54, False, 1, "S Q M",
             "Done: a slow celebration, eyes shut and smiling: a dip, then it raises the roof twice, lazily, palms "
             "up over its shoulders, the hips swaying under it (bubble_grow); a hand comes down to its shoulder for "
             "a crisp snap (finger_snap), the other a finger gun at you, a ting across its lenses and a wink "
             "(proud_bubble_spawn); a lean back, cool")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    # the dip
    squash_track(c, [(0, 1.0, "ease"), (5, 0.95, "ease"), (9, 1.03, "out"), (14, 0.98, "smooth"),
                     (19, 1.03, "smooth"), (24, 0.98, "smooth"), (30, 1.0, "ease"), (33, 0.97, "snap"),
                     (37, 1.0, "ease")])
    body(c, 5, lean=4.0, tilt=0.0, x=0.0)
    head(c, 5, down=6.0)
    # raise the roof, slowly, twice: the palms up over its shoulders, pushing up on the beat
    roof = dict(pole=(0.7, 0.4, -0.4), hand=(0.15, -0.15, 1.0), thumb=(0.0, -1.0, 0.0), clamp=True,
                fingers_="open")
    for f, z, i in ((9, 0.59, "out"), (13, 0.55, "smooth"), (16, 0.63, "smooth"), (20, 0.56, "smooth"),
                    (23, 0.64, "smooth"), (26, 0.60, "smooth")):
        for side in ("L", "R"):
            arm_to(c, side, f, (0.36, -0.10, z), root=shoulder(0.0, 0.06, 0.0), i=i, **roof)
    # the hips sway under it, one way then the other, the weight on one foot then the other
    for f, sg in ((9, 1.0), (16, -1.0), (23, 1.0)):
        body(c, f, lean=-3.0, tilt=6.0 * sg, turn=10.0 * sg, x=0.014 * sg, i="smooth")
        head(c, f + 2, down=-6.0, tilt=-5.0 * sg, turn=-4.0 * sg, i="smooth")
        c.plant("L" if sg > 0 else "R", f, w=1.0, off=(0.0, 0.0, 0.0), i="smooth")
        toe_tap(c, "R" if sg > 0 else "L", f, 14.0, dur=6)
    # the snap: the left hand down to its shoulder, crisp; the right a finger gun at you
    snap_fingers(c, "L", 31, at=(0.34, -0.16, 0.50))
    finger_gun(c, "R", 31, aim=(0.5, -0.82, 0.2), i="out")
    finger_gun(c, "R", 33, aim=(0.5, -0.82, 0.2), cock=24.0, i="snap")
    finger_gun(c, "R", 40, aim=(0.5, -0.82, 0.2))
    body(c, 31, lean=-5.0, tilt=-4.0, turn=0.0, x=0.0)
    head(c, 31, down=-4.0, tilt=6.0, turn=0.0)
    nod(c, 33, amp=7.0, dur=8)
    ting(c, 33, 40)
    relaxed_arms(c, 46)
    hand_on_hip(c, "R", 52)
    arm(c, "L", 54, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    stance(c, 46)
    body(c, 54, lean=-3.0, tilt=-3.0, turn=0.0, x=0.006)
    # the face: eyes shut, a wide smile while it grooves; a wink as it fires
    lids(c, 6, up=1.0, shape=HAPPY, i="const")
    lids(c, 31, up=0.35, low=0.08, shape=OPEN, i="const")
    lids(c, 36, side="L", up=1.0, shape=HAPPY, i="const")
    lids(c, 41, side="L", up=0.35, shape=OPEN, i="const")
    lens(c, 34, see=0.0)
    lens(c, 36, see=0.45)
    lens(c, 42, see=0.0)
    mouth(c, 6, shape=SMILE, width=0.8, i="smooth")
    mouth(c, 33, shape=OPEN_SMILE, open_=0.2, width=0.7, i="const")
    mouth(c, 40, shape=SMILE, width=0.7, i="smooth")
    brows(c, 6, up=0.5, tilt=2.0)
    brow_raise(c, 32, side="R", up=1.0, dur=12)
    brows(c, 30, up=-0.1, tilt=-4.0)
    fx(c, 9, blush=0.35, sheen=0.4)
    fx(c, 44, blush=0.2, sheen=0.0)
    leaf_flick(c, 33, amp=0.8)
    c.event("finger_snap", 33)
    c.event("ting", 33)
    follow(c, stem_gain=1.0, limb_gain=0.2)
    return c


def sad_droop():
    c = Clip("sad_droop", 45, False, 1, "S B M",
             "Bummed (it holds its last frame): the melon sags, the arms hang, the leaf droops over, the glasses "
             "slide down its face, the brows tip up in the middle, a little flat mouth", hold_last=True)
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    squash(c, 0, 1.0)
    squash(c, 30, 0.95)
    body(c, 30, lean=6.0, tilt=-2.0)
    head(c, 30, down=10.0)
    arms(c, 30, raise_=0.0, fwd=6.0, elbow=4.0, wrist=0.0)
    leaf(c, 0, lift=0.0)
    leaf(c, 30, lift=-34.0, swing=14.0)
    glasses(c, 34, 0.55)
    brows(c, 20, up=0.3, tilt=10.0)
    lids(c, 20, up=0.55, low=0.15)
    gaze(c, 30, 0.0, -0.5)
    mouth(c, 20, shape=FLAT, width=-0.4, i="const")
    fx(c, 30, blush=0.0)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def nudge_knock():
    c = Clip("nudge_knock", 30, False, 1, "L S R",
             "Leans in toward you with a raised brow, two knuckle taps on the glass (knock), 'hey', and a little "
             "chin-up nod")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    body(c, 8, lean=12.0, x=0.0)
    body(c, 24, lean=8.0)
    body(c, 30, lean=0.0)
    for f in (10, 15, 19, 24):
        z = 0.48 if f in (15, 19) else 0.47
        y = -0.47 if f in (15, 19) else -0.43
        arm_to(c, "L", f, (0.18, y, z), root=shoulder_at(40.0, 0.48), pole=(0.6, 0.1, -0.8), hand=(-0.2, -0.9, 0.3),
               thumb=(-0.6, 0.0, 0.8), clamp=True, fingers_="fist", i="snap" if f in (15, 19) else "ease")
    relaxed_arms(c, 30)
    brows(c, 6, up=0.9, tilt=-6.0, side="L")
    brows(c, 26, up=-0.15, tilt=-4.0, side="L")
    mouth(c, 12, shape=SMILE, width=0.5, i="const")
    nod(c, 22, amp=-6.0)
    lens(c, 8, see=0.0)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def surprised_pop():
    c = Clip("surprised_pop", 24, False, 1, "S Q M",
             "A jolt: it hops, the glasses jump up off its face and come back down crooked, the brows shoot up; a "
             "finger sets them straight and it is cool again, as if nothing happened")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    squash_track(c, [(0, 1.0, "ease"), (2, 0.92, "ease"), (4, 1.1, "snap"), (10, 1.0, "ease"), (12, 0.95, "out"),
                     (16, 1.0, "ease")])
    jump(c, 3, 7, 12, 0.08)
    plant_both(c, 0, w=1.0)
    plant_both(c, 3, w=1.0)
    plant_both(c, 4, w=0.0)
    plant_both(c, 11, w=0.0)
    plant_both(c, 12, w=1.0)
    arms(c, 4, raise_=40.0, elbow=20.0, i="snap")
    hands(c, 4, "spread", i="snap")
    # (the left hand goes from up in surprise straight to its glasses; the right one down)
    arm(c, "R", 12, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    fingers(c, "R", 12, "relaxed")
    glasses(c, 3, -0.45, tilt=6.0, i="snap")
    glasses(c, 8, 0.25, tilt=-6.0, i="in")
    glasses(c, 15, 0.25, tilt=-6.0)
    push_glasses(c, "L", 11, 0.25, approach=(0.04, 0.06, 0.05))
    push_glasses(c, "L", 15, 0.25)
    push_glasses(c, "L", 18, 0.0, i="out")
    glasses(c, 18, 0.0, i="out")
    relaxed_arms(c, 24)
    brows(c, 2, up=1.0, tilt=6.0, i="snap")
    brows(c, 14, up=-0.15, tilt=-4.0)
    lids(c, 2, shape=WIDE, up=0.0, i="const")
    lids(c, 14, shape=OPEN, up=0.35, i="const")
    lens(c, 2, see=0.5, i="snap")
    lens(c, 10, see=0.0)
    mouth(c, 2, shape=O, open_=0.5, i="const")
    mouth(c, 14, shape=SMILE, width=0.4, i="const")
    leaf_flick(c, 3, amp=0.8)
    c.event("glasses_push", 17)
    follow(c, stem_gain=1.0, limb_gain=0.5)
    return c


def quiet_call_loop():
    c = Clip("quiet_call_loop", 120, True, 2, "L B",
             "Hush, a call: a finger to its lips, swaying slowly, the brows easy, a slow nod now and then")
    stand(c)
    body(c, 0, tilt=-2.0, lean=-2.0, i="smooth")
    body(c, 60, tilt=2.0, lean=-2.0, i="smooth")
    head(c, 0, tilt=2.0, i="smooth")
    head(c, 60, tilt=-2.0, i="smooth")
    arm_to(c, "R", 0, (0.035, -0.37, 0.39), root=shoulder_at(55.0, 0.44), pole=(0.6, 0.0, -0.8), hand=(-0.2, -0.3, 1.0),
           thumb=(-1.0, -0.2, 0.0), clamp=True, fingers_="point")
    arm(c, "L", 0, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    fingers(c, "L", 0, "relaxed")
    for f0 in (30, 90):
        head(c, f0, down=0.0, i="smooth", layer="nod")
        head(c, f0 + 8, down=6.0, i="smooth", layer="nod")
        head(c, f0 + 18, down=0.0, i="smooth", layer="nod")
    head(c, 0, down=0.0, layer="nod")
    chill(c, 0, smile=0.1)
    mouth(c, 0, shape=POUT, open_=0.0, width=0.0)
    glasses(c, 0, 0.0)
    gaze(c, 0, 0.0, 0.0)
    fx(c, 0, blush=0.15, sheen=0.0)
    lens(c, 0, glint=0.0, see=0.0)
    return c


def focus_loop():
    c = Clip("focus_loop", 180, True, 1, "B",
             "In the zone: arms folded, the glasses on, perfectly still but for long slow breaths; the leaf still")
    stand(c)
    body(c, 0, lean=-2.0, tilt=-1.0)
    head(c, 0, down=3.0)
    for side, z in (("L", 0.30), ("R", 0.27)):
        arm_to(c, side, 0, (-0.06, -0.36, z), root=shoulder_at(40.0, 0.42), pole=(0.6, 0.0, -0.8),
               hand=(-1.0, -0.15, 0.1), thumb=(0.0, 0.0, 1.0), clamp=True, fingers_="relaxed")
    squash(c, 0, 1.0, i="smooth")
    squash(c, 90, 1.02, i="smooth")
    squash(c, 180, 1.0, i="smooth")
    chill(c, 0, smile=0.15, brow=-0.15)
    glasses(c, 0, 0.0)
    gaze(c, 0, 0.0, -0.1)
    fx(c, 0, blush=0.1, sheen=0.0)
    lens(c, 0, glint=0.0, see=0.0)
    return c


def recolor_wash():
    c = Clip("recolor_wash", 48, False, 2, "S M",
             "A new look: a slow spin on the spot to show it off (film_pop: a ting), a palm smoothing the new rind "
             "(wipe_start), a little shimmy (shake), the brows up: not bad")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    body(c, 0, turn=0.0)
    body(c, 14, turn=360.0, lean=-2.0)
    plant_both(c, 0, w=1.0)
    plant_both(c, 2, w=0.0)
    legs(c, 4, out=4.0)
    plant_both(c, 13, w=0.0)
    plant_both(c, 14, w=1.0)
    ting(c, 13, 18)
    arm_to(c, "R", 16, (0.20, -0.34, 0.50), root=shoulder_at(40.0, 0.46), pole=(0.6, 0.2, -0.7), hand=(-0.5, -0.4, -0.6),
           thumb=(0.0, -0.3, 1.0), clamp=True, fingers_="open")
    arm_to(c, "R", 21, (0.24, -0.30, 0.30), root=shoulder_at(40.0, 0.44), pole=(0.6, 0.2, -0.7), hand=(-0.4, -0.4, -0.7),
           thumb=(0.0, -0.3, 1.0), clamp=True, fingers_="open")
    relaxed_arms(c, 28)
    for f, a in ((22, 4.0), (25, -4.0), (28, 3.0), (31, 0.0)):
        body(c, f, tilt=a, turn=360.0, i="smooth")
    brows(c, 32, up=0.8, tilt=-4.0)
    brows(c, 44, up=-0.15, tilt=-4.0)
    nod(c, 36, amp=6.0)
    mouth(c, 32, shape=SMILE, width=0.6, i="const")
    fx(c, 15, sheen=1.0, i="linear")
    fx(c, 28, sheen=1.99, i="linear")
    fx(c, 29, sheen=0.0, i="const")
    follow(c, stem_gain=1.0, limb_gain=0.4)
    return c


CORE = [idle_breathe, idle_lookaround, walk_waddle, roll_loop, dizzy, sleep_enter, sleep_loop, sleepy_yawn,
        pet_loop, grabbed_kick, grabbed_dangle, fall_tumble, land_bounce, cling_wall_loop, wall_hop_down,
        hang_top_loop, hang_snap_drop, chase_hoop_jump, eat_berry, play_marble, suds_hiccup, think_loop,
        proud_bubble, sad_droop, nudge_knock, surprised_pop, dance_loop, quiet_call_loop, focus_loop, recolor_wash]
