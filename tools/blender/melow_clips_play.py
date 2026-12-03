"""Melow's play with the pointer (finger guns, a shaka, a lazy high five, snaps to a beat), its idle scenes with a
prop or a groove (the juice box, the air guitar, the slow dance) and the glance at its wrist."""

import math

import melow_spec as S
from melow_clips import (CLOSED, FLAT, HAPPY, O, OPEN, OPEN_SMILE, POUT, SMILE, YAWN, arm, arm_to, attach, body,  # noqa: F401
                         brow_raise, brows, chill, crown_matrix, finger_gun, fingers, follow, fx, gaze, glasses, hand_on_hip, hands,
                         hands_behind_back, hands_behind_head, head, leaf, leaf_flick, leg, lens, lids, mouth, nod, osc,
                         own_clip, plant_both, retime, push_glasses, relaxed_arms, rest_face, shoulder, shoulder_at, juice_at_mouth,
                         snap_fingers, squash, squash_track, stance, stand, ting, toe_tap, foot_at_turn, legs)


def finger_guns():
    c = own_clip("finger_guns", 40, False, 1, "L S F",
                 "Double finger guns at the pointer (toward +X): a lean in, both hands come up, fire (pew) with a "
                 "cock of the wrists, a click of the tongue and a ting across the lenses; it blows on a fingertip and "
                 "holsters them")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    body(c, 8, turn=14.0, lean=4.0, tilt=2.0)
    head(c, 8, turn=6.0, tilt=4.0, down=2.0)
    aim = (0.55, -0.78, 0.24)
    # (the arms a little bent: at full stretch from shoulders forward of the widest line the guns would leave its
    # window) the far gun (its right, screen left) more out to its side: straight at you its arm foreshortens to a stub
    for side, a in (("L", aim), ("R", (0.70, -0.62, 0.28))):
        finger_gun(c, side, 9, aim=a, i="out", reach=0.75)
        finger_gun(c, side, 13, aim=a, reach=0.75)
        finger_gun(c, side, 14, aim=a, cock=34.0, i="snap", reach=0.75)
        finger_gun(c, side, 19, aim=a, reach=0.75)
        finger_gun(c, side, 21, aim=a, reach=0.75)
        finger_gun(c, side, 22, aim=a, cock=28.0, i="snap", reach=0.75)
        finger_gun(c, side, 27, aim=a, reach=0.75)
    squash_track(c, [(0, 1.0, "ease"), (12, 0.96, "ease"), (14, 1.04, "snap"), (19, 1.0, "ease"),
                     (21, 0.98, "ease"), (22, 1.03, "snap"), (27, 1.0, "ease")])
    nod(c, 14, amp=-6.0, dur=6)
    nod(c, 22, amp=-5.0, dur=6)
    ting(c, 14, 21)
    brow_raise(c, 13, side="L", up=1.0, dur=14)
    mouth(c, 12, shape=SMILE, width=0.8, i="const")
    mouth(c, 22, shape=POUT, open_=0.1, i="const")
    mouth(c, 24, shape=SMILE, width=0.7, i="const")
    # blow on it, holster
    # (the fingertip held at its lips a beat, then the arm lowered easy: never snapped down in a frame)
    for f in (31, 34):
        arm_to(c, "L", f, (0.10, -0.40, 0.40), root=shoulder_at(50.0, 0.46), pole=(0.6, 0.0, -0.8),
               hand=(-0.4, -0.2, 1.0), thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="gun")
    mouth(c, 31, shape=POUT, open_=0.3, i="const")
    mouth(c, 35, shape=SMILE, width=0.6, i="const")
    # (the far gun lowered easy, the elbow bent, onto its hip: not dropped straight down in two frames)
    arm(c, "R", 31, raise_=30.0, fwd=8.0, elbow=48.0, wrist=10.0)
    fingers(c, "R", 31, "relaxed")
    hand_on_hip(c, "R", 37)
    relaxed_arms(c, 40)
    hand_on_hip(c, "R", 40)
    body(c, 34, turn=0.0, lean=-3.0, tilt=-3.0, x=0.006)
    head(c, 34, turn=0.0, tilt=4.0, down=-2.0)
    c.event("pew", 14)
    c.event("pew_2", 22)
    c.event("ting", 14)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def shaka():
    c = own_clip("shaka", 60, False, 1, "L S F",
                 "A lazy shaka at the pointer: it turns to it easy, the hand comes up slow, thumb and pinky out, a "
                 "few loose wiggles of the wrist, a slow nod and an easy grin, a brow up; hang loose, and the hand "
                 "drifts back down")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    body(c, 12, turn=10.0, tilt=-2.0, lean=-3.0)
    head(c, 12, turn=8.0, tilt=6.0)
    sh = dict(root=shoulder(0.02, 0.06, 0.0), pole=(0.6, 0.3, -0.7), hand=(0.2, -0.45, 1.0),
              thumb=(-1.0, -0.4, 0.0), clamp=True, fingers_="shaka")
    arm_to(c, "L", 6, (0.36, -0.12, 0.40), root=shoulder(0.02, 0.03, 0.0), pole=(0.6, 0.3, -0.7),
           hand=(0.2, -0.45, 1.0), thumb=(-1.0, -0.4, 0.0), clamp=True, fingers_="relaxed")
    arm_to(c, "L", 15, (0.38, -0.16, 0.56), i="out", **sh)
    arm_to(c, "L", 44, (0.38, -0.16, 0.56), **sh)
    arm_to(c, "L", 48, (0.37, -0.15, 0.53), **sh)
    for k, f in enumerate(range(17, 42, 5)):
        sg = 1.0 if k % 2 == 0 else -1.0
        c.k("hand_L", f, rot=(0.0, 0.0, 18.0 * sg), i="smooth", layer="wiggle")
    c.k("hand_L", 0, rot=(0, 0, 0), layer="wiggle")
    c.k("hand_L", 44, rot=(0, 0, 0), layer="wiggle")
    relaxed_arms(c, 57)
    nod(c, 20, amp=7.0, dur=11)
    nod(c, 33, amp=5.0, dur=11)
    mouth(c, 16, shape=OPEN_SMILE, open_=0.2, width=0.6, i="smooth")
    mouth(c, 44, shape=SMILE, width=0.6, i="smooth")
    brow_raise(c, 16, side="L", up=0.9, dur=18)
    lids(c, 22, up=0.55, low=0.12, shape=OPEN)
    lids(c, 44, up=0.35, low=0.08, shape=OPEN)
    body(c, 52, turn=0.0, lean=-3.0, tilt=-3.0, x=0.006)
    head(c, 52, turn=0.0, tilt=4.0)
    fx(c, 20, blush=0.3)
    fx(c, 52, blush=0.15)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def lazy_high_five():
    c = own_clip("lazy_high_five", 40, False, 1, "L S F",
                 "A lazy high five with the pointer up toward +X: the hand floats up slow, palm out, the fingers "
                 "spread; the pointer meets it (high_five) with a little bounce of the hand; it shakes it out, cool")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    body(c, 10, turn=12.0, tilt=4.0, lean=-2.0)
    head(c, 10, turn=8.0, tilt=-2.0, down=-6.0)
    hi = dict(root=shoulder(0.0, 0.08, 0.0), pole=(0.6, 0.5, -0.5), hand=(0.35, -0.25, 1.0),
              thumb=(-0.6, -0.8, 0.0), clamp=True)
    arm_to(c, "L", 14, (0.40, -0.12, 0.64), i="ease", fingers_="spread", **hi)
    arm_to(c, "L", 18, (0.41, -0.12, 0.65), fingers_="spread", **hi)
    arm_to(c, "L", 20, (0.38, -0.12, 0.61), i="snap", fingers_="spread", **hi)
    arm_to(c, "L", 24, (0.40, -0.12, 0.64), fingers_="spread", **hi)
    for f, a in ((26, 1.0), (28, -1.0), (30, 1.0), (32, 0.0)):
        c.k("hand_L", f, rot=(0.0, 18.0 * a, 0.0), i="smooth", layer="shake")
    c.k("hand_L", 0, rot=(0, 0, 0), layer="shake")
    relaxed_arms(c, 36)
    squash(c, 18, 1.0)
    squash(c, 20, 0.97, i="snap")
    squash(c, 24, 1.0)
    brows(c, 12, up=0.5, tilt=-4.0)
    brows(c, 20, up=0.9, tilt=2.0, i="snap")
    brows(c, 28, up=-0.15, tilt=-4.0)
    mouth(c, 14, shape=SMILE, width=0.6, i="const")
    mouth(c, 20, shape=OPEN_SMILE, open_=0.3, width=0.6, i="const")
    mouth(c, 28, shape=SMILE, width=0.6, i="const")
    gaze(c, 10, 0.5, 0.6)
    body(c, 36, turn=0.0, lean=-3.0, tilt=-3.0, x=0.006)
    head(c, 36, turn=0.0, tilt=4.0, down=-2.0)
    c.event("high_five", 20)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def snap_nod():
    c = own_clip("snap_nod", 66, False, 1, "S F",
                 "Nods along to a beat only it hears, snapping its fingers on it with one hand then the other "
                 "(finger_snap), eyes shut behind the shades, a little shoulder roll and a toe tap; it opens its "
                 "eyes, a slow 'yeah' nod and a smile")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    for k, f0 in enumerate(range(6, 54, 12)):
        side = "L" if k % 2 == 0 else "R"
        snap_fingers(c, side, f0)
        other = "R" if side == "L" else "L"
        arm_to(c, other, f0 + 2, (0.38, -0.12, 0.40), root=shoulder(0.02, 0.02, 0.0), pole=(0.6, 0.5, -0.6),
               hand=(0.1, -0.4, 1.0), thumb=(-1.0, -0.4, 0.0), clamp=True, fingers_="relaxed")
        head(c, f0 + 1, down=0.0, i="smooth", layer="nod")
        head(c, f0 + 3, down=7.0, i="out", layer="nod")
        head(c, f0 + 9, down=0.0, i="smooth", layer="nod")
        body(c, f0 + 2, tilt=2.0 if side == "L" else -2.0, i="smooth", layer="roll")
        toe_tap(c, "L", f0 + 1, 14.0, dur=8)
        c.event("finger_snap" if k == 0 else "finger_snap_%d" % (k + 1), f0 + 2)
    head(c, 0, down=0.0, layer="nod")
    body(c, 0, tilt=0.0, layer="roll")
    body(c, 56, tilt=0.0, layer="roll")
    c.k("foot_L", 0, rot=(0, 0, 0), layer="tap")
    c.plant("L", 0, w=1.0, off=(0, 0, 0))
    relaxed_arms(c, 62)
    head(c, 54, down=-4.0, tilt=5.0, i="smooth")
    head(c, 58, down=6.0, tilt=4.0, i="smooth")
    head(c, 66, down=0.0, tilt=0.0)
    lids(c, 6, up=1.0, shape=HAPPY, i="const")
    lids(c, 54, up=0.35, shape=OPEN, i="const")
    mouth(c, 6, shape=SMILE, width=0.6, i="const")
    mouth(c, 56, shape=SMILE, width=0.75, i="smooth")
    mouth(c, 66, shape=SMILE, width=0.4)
    brows(c, 6, up=0.2, tilt=-2.0)
    brows(c, 56, up=0.4, tilt=-4.0)
    brows(c, 64, up=-0.15, tilt=-4.0)
    follow(c, stem_gain=0.8, limb_gain=0.0)
    return c


