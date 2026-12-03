"""The clips only Melow has (its walk is melow_clips_walk.py): its ways of being held, its cool landing, its sleep and waking, and its
idle scenes (docs/melow.md)."""

import math

from melow_clips import (LOUNGE, CLOSED, DIZZY, FLAT, HAPPY, O, OPEN, OPEN_SMILE, POUT, SMILE, WIDE,  # noqa: F401
                         WOBBLY, YAWN, arm, arm_to, arms, asleep_face, blink, body, brow_raise, brows, bridge_point,
                         chill, fingers, floor_z, follow, fx, gaze, glasses, hand_by_head, hand_on_hip, hands, hands_behind_back,
                         hands_behind_head, head, hop, jump, leaf, leaf_flick, leg, legs, lens, lids, lounge_legs,
                         lounge_pose, mouth,
                         nod, osc, own_clip, plant_both, retime, push_glasses, relaxed_arms, rest_face, shoulder, shoulder_at,
                         snap_fingers, squash, squash_track, stance, stand, stem, ting, tiptoe)

def hands_behind_head_scene():
    c = own_clip("hands_behind_head", 90, False, 2, "S B F",
                 "Kicks back where it stands: laces its hands behind its head, leans back, crosses one foot over "
                 "the other, a long contented sigh; a lazy brow, a slow look round, and it uncrosses")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    hands_behind_head(c, 14)
    hands_behind_head(c, 74)
    body(c, 16, lean=-7.0, tilt=-4.0, x=0.006)
    body(c, 74, lean=-7.0, tilt=-4.0, x=0.006)
    head(c, 16, down=-6.0, tilt=5.0)
    head(c, 40, down=-6.0, tilt=5.0, turn=-10.0)
    head(c, 56, down=-6.0, tilt=5.0, turn=8.0)
    head(c, 72, down=-6.0, tilt=5.0, turn=0.0)
    # the right foot crosses over the left, toe down, and back
    c.plant("R", 0, w=1.0, off=(0, 0, 0))
    c.plant("R", 18, w=1.0, off=(0, 0, 0))
    c.plant("R", 20, w=1.0, off=(0.02, -0.01, 0.03), i="out")
    c.plant("R", 25, w=1.0, off=(0.15, -0.05, 0.045))
    c.plant("R", 72, w=1.0, off=(0.15, -0.05, 0.045))
    c.plant("R", 77, w=1.0, off=(0.03, -0.01, 0.03), i="in")
    c.plant("R", 80, w=1.0, off=(0, 0, 0))
    c.k("foot_R", 18, rot=(0, 0, 0))
    c.k("foot_R", 24, rot=(38.0, 0, -14.0))
    c.k("foot_R", 72, rot=(38.0, 0, -14.0))
    c.k("foot_R", 80, rot=(0, 0, 0))
    c.plant("L", 0, w=1.0, off=(0, 0, 0))
    squash_track(c, [(0, 1.0, "ease"), (26, 1.04, "ease"), (40, 0.97, "ease"), (50, 1.0, "ease")])
    lids(c, 26, up=0.6, low=0.1)
    lids(c, 44, up=0.35, low=0.08)
    mouth(c, 26, shape=O, open_=0.2, i="smooth")
    mouth(c, 40, shape=SMILE, open_=0.0, width=0.65)
    brow_raise(c, 48, side="L", up=1.0, dur=16)
    relaxed_arms(c, 86)
    stance(c, 86)
    fx(c, 30, blush=0.25, sheen=0.3)
    fx(c, 70, blush=0.15, sheen=0.0)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def _held_chill(c, f, i="ease"):
    body(c, f, z=-0.012, lean=-2.0, i=i)
    hands_behind_head(c, f, i=i)
    # crossed at the ankles, the right shin over the left, the toes pointed easy
    leg(c, "L", f, kick=2.0, out=-34.0, foot_up=-26.0, foot_turn=10.0, i=i)
    leg(c, "R", f, kick=20.0, out=-38.0, lift=0.01, foot_up=-30.0, foot_turn=-4.0, i=i)


def grabbed_chill():
    c = own_clip("grabbed_chill", 60, True, 1, "P S",
                 "Held and fine with it: hands behind its head, legs crossed and swinging, then one hand comes out "
                 "for a lazy 'carry on' flick of the fingers, a nod, and back behind its head")
    plant_both(c, 0, w=0.0)
    _held_chill(c, 0)
    squash(c, 0, 1.04)
    osc(c, "leg_L", "rot", 0, 6.0, 30, layer="swing")
    osc(c, "leg_R", "rot", 0, 6.0, 30, phase=0.3, layer="swing")
    hands_behind_head(c, 14, side="L")
    arm_to(c, "L", 22, (0.36, -0.22, 0.42), root=shoulder(0.03, 0.04, 0.0), pole=(0.6, 0.4, -0.7),
           hand=(0.3, -0.6, 0.6), thumb=(-1.0, 0.0, 0.2), clamp=True, fingers_="relaxed")
    arm_to(c, "L", 26, (0.38, -0.24, 0.42), root=shoulder(0.03, 0.04, 0.0), pole=(0.6, 0.4, -0.7),
           hand=(0.5, -0.7, 0.2), thumb=(-1.0, 0.0, 0.2), clamp=True, fingers_="open", i="snap")
    arm_to(c, "L", 32, (0.36, -0.22, 0.42), root=shoulder(0.03, 0.04, 0.0), pole=(0.6, 0.4, -0.7),
           hand=(0.3, -0.6, 0.6), thumb=(-1.0, 0.0, 0.2), clamp=True, fingers_="relaxed")
    hands_behind_head(c, 42, side="L")
    head(c, 0, turn=-6.0, tilt=3.0, i="smooth")
    head(c, 22, turn=6.0, tilt=-2.0, i="smooth")
    head(c, 44, turn=-6.0, tilt=3.0, i="smooth")
    nod(c, 26, amp=7.0)
    brow_raise(c, 22, side="L", up=1.0, dur=14)
    chill(c, 0, smile=0.45)
    mouth(c, 24, shape=SMILE, width=0.65, i="smooth")
    mouth(c, 40, shape=SMILE, width=0.45, i="smooth")
    glasses(c, 0, 0.0)
    gaze(c, 0, -0.2, 0.0)
    fx(c, 0, blush=0.15, sheen=0.0)
    lens(c, 0, glint=0.0, see=0.0)
    return c


def grabbed_spin_grab_glasses():
    c = own_clip("grabbed_spin_grab_glasses", 36, True, 1, "P S",
                 "Spun round fast: one hand clamps its glasses on, the other arm and the legs fly out, the leaf "
                 "flapping, the brows up over a stiff little smile; a wobble, and it keeps its cool (just)")
    plant_both(c, 0, w=0.0)
    push_glasses(c, "L", 0, 0.0, press=0.002)
    for f in range(0, 36, 6):
        a = 2.0 * math.pi * f / 36.0
        arm_to(c, "R", f, (0.42 + 0.05 * math.cos(a), -0.10, 0.48 + 0.08 * math.sin(a)), root=shoulder(0.0, 0.05, 0.0),
               pole=(0.3, 0.5, -0.8), clamp=True, i="smooth", fingers_="spread")
        leg(c, "L", f, out=24.0 + 8.0 * math.sin(a), kick=10.0 * math.cos(a), foot_up=-20.0, i="smooth")
        leg(c, "R", f, out=28.0 - 8.0 * math.sin(a), kick=-10.0 * math.cos(a), foot_up=-20.0, i="smooth")
        body(c, f, tilt=5.0 * math.sin(2 * a), lean=3.0 * math.cos(a), i="smooth")
        head(c, f, tilt=-4.0 * math.sin(2 * a + 0.5), i="smooth")
    squash(c, 0, 1.06)
    osc(c, "leaf", "rot", 1, 26.0, 6, layer="flap")
    osc(c, "stem_03", "rot", 1, 10.0, 6, phase=1.0, layer="flap")
    glasses(c, 0, 0.0)
    brows(c, 0, up=1.0, tilt=6.0)
    for f, a in ((8, 1.0), (16, -1.0), (24, 1.0)):
        brows(c, f, up=0.9 + 0.1 * a, tilt=6.0 + 3.0 * a, side="L", i="smooth")
    lids(c, 0, shape=WIDE, up=0.0, low=0.0)
    mouth(c, 0, shape=SMILE, open_=0.0, width=-0.1)
    mouth(c, 18, shape=WOBBLY, open_=0.05, width=0.3, i="const")
    lens(c, 0, glint=0.0, see=0.3)
    gaze(c, 0, 0.0, 0.0, pupil=0.7)
    fx(c, 0, blush=0.35, sheen=0.0)
    return c