def slow_dance():
    c = own_clip("slow_dance", 120, False, 2, "S F",
                 "A slow groove, eyes shut: the hips sway, the arms roll in a slow wave out and in, a lazy turn one "
                 "way and back, a shoulder shimmy; it ends with a little snap and a smile")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    for k, f0 in enumerate(range(8, 98, 18)):
        sg = 1.0 if k % 2 == 0 else -1.0
        body(c, f0, tilt=8.0 * sg, turn=16.0 * sg, x=0.024 * sg, lean=-4.0, i="smooth")
        head(c, f0 + 5, tilt=-6.0 * sg, down=5.0, turn=-6.0 * sg, i="smooth")
        squash(c, f0, 0.95, i="smooth")
        squash(c, f0 + 9, 1.03, i="smooth")
        for side, ph in (("L", 0.0), ("R", 1.0)):
            s2 = sg * (1.0 if side == "L" else -1.0)
            arm_to(c, side, f0 + int(4 * ph), (0.36 + 0.035 * s2, -0.18, 0.44 + 0.10 * s2), root=shoulder(0.02, 0.04, 0.0),
                   pole=(0.6, 0.4, -0.6), hand=(0.3, -0.4, 0.8), thumb=(-1.0, -0.3, 0.2), i="smooth", clamp=True,
                   fingers_="relaxed")
        c.plant("L", f0, w=1.0, off=(0.02 * sg, 0.0, 0.0), i="smooth")
        c.plant("R", f0, w=1.0, off=(0.02 * sg, 0.0, 0.0), i="smooth")
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 112, w=1.0, off=(0, 0, 0))
    squash(c, 0, 1.0)
    squash(c, 112, 1.0)
    body(c, 112, tilt=-3.0, turn=0.0, x=0.006, lean=-3.0)
    head(c, 112, tilt=4.0, down=-2.0, turn=0.0)
    snap_fingers(c, "L", 108)
    relaxed_arms(c, 118)
    hand_on_hip(c, "R", 114)
    lids(c, 6, up=1.0, shape=HAPPY, i="const")
    lids(c, 110, up=0.35, shape=OPEN, i="const")
    mouth(c, 6, shape=SMILE, width=0.5, i="const")
    mouth(c, 110, shape=SMILE, width=0.7, i="const")
    brows(c, 6, up=0.25, tilt=2.0)
    brows(c, 112, up=-0.15, tilt=-4.0)
    osc(c, "leaf", "rot", 1, 8.0, 36, f0=8, f1=98, layer="sway")
    c.k("leaf", 0, rot=(0, 0, 0), layer="sway")
    c.event("finger_snap", 110)
    follow(c, stem_gain=0.8, limb_gain=0.0)
    return c


def air_guitar():
    c = own_clip("air_guitar", 90, False, 2, "S B F",
                 "Air guitar: the left hand up on the neck out to its side, the right strumming at its belly "
                 "(strum), the head banging slow to it, a lean back on the big note; a windmill strum up high, a "
                 "ting, and it holds the pose")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    neck = dict(root=shoulder(0.02, 0.04, 0.0), pole=(0.4, 0.4, -0.8), hand=(0.3, -0.6, 0.6),
                thumb=(-0.8, 0.0, 0.6), clamp=True, fingers_="hold")
    arm_to(c, "L", 10, (0.44, -0.18, 0.46), **neck)
    for f in range(14, 60, 6):
        arm_to(c, "L", f, (0.44 + 0.01 * math.sin(f), -0.18, 0.46 + 0.012 * math.cos(f * 0.7)), i="smooth", **neck)
    arm_to(c, "L", 74, (0.44, -0.18, 0.48), **neck)
    for k, f in enumerate(range(12, 58, 4)):
        up = k % 2 == 0
        # the strum at its hip, the elbow out to the side and bent, the wrist doing the work
        arm_to(c, "R", f, (0.33, -0.22, 0.31 if up else 0.24), root=shoulder(0.0, 0.0, 0.0), pole=(1.0, 0.2, 0.2),
               hand=(-0.55, -0.35, -0.75 if up else -0.45), thumb=(0.0, -1.0, 0.0), i="smooth", clamp=True,
               fingers_="pinch")
        if up:
            c.event("strum" if k == 0 else "strum_%d" % (k // 2 + 1), f)
    # the windmill: up, round, down hard
    # (down hard out beside its hip, the elbow a touch bent, so the arm stays beside it as it turns back: thrown
    # straight down past its belly it hid along its edge)
    for f, (x, y, z) in ((60, (0.30, -0.24, 0.62)), (63, (0.38, -0.24, 0.70)), (66, (0.40, -0.24, 0.50)),
                         (68, (0.38, -0.22, 0.31))):
        arm_to(c, "R", f, (x, y, z), root=shoulder_at(20.0, 0.46), pole=(0.8, 0.2, -0.55), i="snap" if f == 68 else
               "smooth", clamp=True, fingers_="pinch")
    arm_to(c, "R", 80, (0.40, -0.20, 0.30), root=shoulder(0.0, 0.0, 0.0), pole=(1.0, 0.2, 0.2), clamp=True,
           fingers_="pinch")
    relaxed_arms(c, 88)
    body(c, 10, tilt=-6.0, turn=12.0, lean=2.0)
    body(c, 54, tilt=-6.0, turn=12.0, lean=2.0)
    body(c, 62, tilt=-8.0, turn=10.0, lean=-10.0)
    body(c, 68, tilt=-4.0, turn=10.0, lean=8.0, i="snap")
    body(c, 80, tilt=-4.0, turn=10.0, lean=4.0)
    body(c, 88, tilt=-3.0, turn=0.0, lean=-3.0, x=0.006)
    for f0 in range(14, 56, 8):
        head(c, f0, down=0.0, i="smooth", layer="bang")
        head(c, f0 + 3, down=8.0, i="out", layer="bang")
        head(c, f0 + 7, down=0.0, i="smooth", layer="bang")
    head(c, 0, down=0.0, layer="bang")
    head(c, 62, down=-14.0)
    head(c, 68, down=6.0, i="snap")
    head(c, 80, down=0.0)
    c.plant("L", 0, w=1.0, off=(0, 0, 0))
    c.plant("R", 0, w=1.0, off=(0, 0, 0))
    c.plant("R", 10, off=(-0.04, 0.02, 0.0))
    c.plant("R", 84, off=(-0.04, 0.02, 0.0))
    c.plant("R", 88, off=(0, 0, 0))
    squash_track(c, [(0, 1.0, "ease"), (62, 1.05, "ease"), (68, 0.94, "snap"), (74, 1.0, "ease")])
    ting(c, 68, 75)
    lids(c, 14, up=1.0, shape=CLOSED, i="const")
    lids(c, 70, up=0.35, shape=OPEN, i="const")
    mouth(c, 14, shape=OPEN_SMILE, open_=0.3, width=0.5, i="const")
    mouth(c, 62, shape=O, open_=0.6, i="const")
    mouth(c, 70, shape=SMILE, width=0.8, i="const")
    brows(c, 14, up=0.6, tilt=4.0)
    brows(c, 62, up=1.0, tilt=8.0)
    brows(c, 72, up=-0.15, tilt=-4.0)
    leaf_flick(c, 66, amp=1.0)
    follow(c, stem_gain=1.0, limb_gain=0.0)
    # the windmill and its held pose snappier, to the Trip antic's length
    return retime(c, 78, [(0, 0), (60, 60), (90, 78)])


def sip_juice():
    c = own_clip("sip_juice", 90, False, 2, "S B F",
                 "Pulls a little juice box from behind its back and sips from the straw (sip), the cheeks working, a "
                 "long 'ahh', an approving nod at the box; one more sip: empty, a long slurp (sip_2), the cheeks "
                 "sucked in; it holds the box out and peers at it over its glasses, gives it a little shake, a "
                 "shrug, tucks it away behind its back and pushes its glasses back up")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    behind = dict(root=shoulder_at(-15.0, 0.43), pole=(1.0, 0.3, -0.2), hand=(-0.8, 0.35, -0.25),
                  thumb=(0.0, 0.0, 1.0), clamp=True, fingers_="hold")
    arm_to(c, "L", 10, (0.17, 0.22, 0.27), **behind)
    arm_to(c, "L", 12, (0.17, 0.22, 0.28), **behind)
    # out round its side on the way, never through it
    arm_to(c, "L", 16, (0.40, -0.02, 0.33), root=shoulder(0.0, 0.0, 0.0), pole=(0.8, 0.4, -0.4), fingers_="hold")
    # the box at the mouth: turned half round so its straw bends back into the mouth, the hand round its side
    centre, loc = juice_at_mouth()
    c.k("juice", 0, loc=(0, 0, 0), rot=(0, 0, 0))
    c.k("juice", 11, loc=(0, 0, 0), rot=(0, 0, 0), i="const")
    c.k("juice", 22, loc=loc, rot=(0.0, 0.0, 180.0))
    c.k("juice", 83, loc=(0, 0, 0), rot=(0, 0, 0), i="const")
    hold = dict(root=shoulder_at(55.0, 0.42), pole=(0.6, 0.0, -0.8), hand=(-0.25, -0.45, -0.85),
                thumb=(-0.9, 0.2, 0.0), clamp=True, fingers_="hold")
    palm = (centre[0] + S.JUICE_SIZE[0] / 2 + 0.014, centre[1] - 0.004, centre[2] + 0.004)
    arm_to(c, "L", 22, palm, **hold)
    arm_to(c, "L", 36, palm, **hold)
    away = (palm[0] + 0.12, palm[1] + 0.02, palm[2] - 0.04)
    arm_to(c, "L", 42, away, **hold)
    arm_to(c, "L", 46, away, **hold)
    arm_to(c, "L", 51, palm, **hold)
    arm_to(c, "L", 60, palm, **hold)
    # held out ahead to peer at, then a little shake
    out = (palm[0] + 0.12, palm[1] - 0.14, palm[2] - 0.09)
    arm_to(c, "L", 66, out, **hold)
    for k, f in enumerate(range(69, 76, 2)):
        sg = 1.0 if k % 2 == 0 else -1.0
        arm_to(c, "L", f, (out[0], out[1], out[2] + 0.012 * sg), i="smooth", **hold)
    arm_to(c, "L", 76, out, **hold)
    arm_to(c, "L", 79, (0.40, -0.02, 0.32), root=shoulder(0.0, 0.0, 0.0), pole=(0.8, 0.4, -0.4), fingers_="hold")
    arm_to(c, "L", 82, (0.17, 0.22, 0.28), **behind)
    arm_to(c, "L", 84, (0.17, 0.22, 0.27), **behind)
    # (the right hand only on its way down off its glasses as the clip ends: the engine's fade lowers it)
    arm(c, "L", 90, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    fingers(c, "L", 90, "relaxed")
    arm_to(c, "R", 90, (0.24, -0.36, 0.34), root=shoulder_at(40.0, 0.46), pole=(0.75, 0.0, -0.65),
           hand=(-0.42, 0.20, 1.0), thumb=(-1.0, -0.5, -0.2), clamp=True, fingers_="relaxed")
    attach(c, "juice", "L", 12, 84, at=22)
    head(c, 16, down=6.0, tilt=2.0)
    head(c, 36, down=6.0, tilt=2.0)
    head(c, 42, down=-6.0, tilt=6.0, turn=10.0)
    head(c, 48, down=-4.0, tilt=6.0, turn=10.0)
    head(c, 53, down=6.0, tilt=2.0, turn=0.0)
    head(c, 61, down=6.0, tilt=2.0)
    head(c, 67, down=12.0, tilt=-8.0, turn=6.0)
    head(c, 76, down=12.0, tilt=-8.0, turn=6.0)
    head(c, 80, down=-2.0, tilt=8.0, turn=0.0)
    head(c, 88, down=0.0, tilt=4.0)
    nod(c, 44, amp=6.0)
    # the first sip: the cheeks working
    mouth(c, 24, shape=POUT, open_=0.15, i="const")
    for f in range(27, 36, 4):
        squash(c, f, 0.985, i="smooth")
        squash(c, f + 2, 1.0, i="smooth")
    # the second: empty, a long slurp, the cheeks sucked in
    mouth(c, 52, shape=POUT, open_=0.05, width=-0.4, i="const")
    squash_track(c, [(0, 1.0, "ease"), (53, 1.0, "ease"), (56, 1.03, "smooth"), (58, 0.99, "smooth"),
                     (60, 1.03, "smooth"), (63, 1.0, "ease")])
    mouth(c, 38, shape=O, open_=0.35, i="const")
    mouth(c, 42, shape=SMILE, width=0.7, i="const")
    mouth(c, 64, shape=FLAT, width=0.2, i="const")
    mouth(c, 78, shape=SMILE, width=0.35, i="smooth")
    brows(c, 24, up=0.3, tilt=2.0)
    brows(c, 40, up=0.7, tilt=-4.0)
    brows(c, 48, up=-0.15, tilt=-4.0)
    brows(c, 54, up=0.4, tilt=4.0)
    brows(c, 66, up=0.9, tilt=-6.0, side="L")
    brows(c, 66, up=0.0, tilt=-4.0, side="R")
    brows(c, 80, up=0.5, tilt=4.0)
    brows(c, 88, up=-0.15, tilt=-4.0)
    fx(c, 28, blush=0.35, sheen=0.2)
    fx(c, 50, blush=0.15, sheen=0.0)
    lids(c, 26, up=0.7)
    lids(c, 38, up=1.0, shape=HAPPY, i="const")
    lids(c, 48, up=0.35, shape=OPEN, i="const")
    lids(c, 55, up=0.8, low=0.2, shape=OPEN, i="smooth")
    lids(c, 64, up=0.25, low=0.05, shape=OPEN, i="smooth")
    lids(c, 80, up=0.35, low=0.08, shape=OPEN)
    # the glasses slip as it peers down at the box, the eyes over them; the right hand pushes them back up
    glasses(c, 63, 0.0)
    glasses(c, 68, 1.0)
    glasses(c, 82, 1.0)
    gaze(c, 64, 0.3, -0.45)
    gaze(c, 78, 0.0, 0.0)
    push_glasses(c, "R", 78, 1.0, approach=(0.03, 0.03, 0.02))
    push_glasses(c, "R", 82, 1.0)
    push_glasses(c, "R", 86, 0.0, i="out")
    glasses(c, 86, 0.0, i="out")
    arm(c, "R", 72, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    # the shrug
    body(c, 78, lean=-4.0, z=0.008)
    body(c, 88, lean=-3.0, tilt=-3.0, z=0.0, x=0.006)
    c.event("sip", 26)
    c.event("sip_2", 54)
    c.event("glasses_push", 86)
    follow(c, stem_gain=0.8, limb_gain=0.2)
    return c


def _watch_check(c, f_lower, f_look, f_back, f_push, hold_brow=12):
    """Lowers its glasses with a finger, lifts its right wrist and checks it as a watch over the frame, a brow
    up; then pushes the glasses back up with the same finger as the wrist goes down."""
    watch = dict(root=shoulder_at(62.0, 0.43), pole=(0.8, 0.1, -0.6), hand=(-0.9, -0.25, 0.1),
                 thumb=(0.0, 0.0, 1.0), clamp=True, fingers_="fist")
    head_rot = (14.0, 0.0, -12.0)
    # the finger hooks the bridge and draws the glasses down its nose
    push_glasses(c, "L", f_lower - 4, 0.0, approach=(0.03, 0.04, 0.02))
    push_glasses(c, "L", f_lower, 0.0)
    push_glasses(c, "L", f_lower + 5, 1.0, head_rot=head_rot)
    glasses(c, f_lower, 0.0)
    glasses(c, f_lower + 5, 1.0)
    arm(c, "L", f_lower + 11, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    fingers(c, "L", f_lower + 11, "relaxed")
    # the wrist up as a watch, the head down to it, the eyes over the frame
    arm_to(c, "R", f_look, (0.17, -0.40, 0.37), **watch)
    arm_to(c, "R", f_back, (0.17, -0.40, 0.37), **watch)
    head(c, f_look, down=head_rot[0], turn=head_rot[2])
    head(c, f_back, down=head_rot[0], turn=head_rot[2])
    gaze(c, f_look, -0.5, -0.5)
    brow_raise(c, f_look + 2, side="R", up=1.0, dur=hold_brow)
    glasses(c, f_push - 2, 1.0)
    # the wrist down slowly; the finger pushes the glasses back up, the eyes on you
    arm(c, "R", f_back + 10, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    fingers(c, "R", f_back + 10, "relaxed")
    head(c, f_push, down=0.0, tilt=3.0, turn=0.0)
    gaze(c, f_push - 3, 0.0, 0.0)
    push_glasses(c, "L", f_push - 4, 1.0, approach=(0.03, 0.03, 0.02))
    push_glasses(c, "L", f_push - 1, 1.0)
    push_glasses(c, "L", f_push + 3, 0.0, i="out")
    glasses(c, f_push - 1, 1.0)
    glasses(c, f_push + 3, 0.0, i="out")


def watch_glance():
    c = own_clip("watch_glance", 45, False, 1, "S B",
                 "A meeting soon: a finger draws its glasses down its nose, it lifts its wrist and checks it as a "
                 "watch over the frame, a brow going up; unbothered, it lowers the wrist slowly and pushes the "
                 "glasses back up with one finger (glasses_push)")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    _watch_check(c, 8, 12, 25, 33, hold_brow=13)
    relaxed_arms(c, 42)
    mouth(c, 14, shape=O, open_=0.12, width=-0.2, i="smooth")
    mouth(c, 28, shape=SMILE, width=0.45, i="smooth")
    c.event("glasses_push", 35)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c

MOON_TURN = 55.0      # turned toward its travel's other way (+X) while it slides back (-X)
MOON_STEP = 0.04      # how far it slides back a step (m): the foot on its toe stays where it is
MOON_TOE = 34.0       # the foot up on its toe (degrees)


def _moon_foot(side, x, toe):
    """A plant offset for a moonwalking foot: `x` its world x off the rest stance turned MOON_TURN, `toe` up on
    its toe (heel up) or flat."""
    a = foot_at_turn(side, MOON_TURN)
    return (a[0] + x, a[1], 0.07 * math.sin(math.radians(MOON_TOE)) if toe else 0.0)


def moonwalk_lap():
    c = own_clip("moonwalk_lap", 84, False, 2, "S F",
                 "A moonwalk lap: a pop of the shoulders and it turns its side to you, its face still yours; it "
                 "slides back four steps, one foot up on its toe while the other slides flat behind it, swapping on "
                 "the beat, the head nodding it, arms loose; a smooth spin on the spot, and it glides back to where "
                 "it was leaning into it; square to you again it slides its glasses up a touch with one finger, a "
                 "ting, and leans back")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    T, n, f0, dur = MOON_TURN, 4, 9, 9
    # the set-up: a dip, a pop of the shoulders, its side to you
    squash_track(c, [(0, 1.0, "ease"), (4, 0.95, "ease"), (8, 1.03, "out"), (12, 1.0, "ease")])
    body(c, 4, lean=3.0, tilt=-2.0, turn=0.0)
    body(c, f0, lean=-4.0, tilt=-3.0, turn=T, x=0.0, i="linear")
    head(c, 4, down=4.0)
    head(c, f0, turn=-30.0, tilt=4.0, down=-2.0)
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 4, w=1.0, off=(0, 0, 0))
    for side in ("L", "R"):
        c.plant(side, f0, w=1.0, off=_moon_foot(side, 0.0, False))
        c.k("foot_" + side, 0, rot=(0, 0, 0))
        c.k("foot_" + side, f0, rot=(0, 0, 0))
    # the slide back: the foot on its toe stays put, the flat one slides back past it; they swap on each beat
    rel = {"L": 0.0, "R": 0.0}
    for k in range(n):
        fa, fb = f0 + dur * k, f0 + dur * (k + 1)
        toe, flat = ("R", "L") if k % 2 == 0 else ("L", "R")
        b0, b1 = -MOON_STEP * k, -MOON_STEP * (k + 1)
        half = MOON_STEP / 2.0
        if k == 0:
            rel = {toe: -half, flat: half}
        # the swap, quick: the toe foot pops up, the flat one drops
        c.plant(toe, fa, off=_moon_foot(toe, b0 + rel[toe], False), i="out")
        c.plant(toe, fa + 2, off=_moon_foot(toe, b0 - half, True), i="linear")
        c.plant(toe, fb, off=_moon_foot(toe, b0 - half, True), i="linear")
        c.k("foot_" + toe, fa, rot=(0, 0, 0), i="out")
        c.k("foot_" + toe, fa + 2, rot=(MOON_TOE, 0, 0), i="linear")
        c.k("foot_" + toe, fb, rot=(MOON_TOE, 0, 0), i="linear")
        c.plant(flat, fa, off=_moon_foot(flat, b0 + half, k > 0), i="out")
        c.plant(flat, fa + 2, off=_moon_foot(flat, b0 + half - 2 * MOON_STEP * 2 / dur, False), i="linear")
        c.plant(flat, fb, off=_moon_foot(flat, b1 - half, False), i="linear")
        c.k("foot_" + flat, fa, rot=(MOON_TOE if k > 0 else 0.0, 0, 0), i="out")
        c.k("foot_" + flat, fa + 2, rot=(0, 0, 0), i="linear")
        c.k("foot_" + flat, fb, rot=(0, 0, 0), i="linear")
        rel = {toe: half, flat: -half}
        # the body slides back smooth, a little bob on each swap, the head nodding the beat
        body(c, fa, lean=-4.0, tilt=-3.0, turn=T, x=b0, i="linear")
        body(c, fa, z=0.0, layer="bob", i="out")
        body(c, fa + 2, z=0.008, layer="bob", i="smooth")
        body(c, fa + 6, z=0.0, layer="bob", i="smooth")
        nod(c, fa + 1, amp=6.0, dur=7)
        sw = 1.0 if k % 2 == 0 else -1.0
        arm(c, "L", fa + 2, raise_=22.0 + 4.0 * sw, fwd=-6.0 + 14.0 * sw, elbow=48.0, wrist=30.0, i="smooth")
        arm(c, "R", fa + 2, raise_=24.0 - 4.0 * sw, fwd=-6.0 - 14.0 * sw, elbow=44.0, wrist=30.0, i="smooth")
    end = f0 + dur * n
    xb = -MOON_STEP * n
    body(c, 0, z=0.0, layer="bob")
    body(c, end, lean=-4.0, tilt=-3.0, turn=T, x=xb)
    body(c, end, z=0.0, layer="bob")
    for side in ("L", "R"):
        c.plant(side, end, off=_moon_foot(side, xb, False))
        c.k("foot_" + side, end, rot=(0, 0, 0))
        fingers(c, side, f0, "relaxed")
    # a smooth spin on the spot, arms drawn in
    plant_both(c, end + 1, w=1.0)
    plant_both(c, end + 3, w=0.0)
    legs(c, end + 2)
    legs(c, end + 5, out=-4.0, foot_up=8.0)
    legs(c, end + 10, out=-4.0, foot_up=8.0)
    legs(c, end + 12)
    body(c, end + 2, lean=-2.0, tilt=0.0, turn=T, x=xb, z=0.01)
    body(c, end + 11, lean=-2.0, tilt=0.0, turn=T + 360.0, x=xb, z=0.0)
    for side in ("L", "R"):
        arm(c, side, end + 4, raise_=4.0, fwd=6.0, elbow=70.0, wrist=10.0)
        arm(c, side, end + 10, raise_=4.0, fwd=6.0, elbow=70.0, wrist=10.0)
    head(c, end + 2, turn=0.0, tilt=0.0, down=0.0)
    squash_track(c, [(end, 1.0, "ease"), (end + 3, 1.04, "out"), (end + 10, 1.02, "ease"), (end + 12, 0.97, "out"),
                     (end + 15, 1.0, "ease")])
    # the glide home toward +X, leaning into it, both feet flat and sliding
    g0, g1 = end + 12, end + 24
    for side in ("L", "R"):
        c.plant(side, g0, w=1.0, off=_moon_foot(side, xb, False))
    plant_both(c, g0 - 1, w=0.0)
    for side, ahead in (("L", 0.025), ("R", -0.015)):
        c.plant(side, g0 + 2, off=_moon_foot(side, xb + ahead, False))
        c.plant(side, g1 - 2, off=_moon_foot(side, ahead, False))
    body(c, g0 + 2, lean=-5.0, tilt=10.0, turn=T + 360.0 - 15.0, x=xb)
    body(c, g1 - 2, lean=-5.0, tilt=8.0, turn=T + 360.0 - 15.0, x=0.0)
    head(c, g0 + 2, turn=-22.0, tilt=-6.0, down=-3.0)
    head(c, g1 - 2, turn=-22.0, tilt=-6.0, down=-3.0)
    arm(c, "L", g0 + 3, raise_=8.0, fwd=-16.0, elbow=20.0, wrist=10.0)
    arm(c, "R", g0 + 3, raise_=14.0, fwd=-24.0, elbow=24.0, wrist=12.0)
    leaf(c, 0, lift=0.0, swing=0.0)
    leaf(c, f0, lift=6.0, swing=6.0)
    leaf(c, end, lift=6.0, swing=6.0)
    leaf(c, g0 + 2, lift=-10.0, swing=-8.0)
    leaf(c, g1, lift=0.0, swing=0.0)
    # square to you: a finger slides the glasses up a touch, a ting, a lean back
    fz = 84
    body(c, g1 + 2, lean=-4.0, tilt=-3.0, turn=360.0, x=0.0)
    body(c, fz, lean=-3.0, tilt=-3.0, turn=360.0, x=0.006)
    head(c, g1 + 2, turn=0.0, tilt=4.0, down=-2.0)
    for side in ("L", "R"):
        c.plant(side, g1 + 2, off=(0.0, 0.0, 0.0))
        c.plant(side, fz, off=(0.0, 0.0, 0.0))
        c.k("foot_" + side, g1 + 2, rot=(0, 0, 0))
    push_glasses(c, "L", g1 + 1, 0.15, approach=(0.03, 0.03, 0.02))
    push_glasses(c, "L", g1 + 4, 0.15)
    push_glasses(c, "L", g1 + 7, 0.0, i="out")
    glasses(c, g1 - 4, 0.0)
    glasses(c, g1 + 4, 0.15)
    glasses(c, g1 + 7, 0.0, i="out")
    ting(c, g1 + 8, g1 + 14)
    # (the left hand stays on its glasses till they are up: no drop to its side between the two)
    arm(c, "L", fz, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    fingers(c, "L", fz, "relaxed")
    arm(c, "R", g1 + 4, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    fingers(c, "R", g1 + 4, "relaxed")
    hand_on_hip(c, "R", fz - 2)
    # the face: cool, half shut, a wider smile while it slides
    chill(c, f0, smile=0.6, brow=0.25)
    lids(c, f0, up=0.55, low=0.1, shape=OPEN, tilt=-4.0)
    lids(c, end, up=0.35, low=0.08, shape=OPEN, tilt=-3.0)
    brow_raise(c, g1 + 6, side="L", up=1.0, dur=8)
    mouth(c, g1 + 8, shape=SMILE, width=0.7, i="const")
    fx(c, g1 + 8, blush=0.3, sheen=0.5)
    fx(c, fz, blush=0.15, sheen=0.0)
    c.event("glasses_push", g1 + 7)
    c.event("ting", g1 + 8)
    follow(c, stem_gain=1.0, limb_gain=0.4)
    return c


def remark_cool():
    c = own_clip("remark_cool", 36, False, 1, "S B",
                 "A remark said, the Melow way: chin up to glance at its bubble over the frame of its glasses, a brow "
                 "up; a lazy nod at you and a little point of the finger: 'you know it'")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    head(c, 6, down=-10.0, tilt=6.0, turn=4.0)
    glasses(c, 4, 0.0)
    glasses(c, 9, 1.0)
    glasses(c, 18, 1.0)
    glasses(c, 24, 0.0, i="out")
    gaze(c, 5, 0.25, 0.75)
    gaze(c, 16, 0.0, 0.0)
    brows(c, 6, up=0.9, tilt=-6.0, side="L")
    brows(c, 6, up=0.2, tilt=-4.0, side="R")
    brows(c, 24, up=-0.15, tilt=-4.0)
    head(c, 15, down=-6.0, tilt=5.0, turn=2.0)
    nod(c, 17, amp=9.0, dur=9)
    # the point at you, lazy: the hand comes up from its side, the index out, a little flick
    pt = dict(root=shoulder(0.03, 0.03, 0.0), pole=(0.4, 0.3, -0.9), thumb=(0.0, 0.0, 1.0), clamp=True)
    arm_to(c, "L", 16, (0.40, -0.22, 0.40), hand=(0.55, -0.8, 0.15), fingers_="gun", **pt)
    arm_to(c, "L", 19, (0.42, -0.25, 0.43), hand=(0.55, -0.8, 0.40), i="snap", fingers_="gun", **pt)
    arm_to(c, "L", 26, (0.40, -0.22, 0.40), hand=(0.55, -0.8, 0.15), fingers_="gun", **pt)
    relaxed_arms(c, 34)
    mouth(c, 6, shape=SMILE, width=0.45, i="smooth")
    mouth(c, 17, shape=SMILE, width=0.75, i="smooth")
    mouth(c, 34, shape=SMILE, width=0.4)
    head(c, 34, down=0.0, tilt=0.0, turn=0.0)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


PLAY = [finger_guns, shaka, lazy_high_five, snap_nod, slow_dance, air_guitar, sip_juice, watch_glance, moonwalk_lap,
        remark_cool]