def land_cool():
    c = own_clip("land_cool", 48, False, 1, "S Q R F",
                 "A hard landing (impact) taken cool, like a skater off a ramp: a deep round squash, turned three "
                 "quarters, one hand low ahead and the other arm out level behind for balance, and the glasses slip "
                 "all the way down its nose with a little bounce, its eyes over them; a beat; one hand comes up "
                 "beside its face and a finger pushes them back up (glasses_push), a ting, a nod: nailed it")
    stand(c)
    rest_face(c)
    glasses(c, 0, 0.2)
    squash_track(c, [(0, 0.88, "out"), (4, 0.96, "ease"), (8, 1.03, "ease"), (13, 0.99, "ease"), (18, 1.0, "ease")])
    body(c, 0, lean=14.0, z=-0.03, tilt=6.0, turn=18.0)
    body(c, 6, lean=6.0, z=-0.01, tilt=4.0, turn=16.0)
    body(c, 16, lean=3.0, z=0.0, tilt=2.0, turn=12.0)
    body(c, 26, lean=0.0, tilt=0.0, turn=4.0)
    body(c, 40, lean=-2.0, tilt=-2.0, turn=0.0)
    head(c, 0, turn=-14.0, down=-4.0)
    head(c, 16, turn=-8.0, down=-2.0)
    head(c, 26, turn=-2.0, down=2.0)
    head(c, 38, turn=0.0, down=0.0)
    # from fall_brace's pose (a hand holding the glasses on, the other arm out), so the quick blend in never jumps
    push_glasses(c, "L", 0, 0.2)
    arm_to(c, "R", 0, (0.44, -0.10, 0.50), root=shoulder(0.0, 0.05, 0.0), pole=(0.3, 0.5, -0.8), clamp=True,
           fingers_="spread")
    # the balance: one hand low ahead, the other arm out level behind, settling with a little overshoot
    arm_to(c, "L", 5, (0.40, -0.26, 0.26), root=shoulder(0.04, 0.0, 0.0), pole=(0.4, 0.5, -0.7), clamp=True,
           fingers_="open", i="out", hand=(0.4, -0.6, -0.5), thumb=(0.0, -0.4, 1.0))
    arm_to(c, "L", 14, (0.40, -0.25, 0.28), root=shoulder(0.04, 0.0, 0.0), pole=(0.4, 0.5, -0.7), clamp=True,
           fingers_="open", hand=(0.4, -0.6, -0.5), thumb=(0.0, -0.4, 1.0))
    # (out behind it over five frames: thrown back in three, the hand whirled)
    arm_to(c, "R", 5, (0.46, 0.10, 0.40), root=shoulder(-0.02, 0.04, 0.0), pole=(0.3, 0.5, -0.8), clamp=True,
           fingers_="spread", i="out")
    arm_to(c, "R", 8, (0.46, 0.09, 0.36), root=shoulder(-0.02, 0.04, 0.0), pole=(0.3, 0.5, -0.8), clamp=True,
           fingers_="open")
    arm_to(c, "R", 15, (0.45, 0.08, 0.37), root=shoulder(-0.02, 0.04, 0.0), pole=(0.3, 0.5, -0.8), clamp=True,
           fingers_="open")
    hand_on_hip(c, "R", 28)
    hand_on_hip(c, "R", 48)
    # the glasses slip down its nose, bounce, and sit low while it looks over them
    glasses(c, 2, 0.35, i="in")
    glasses(c, 6, 1.0, i="out")
    glasses(c, 9, 0.86)
    glasses(c, 12, 1.0)
    lids(c, 5, up=0.25, low=0.1, i="const")
    gaze(c, 5, 0.0, 0.0)
    blink(c, 15, base=0.25)
    # the left hand comes up beside its face, the index finds the bridge from the side, and pushes
    push_glasses(c, "L", 24, 1.0, approach=(0.10, 0.04, 0.08))
    push_glasses(c, "L", 29, 1.0)
    push_glasses(c, "L", 31, 1.0, press=0.001)
    push_glasses(c, "L", 35, 0.0, i="out")
    push_glasses(c, "L", 38, 0.0, approach=(0.05, 0.03, 0.02))
    glasses(c, 31, 1.0)
    glasses(c, 35, 0.0, i="out")
    arm(c, "L", 46, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    fingers(c, "L", 46, "relaxed")
    stance(c, 42)
    ting(c, 36, 42)
    nod(c, 37, amp=7.0)
    brows(c, 5, up=0.8, tilt=-6.0, side="L", i="const")
    brows(c, 5, up=-0.2, tilt=-4.0, side="R", i="const")
    brows(c, 31, up=-0.15, tilt=-4.0)
    mouth(c, 0, shape=FLAT, width=-0.2, i="const")
    mouth(c, 7, shape=SMILE, width=0.3, i="const")
    mouth(c, 35, shape=SMILE, width=0.7, i="const")
    leaf(c, 0, lift=-34.0, swing=10.0)
    leaf(c, 8, lift=6.0)
    leaf(c, 14, lift=0.0)
    c.event("impact", 0)
    c.event("dust_puff", 0)
    c.event("glasses_push", 34)
    c.event("ting", 36)
    follow(c, stem_gain=1.2, limb_gain=0.5)
    return c


def sleep_lounge():
    c = own_clip("sleep_lounge", 90, False, 2, "B M",
                 "Stirs in its lounge: a hand comes out from behind its head to scratch its rind lazily, a mumble, "
                 "the legs uncross and cross the other way, a snore, and the hand goes back (starts and ends in "
                 "sleep_loop's pose)")
    lounge_pose(c, 0)
    asleep_face(c, 0)
    c.k("cog", 0, scale=(1, 1, 1), loc=(0, 0, 0), layer="sq")
    arm_to(c, "L", 22, (0.26, -0.30, 0.30), root=shoulder_at(20.0, 0.44), pole=(0.7, 0.2, -0.6),
           hand=(-0.7, -0.4, 0.2), thumb=(0.0, 0.0, 1.0), clamp=True, fingers_="relaxed")
    for f, z in ((28, 0.32), (32, 0.28), (36, 0.32), (40, 0.28)):
        arm_to(c, "L", f, (0.26, -0.30, z), root=shoulder_at(20.0, 0.44), pole=(0.7, 0.2, -0.6),
               hand=(-0.7, -0.4, 0.2), thumb=(0.0, 0.0, 1.0), clamp=True, fingers_="relaxed", i="smooth")
    # back behind its head out round its side, over its shoulder (never through the melon)
    arm_to(c, "L", 48, (0.43, -0.02, 0.50), root=shoulder_at(0.0, 0.48), pole=(0.6, 0.3, -0.7),
           hand=(0.1, 0.3, 1.0), thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="relaxed")
    hands_behind_head(c, 56, side="L")
    hands_behind_head(c, 90, side="L")
    mouth(c, 26, shape=WOBBLY, open_=0.1, width=0.2, i="smooth")
    mouth(c, 40, shape=O, open_=0.08, width=-0.3, i="smooth")
    brows(c, 26, up=0.2, tilt=4.0)
    brows(c, 44, up=-0.25, tilt=2.0)
    # the legs cross the other way: the left shin over the right
    lounge_legs(c, 50, (dict(kick=30.0, out=30.0, lift=0.02, foot_up=-14.0, foot_turn=8.0),
                        dict(kick=10.0, out=-62.0, foot_up=-8.0, foot_turn=-8.0)))
    lounge_pose(c, 64)
    lounge_pose(c, 90)
    squash(c, 66, 1.0, i="smooth")
    squash(c, 72, 1.03, i="smooth")
    squash(c, 82, 1.0, i="smooth")
    mouth(c, 70, shape=O, open_=0.22, i="smooth")
    mouth(c, 80, shape=O, open_=0.08, width=-0.3, i="smooth")
    asleep_face(c, 90)
    c.event("snore", 72)
    follow(c, stem_gain=0.6, limb_gain=0.0)
    return c


def glasses_peek():
    c = own_clip("glasses_peek", 60, False, 2, "L S B",
                 "Hooks a finger on the bridge and lowers its glasses to give you a long look over the frame, one "
                 "brow up, a slow smirk; a wink, and it slides them back up")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    # (the finger on the bridge where the head has it, and off it toward you before the hand goes down)
    push_glasses(c, "L", 4, 0.0, head_rot=(-2.0, 4.0, 0.0), approach=(0.04, 0.05, 0.04))
    push_glasses(c, "L", 8, 0.0, head_rot=(-2.0, 4.0, 0.0))
    push_glasses(c, "L", 16, 1.0, head_rot=(8.0, 6.0, 0.0))
    push_glasses(c, "L", 20, 1.0, head_rot=(8.0, 6.0, 0.0), approach=(0.03, 0.05, 0.03))
    glasses(c, 8, 0.0)
    glasses(c, 16, 1.0)
    relaxed_arms(c, 26)
    head(c, 16, down=8.0, tilt=6.0)
    head(c, 40, down=8.0, tilt=6.0)
    lids(c, 16, up=0.2, low=0.1)
    gaze(c, 16, 0.0, 0.25)
    brows(c, 16, up=1.0, tilt=-8.0, side="L")
    brows(c, 16, up=-0.2, tilt=-4.0, side="R")
    mouth(c, 22, shape=SMILE, width=0.7, i="smooth")
    lids(c, 32, side="L", up=1.0, shape=HAPPY, i="const")
    lids(c, 36, side="L", up=0.2, shape=OPEN, i="const")
    push_glasses(c, "L", 36, 1.0, head_rot=(8.0, 6.0, 0.0), approach=(0.04, 0.05, 0.04))
    push_glasses(c, "L", 40, 1.0, head_rot=(8.0, 6.0, 0.0))
    push_glasses(c, "L", 46, 0.0, head_rot=(2.0, 4.5, 0.0), i="out")
    push_glasses(c, "L", 50, 0.0, head_rot=(0.0, 4.0, 0.0), approach=(0.03, 0.05, 0.03))
    glasses(c, 40, 1.0)
    glasses(c, 46, 0.0, i="out")
    relaxed_arms(c, 58)
    head(c, 48, down=0.0, tilt=4.0)
    brows(c, 48, up=-0.15, tilt=-4.0)
    fx(c, 30, blush=0.35)
    fx(c, 56, blush=0.15)
    c.event("glasses_push", 45)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    # the long look over the frame a touch shorter, to the SlowBlink antic's length
    return retime(c, 54, [(0, 0), (22, 22), (40, 34), (60, 54)])


def leaf_flick_scene():
    c = own_clip("leaf_flick", 36, False, 2, "S B F",
                 "A hair flick: a toss of its head and the leaf flips up and over, then it smooths it back with "
                 "its palm and looks at you: still got it")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    head(c, 4, tilt=-8.0, down=4.0)
    head(c, 8, tilt=10.0, down=-8.0, i="snap")
    head(c, 16, tilt=4.0, down=-2.0)
    body(c, 8, tilt=4.0, lean=-4.0, i="snap")
    body(c, 16, tilt=-3.0, lean=-3.0, x=0.006)
    leaf_flick(c, 7, amp=1.1)
    arm_to(c, "R", 18, (0.12, -0.06, 0.80), root=shoulder_at(20.0, 0.52), pole=(0.8, 0.2, 0.2), hand=(0.6, 0.3, 0.3),
           thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="open")
    arm_to(c, "R", 23, (0.20, 0.0, 0.76), root=shoulder_at(20.0, 0.52), pole=(0.8, 0.2, 0.2), hand=(0.8, 0.3, -0.2),
           thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="open")
    relaxed_arms(c, 30)
    leaf(c, 18, lift=0.0)
    leaf(c, 21, lift=-12.0)
    leaf(c, 25, lift=2.0)
    leaf(c, 30, lift=0.0)
    brow_raise(c, 26, side="L", up=1.0, dur=10)
    ting(c, 27, 33)
    mouth(c, 8, shape=SMILE, width=0.6, i="const")
    lids(c, 8, up=0.6, i="const")
    lids(c, 20, up=0.35, i="const")
    follow(c, stem_gain=1.0, limb_gain=0.3)
    return c


def yawn_stretch_cool():
    c = own_clip("yawn_stretch_cool", 75, False, 2, "S B M",
                 "A big yawn that turns into a stretch, both arms up and wide, leaning back; it lets them fall into "
                 "hands behind its head with a satisfied smirk")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    mouth(c, 6, shape=YAWN, open_=0.3)
    mouth(c, 20, shape=YAWN, open_=1.0)
    mouth(c, 36, shape=YAWN, open_=0.6)
    mouth(c, 44, shape=SMILE, width=0.6)
    lids(c, 10, up=1.0, shape=CLOSED, i="const")
    lids(c, 42, up=0.4, shape=OPEN, i="const")
    brows(c, 8, up=1.0, tilt=8.0)
    brows(c, 40, up=-0.15, tilt=-4.0)
    for side in ("L", "R"):
        arm_to(c, side, 18, (0.42, -0.06, 0.66), root=shoulder(0.0, 0.08, 0.0), pole=(0.5, 0.5, 0.2), clamp=True,
               fingers_="spread")
        arm_to(c, side, 34, (0.44, -0.04, 0.70), root=shoulder(0.0, 0.09, 0.0), pole=(0.5, 0.5, 0.2), clamp=True,
               fingers_="spread")
    hands_behind_head(c, 48)
    hands_behind_head(c, 75)
    body(c, 20, lean=-10.0)
    body(c, 34, lean=-14.0, tilt=-3.0)
    body(c, 50, lean=-6.0, tilt=-4.0, x=0.006)
    body(c, 75, lean=-6.0, tilt=-4.0, x=0.006)
    head(c, 20, down=-12.0)
    head(c, 34, down=-16.0)
    head(c, 50, down=-4.0, tilt=5.0)
    squash_track(c, [(0, 1.0, "ease"), (20, 1.06, "ease"), (34, 1.08, "ease"), (44, 0.97, "out"), (50, 1.0, "ease")])
    tiptoe(c, 0, 0.0)
    tiptoe(c, 22, 20.0)
    tiptoe(c, 36, 20.0)
    tiptoe(c, 44, 0.0)
    brow_raise(c, 56, side="L", up=1.0, dur=14)
    fx(c, 50, blush=0.3, sheen=0.3)
    fx(c, 75, blush=0.2, sheen=0.0)
    c.event("shake", 44)
    follow(c, stem_gain=1.0, limb_gain=0.3)
    return c


def sunbathe():
    c = own_clip("sunbathe", 120, False, 2, "S B",
                 "Catches some rays: sits back on its bottom, leans back on its hands, face up to the sun, the legs "
                 "stretched out and crossed; the lenses glint and the rind gleams, a long satisfied sigh; then it "
                 "sits up again")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    B = dict(lean=-13.0, turn=8.0)
    body(c, 18, lean=-8.0, turn=10.0, z=-0.04)
    body(c, 30, z=floor_z(B["lean"], 0.0, B["turn"]) + 0.004, y=0.03, x=-0.02, **B)
    body(c, 96, z=floor_z(B["lean"], 0.0, B["turn"]) + 0.004, y=0.03, x=-0.02, **B)
    body(c, 112, lean=-3.0, tilt=-3.0, turn=0.0, z=0.0, y=0.0, x=0.006)
    plant_both(c, 0, w=1.0)
    plant_both(c, 16, w=1.0)
    plant_both(c, 26, w=0.0)
    legs(c, 22)
    plant_both(c, 104, w=0.0)
    plant_both(c, 112, w=1.0, off=(0, 0, 0))
    leg(c, "L", 30, kick=62.0, out=-14.0, foot_up=-10.0, foot_turn=10.0)
    leg(c, "R", 30, kick=70.0, out=-2.0, lift=0.02, foot_up=-14.0, foot_turn=-8.0)
    leg(c, "L", 96, kick=62.0, out=-14.0, foot_up=-10.0, foot_turn=10.0)
    leg(c, "R", 96, kick=70.0, out=-2.0, lift=0.02, foot_up=-14.0, foot_turn=-8.0)
    legs(c, 108)
    # propped on its hands behind it
    for f in (30, 96):
        for side in ("L", "R"):
            arm_to(c, side, f, (0.30, 0.16, 0.06), root=shoulder_at(-20.0, 0.42), pole=(0.8, 0.3, 0.4),
                   hand=(0.1, 0.4, -1.0), thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="open",
                   body=dict(z=floor_z(B["lean"], 0.0, B["turn"]), y=0.03, x=-0.02, **B))
    relaxed_arms(c, 110)
    head(c, 30, down=-18.0, tilt=5.0)
    head(c, 96, down=-18.0, tilt=5.0)
    head(c, 110, down=0.0, tilt=4.0)
    squash_track(c, [(0, 1.0, "ease"), (40, 1.0, "smooth"), (56, 1.035, "smooth"), (76, 0.99, "smooth"),
                     (96, 1.0, "smooth")])
    lens(c, 30, glint=0.0)
    lens(c, 44, glint=0.8, i="smooth")
    lens(c, 90, glint=0.6, i="smooth")
    lens(c, 104, glint=0.0)
    fx(c, 30, blush=0.25, sheen=0.0)
    fx(c, 50, blush=0.45, sheen=0.8, i="smooth")
    fx(c, 100, blush=0.25, sheen=0.0)
    mouth(c, 30, shape=SMILE, width=0.6)
    mouth(c, 54, shape=O, open_=0.25, i="smooth")
    mouth(c, 70, shape=SMILE, open_=0.0, width=0.75, i="smooth")
    brows(c, 30, up=0.3, tilt=2.0)
    brows(c, 100, up=-0.15, tilt=-4.0)
    leaf(c, 40, lift=0.0)
    leaf(c, 56, lift=10.0, i="smooth")
    leaf(c, 72, lift=0.0, i="smooth")
    follow(c, stem_gain=0.8, limb_gain=0.2)
    return c


def fall_brace():
    c = own_clip("fall_brace", 8, False, 1, "S",
                 "The floor rushing up: a hand holds its glasses on, the other arm out, the feet reaching down for "
                 "it, the brows up, the leaf streaming up (holds its last frame)", hold_last=True)
    rest_face(c)
    plant_both(c, 0, w=0.0)
    glasses(c, 0, 0.0)
    push_glasses(c, "L", 4, 0.0, i="snap")
    arm_to(c, "R", 4, (0.44, -0.10, 0.50), root=shoulder(0.0, 0.05, 0.0), pole=(0.3, 0.5, -0.8), clamp=True,
           i="snap", fingers_="spread")
    legs(c, 4, out=8.0, kick=4.0, foot_up=14.0)
    leaf(c, 4, lift=-40.0)
    stem(c, 4, lean=-8.0)
    squash(c, 0, 1.0)
    squash(c, 4, 1.06)
    brows(c, 3, up=1.0, tilt=4.0, i="snap")
    lids(c, 3, shape=WIDE, up=0.0, i="const")
    mouth(c, 3, shape=FLAT, width=0.0, i="const")
    gaze(c, 3, 0.0, -0.7)
    return c


def wake_up():
    c = own_clip("wake_up", 84, False, 1, "S B F",
                 "Wakes from sleep_loop's lounge: a snort that jolts it, its eyes open over the slipped glasses, a "
                 "blink; a long yawning stretch, both arms up out of behind its head and the legs out, toes "
                 "pointed; still lying back, one hand comes up and a finger pushes the glasses back up "
                 "(glasses_push); then it rocks forward, the legs swinging under it, up onto its feet with a "
                 "little hop and a cool nod")
    lounge_pose(c, 0)
    asleep_face(c, 0)
    c.k("cog", 0, scale=(1, 1, 1), loc=(0, 0, 0), layer="sq")
    c.k("crown", 0, rot=(0, 0, 0), layer="nod")
    # the snort
    mouth(c, 5, shape=O, open_=0.35, i="snap")
    mouth(c, 12, shape=FLAT, width=0.0)
    squash_track(c, [(0, 1.0, "ease"), (5, 1.04, "snap"), (10, 0.99, "ease"), (14, 1.0, "ease")])
    head(c, 5, down=0.0, layer="nod")
    head(c, 7, down=-5.0, i="snap", layer="nod")
    head(c, 14, down=0.0, layer="nod")
    brows(c, 6, up=0.7, tilt=4.0, i="snap")
    # eyes open over the slipped glasses, a slow blink
    lids(c, 10, up=1.0, shape=CLOSED, i="const")
    lids(c, 12, up=0.55, shape=OPEN, i="const")
    lids(c, 17, up=1.0, shape=CLOSED, i="const")
    lids(c, 20, up=0.45, shape=OPEN, i="const")
    gaze(c, 12, 0.1, 0.1)
    brows(c, 16, up=0.2, tilt=2.0)
    glasses(c, 10, 0.55)
    glasses(c, 16, 0.75)
    # the stretch: both arms up and wide out of behind its head, the legs out, toes pointed, a yawn
    hands_behind_head(c, 20)
    # (reclined toward screen left: the right arm, on that side, reaches more up the body than out)
    for side, (x, z) in (("L", (0.40, 0.68)), ("R", (0.22, 0.76))):
        arm_to(c, side, 32, (x - 0.02, -0.02, z - 0.03), root=shoulder(0.0, 0.08, 0.0), pole=(0.5, 0.5, 0.2),
               clamp=True, fingers_="spread")
        arm_to(c, side, 40, (x, 0.0, z), root=shoulder(0.0, 0.09, 0.0), pole=(0.5, 0.5, 0.2), clamp=True,
               fingers_="spread")
    sit = dict(lean=LOUNGE["lean"], tilt=LOUNGE["tilt"] + 8.0, turn=LOUNGE["turn"])
    body(c, 36, z=floor_z(sit["lean"], sit["tilt"], sit["turn"]), y=0.02, x=-0.05, **sit)
    body(c, 46, z=floor_z(LOUNGE["lean"], LOUNGE["tilt"], LOUNGE["turn"]), y=0.02, x=-0.05, **LOUNGE)
    lounge_legs(c, 20)
    lounge_legs(c, 36, (dict(kick=22.0, out=54.0, foot_up=-26.0, foot_turn=4.0),
                        dict(kick=22.0, out=-42.0, foot_up=-26.0, foot_turn=-4.0)))
    squash_track(c, [(22, 1.0, "ease"), (36, 1.07, "ease"), (44, 0.98, "ease"), (48, 1.0, "ease")])
    lids(c, 26, up=1.0, shape=CLOSED, i="const")
    lids(c, 42, up=0.45, shape=OPEN, i="const")
    mouth(c, 24, shape=YAWN, open_=0.4)
    mouth(c, 32, shape=YAWN, open_=1.0)
    mouth(c, 40, shape=YAWN, open_=0.5)
    mouth(c, 44, shape=SMILE, width=0.3)
    brows(c, 30, up=0.9, tilt=8.0)
    brows(c, 44, up=-0.1, tilt=-4.0)
    # the arms come down; the left hand rises beside its face and a finger pushes the glasses up
    hands_behind_head(c, 48, side="R")
    hands_behind_head(c, 57, side="R")
    push_glasses(c, "L", 45, 0.75, head_rot=(4.0, 10.0, 0.0), approach=(0.10, 0.04, 0.08))
    push_glasses(c, "L", 49, 0.75, head_rot=(4.0, 10.0, 0.0))
    push_glasses(c, "L", 54, 0.0, head_rot=(4.0, 10.0, 0.0), i="out")
    glasses(c, 49, 0.75)
    glasses(c, 54, 0.0, i="out")
    lids(c, 50, up=0.35, low=0.08)
    brows(c, 52, up=-0.15, tilt=-4.0)
    lounge_pose(c, 56, arms=False)
    # up onto its feet: it rocks forward, the legs swinging down under it, a little hop
    body(c, 63, lean=10.0, turn=0.0, tilt=0.0, z=-0.03, y=0.0, x=0.0)
    head(c, 63, down=4.0, tilt=0.0)
    leg(c, "L", 59, kick=10.0, out=24.0, foot_up=-10.0)
    leg(c, "R", 59, kick=14.0, out=-16.0, foot_up=-10.0)
    legs(c, 62)
    plant_both(c, 60, w=0.0)
    plant_both(c, 63, w=1.0, off=(0, 0, 0))
    jump(c, 64, 68, 72, 0.045)
    squash_track(c, [(56, 1.0, "ease"), (63, 0.92, "ease"), (65, 1.06, "snap"), (72, 0.95, "out"),
                     (76, 1.0, "ease")])
    push_glasses(c, "L", 58, 0.0, approach=(0.07, 0.05, 0.10))
    # (out from behind its head over six frames as it rocks up, by its head and down beside it, the elbow bent:
    # not flung out straight)
    hand_by_head(c, "R", 60)
    arm(c, "R", 66, raise_=24.0, fwd=10.0, elbow=30.0, wrist=6.0)
    fingers(c, "R", 66, "relaxed")
    arm_to(c, "L", 65, (0.42, -0.14, 0.32), root=shoulder_at(40.0, 0.47), pole=(0.75, 0.0, -0.65), clamp=True,
           fingers_="relaxed")
    # into the idle's own arms: the right hand on its hip, the left hanging easy
    arm(c, "L", 76, raise_=8.0, fwd=-6.0, elbow=16.0, wrist=10.0)
    fingers(c, "L", 76, "relaxed")
    hand_on_hip(c, "R", 72)
    hand_on_hip(c, "R", 84)
    stance(c, 76)
    nod(c, 76, amp=7.0)
    mouth(c, 72, shape=SMILE, width=0.5, i="const")
    fx(c, 62, blush=0.15)
    c.event("glasses_push", 53)
    c.event("snore", 4)
    follow(c, stem_gain=1.0, limb_gain=0.3)
    return c


OWN = [hands_behind_head_scene, grabbed_chill,
       grabbed_spin_grab_glasses, land_cool, sleep_lounge, glasses_peek, leaf_flick_scene, yawn_stretch_cool, sunbathe,
       fall_brace, wake_up]
