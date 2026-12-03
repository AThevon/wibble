"""Melow's antics, ta-da and hiding clips: the jelly's names and lengths, acted as a cool melon."""

import math

from mathutils import Vector

import melow_spec as S

from melow_clips import (CLOSED, DIZZY, FLAT, HAPPY, O, OPEN, OPEN_SMILE, POUT, SMILE, WIDE, WOBBLY,  # noqa: F401
                         YAWN, Clip, arm, arm_to, arms, attach, blink, body, brow_raise, brows, bridge_point, chill, decay,
                         finger_gun, fingers, follow, fx, gaze, glasses, glasses_at, hand_on_hip, hands,
                         hands_behind_head, head, hop,
                         jump, leaf, leaf_flick, leg, legs, lens, lids, look, mouth, nod, osc, plant_both, push_glasses,
                         relaxed_arms, rest_face, shoulder, shoulder_at, snap_fingers, squash, squash_track, stance,
                         stand, stem, ting, tiptoe)


def idle_stretch():
    c = Clip("idle_stretch", 75, False, 2, "S B F",
             "A long lazy stretch: arms up high and wide, up on its toes, leaning back, the brows up; a smooth "
             "shimmy of the whole melon (shake) and it lets the arms fall into hands behind its head")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    for side in ("L", "R"):
        arm_to(c, side, 18, (0.40, -0.06, 0.66), root=shoulder(0.0, 0.08, 0.0), pole=(0.5, 0.5, 0.2), clamp=True,
               fingers_="spread")
        arm_to(c, side, 40, (0.42, -0.04, 0.70), root=shoulder(0.0, 0.09, 0.0), pole=(0.5, 0.5, 0.2), clamp=True,
               fingers_="spread")
    tiptoe(c, 0, 0.0)
    tiptoe(c, 22, 26.0)
    tiptoe(c, 42, 26.0)
    tiptoe(c, 48, 0.0)
    squash_track(c, [(0, 1.0, "ease"), (22, 1.08, "ease"), (42, 1.1, "ease"), (48, 0.97, "out"), (52, 1.0, "ease")])
    body(c, 22, lean=-10.0)
    body(c, 42, lean=-14.0)
    body(c, 48, lean=0.0)
    head(c, 22, down=-12.0)
    head(c, 42, down=-16.0)
    head(c, 48, down=0.0)
    for f, a in ((50, 5.0), (52, -5.0), (54, 4.0), (56, -3.0), (58, 0.0)):
        body(c, f, tilt=a, i="smooth", layer="shimmy")
    c.k("cog", 0, rot=(0, 0, 0), layer="shimmy")
    hands_behind_head(c, 58)
    hands_behind_head(c, 75)
    stance(c, 64)
    brows(c, 18, up=0.9, tilt=6.0)
    brows(c, 48, up=-0.15, tilt=-4.0)
    mouth(c, 18, shape=YAWN, open_=0.4, i="const")
    mouth(c, 46, shape=SMILE, width=0.5, i="const")
    lids(c, 18, up=1.0, shape=CLOSED, i="const")
    lids(c, 48, up=0.35, shape=OPEN, i="const")
    leaf_flick(c, 50, amp=0.7)
    follow(c, stem_gain=1.0, limb_gain=0.3)
    return c


def idle_wave():
    c = Clip("idle_wave", 60, False, 2, "L S B F",
             "A two-finger salute off its brow at the pointer, a lazy flick of the hand out, a raised brow and a "
             "small nod: 'sup'")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    body(c, 10, turn=8.0, tilt=-3.0, lean=-3.0, x=0.006)
    head(c, 10, turn=10.0, tilt=5.0)
    salute = dict(root=shoulder_at(40.0, 0.52), pole=(0.8, 0.0, -0.6), hand=(-0.45, -0.25, 1.0),
                  thumb=(-0.6, -0.8, 0.0), clamp=True, fingers_="peace")
    arm_to(c, "L", 16, (0.20, -0.25, 0.66), i="out", **salute)
    arm_to(c, "L", 22, (0.20, -0.25, 0.66), **salute)
    arm_to(c, "L", 28, (0.40, -0.25, 0.70), root=shoulder_at(30.0, 0.52), pole=(0.6, 0.2, -0.7),
           hand=(0.3, -0.5, 1.0), thumb=(-1.0, 0.0, 0.0), i="snap", clamp=True, fingers_="peace")
    arm_to(c, "L", 36, (0.40, -0.22, 0.66), root=shoulder_at(30.0, 0.52), pole=(0.6, 0.2, -0.7),
           hand=(0.3, -0.5, 1.0), thumb=(-1.0, 0.0, 0.0), clamp=True, fingers_="peace")
    relaxed_arms(c, 48)
    brow_raise(c, 24, side="L", up=1.0, dur=16)
    nod(c, 30, amp=-7.0, dur=10)
    gaze(c, 10, 0.5, 0.1)
    mouth(c, 20, shape=SMILE, width=0.6, i="const")
    head(c, 52, turn=0.0, tilt=4.0)
    body(c, 52, turn=0.0, tilt=-3.0, lean=-3.0, x=0.006)
    c.event("tap", 28)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def idle_sneeze():
    c = Clip("idle_sneeze", 66, False, 2, "S B",
             "Ah... ah... (the brows climbing, the melon swelling back), a sneeze (sneeze) that jolts its glasses "
             "down its nose, crooked, its eyes blinking over them; a beat, a sniff, then one finger finds the "
             "bridge from the side and pushes them back up (glasses_push), a little nod: still cool")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    squash_track(c, [(0, 1.0, "ease"), (10, 1.05, "ease"), (18, 1.07, "ease"), (24, 1.1, "in"), (26, 0.9, "snap"),
                     (32, 1.02, "ease"), (35, 1.0, "ease"), (37, 1.025, "snap"), (41, 1.0, "ease")])
    body(c, 10, lean=-6.0)
    body(c, 20, lean=-12.0)
    # the jolt forward kept short of bowing its face away: its wrapped glasses, pitched far over with it, would
    # read as folded at the bridge
    body(c, 26, lean=6.0, i="snap")
    body(c, 34, lean=-2.0)
    head(c, 20, down=-14.0)
    head(c, 26, down=3.0, i="snap")
    head(c, 34, down=0.0)
    brows(c, 6, up=0.4, tilt=6.0)
    brows(c, 20, up=1.0, tilt=10.0)
    brows(c, 26, up=-0.4, tilt=-8.0, i="snap")
    brows(c, 31, up=0.8, tilt=6.0)
    brows(c, 40, up=-0.15, tilt=-4.0)
    mouth(c, 8, shape=O, open_=0.3, i="const")
    mouth(c, 18, shape=O, open_=0.6, i="const")
    mouth(c, 26, shape=FLAT, width=-0.3, i="const")
    mouth(c, 34, shape=POUT, open_=0.05, i="const")
    mouth(c, 50, shape=SMILE, width=0.4, i="const")
    lids(c, 20, up=0.5, i="const")
    lids(c, 26, up=1.0, shape=CLOSED, i="const")
    lids(c, 29, up=0.25, low=0.05, shape=OPEN, i="const")
    blink(c, 36, base=0.25)
    # the glasses: jolted down its nose at the sneeze, crooked, a bounce; they sit low while it blinks over them
    glasses(c, 25, 0.0)
    glasses(c, 27, 1.0, tilt=-6.0, i="out")
    glasses(c, 30, 0.82, tilt=-4.5)
    glasses(c, 33, 0.95, tilt=-5.5)
    gaze(c, 29, 0.0, 0.05)
    # a sniff, then the left hand comes up beside its face and a finger pushes them back up, straight
    push_glasses(c, "L", 38, 0.95, approach=(0.10, 0.04, 0.08))
    push_glasses(c, "L", 43, 0.95)
    push_glasses(c, "L", 45, 0.95, press=0.001)
    push_glasses(c, "L", 49, 0.0, i="out")
    push_glasses(c, "L", 52, 0.0, approach=(0.05, 0.03, 0.02))
    glasses(c, 45, 0.95, tilt=-3.0)
    glasses(c, 49, 0.0, i="out")
    relaxed_arms(c, 60)
    nod(c, 51, amp=6.0)
    leaf_flick(c, 26, amp=0.8)
    c.event("sneeze", 26)
    c.event("glasses_push", 48)
    follow(c, stem_gain=1.0, limb_gain=0.3)
    return c


def idle_peek():
    c = Clip("idle_peek", 84, False, 2, "S B F",
             "Lowers its glasses with one finger to peek over them, one way then the other, a brow up at whatever "
             "it sees; pushes them back up and nods, unimpressed")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    push_glasses(c, "L", 10, 0.0)
    push_glasses(c, "L", 18, 0.9)
    glasses(c, 10, 0.0)
    glasses(c, 18, 0.9)
    relaxed_arms(c, 26)
    glasses(c, 58, 0.9)
    lids(c, 18, up=0.2, low=0.1)
    for f, x, turn in ((22, -0.75, -18.0), (40, 0.75, 18.0), (54, 0.0, 0.0)):
        look(c, f, x, 0.1, turn=turn, tilt=0.0, lag=5)
    head(c, 34, turn=-18.0, layer="look")
    head(c, 50, turn=18.0, layer="look")
    head(c, 60, turn=0.0, layer="look")
    brow_raise(c, 24, side="R", up=1.0, dur=12)
    brow_raise(c, 42, side="L", up=1.0, dur=12)
    blink(c, 36, base=0.2)
    push_glasses(c, "L", 58, 0.9)
    push_glasses(c, "L", 64, 0.0, i="out")
    glasses(c, 64, 0.0, i="out")
    relaxed_arms(c, 74)
    nod(c, 66, amp=6.0)
    mouth(c, 58, shape=FLAT, width=0.1, i="const")
    mouth(c, 68, shape=SMILE, width=0.35, i="const")
    c.event("glasses_push", 63)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def idle_hop():
    c = Clip("idle_hop", 36, False, 2, "S Q",
             "A smooth little hop with a heel click to the side, landing soft in a slide, arms easy")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    squash_track(c, [(0, 1.0, "ease"), (6, 0.92, "ease"), (9, 1.08, "snap"), (14, 1.04, "ease"), (19, 0.92, "out"),
                     (25, 1.0, "ease")])
    jump(c, 8, 13, 19, 0.16)
    plant_both(c, 0, w=1.0)
    plant_both(c, 8, w=1.0)
    plant_both(c, 9, w=0.0)
    plant_both(c, 18, w=0.0)
    plant_both(c, 19, w=1.0, off=(0.0, 0.0, 0.0))
    plant_both(c, 24, off=(0.0, 0.0, 0.0))
    body(c, 6, lean=6.0, z=-0.01)
    body(c, 10, lean=-4.0, tilt=10.0, z=0.0, i="snap")
    body(c, 16, lean=-2.0, tilt=8.0)
    body(c, 20, lean=6.0, tilt=0.0, z=-0.01)
    body(c, 28, lean=-2.0, tilt=-2.0, z=0.0)
    leg(c, "L", 9, out=0.0)
    leg(c, "R", 9, out=0.0)
    leg(c, "L", 13, out=-28.0, foot_roll=20.0, i="out")
    leg(c, "R", 13, out=34.0, kick=4.0, foot_roll=-20.0, i="out")
    leg(c, "L", 18, out=0.0)
    leg(c, "R", 18, out=0.0)
    arms(c, 10, raise_=34.0, elbow=30.0, i="snap")
    hands(c, 10, "open", i="snap")
    relaxed_arms(c, 22)
    brows(c, 9, up=0.6, i="snap")
    brows(c, 22, up=-0.15, tilt=-4.0)
    mouth(c, 9, shape=OPEN_SMILE, open_=0.3, width=0.5, i="const")
    mouth(c, 22, shape=SMILE, width=0.5, i="const")
    c.event("tap", 13)
    follow(c, stem_gain=1.0, limb_gain=0.5)
    return c


def idle_hum():
    c = Clip("idle_hum", 120, False, 2, "S F",
             "Humming a smooth tune, the eyes shut behind the shades: a slow sway, the head bobbing, a lazy snap "
             "on the off-beat, one hand conducting; it opens one eye to see if you were listening")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    for k, f0 in enumerate(range(10, 100, 20)):
        sg = 1.0 if k % 2 == 0 else -1.0
        body(c, f0, tilt=3.0 * sg, turn=3.0 * sg, i="smooth")
        head(c, f0 + 4, tilt=-3.0 * sg, down=4.0, i="smooth")
        head(c, f0 + 12, tilt=-1.0 * sg, down=-1.0, i="smooth")
    body(c, 106, tilt=0.0, turn=0.0)
    head(c, 106, tilt=2.0, down=-2.0)
    for f0 in (18, 58, 98):
        snap_fingers(c, "R", f0, at=(0.34, -0.16, 0.48))
        arm_to(c, "R", f0 + 10, (0.36, -0.14, 0.42), root=shoulder(0.03, 0.04, 0.0), pole=(0.6, 0.4, -0.7),
               hand=(0.1, -0.4, 1.0), thumb=(-1.0, -0.4, 0.0), clamp=True, fingers_="relaxed")
    relaxed_arms(c, 112)
    for f, x in ((20, 0.20), (40, 0.32), (60, 0.22), (80, 0.34)):
        arm_to(c, "L", f, (x, -0.24, 0.40 + 0.04 * math.sin(f)), root=shoulder(0.03, 0.03, 0.0), pole=(0.6, 0.4, -0.7),
               hand=(0.3, -0.5, 0.8), thumb=(-1.0, 0.0, 0.3), i="smooth", clamp=True, fingers_="pinch")
    relaxed_arms(c, 92)
    mouth(c, 6, shape=POUT, open_=0.15, width=0.0, i="ease")
    for f in (30, 50, 70, 90):
        mouth(c, f, shape=POUT, open_=0.25 if f % 40 == 10 else 0.1, i="smooth")
    mouth(c, 100, shape=SMILE, width=0.4, i="const")
    lids(c, 6, up=1.0, shape=HAPPY, i="const")
    lids(c, 100, up=0.2, shape=OPEN, side="L", i="const")
    lens(c, 100, see=0.5)
    lens(c, 112, see=0.0)
    brows(c, 6, up=0.3, tilt=2.0)
    brow_raise(c, 100, side="L", up=1.0, dur=14)
    c.event("finger_snap", 20)
    c.event("finger_snap_2", 60)
    c.event("finger_snap_3", 100)
    follow(c, stem_gain=0.8, limb_gain=0.0)
    return c


def idle_trip():
    c = Clip("idle_trip", 78, False, 2, "S B",
             "Gliding along it catches a toe on nothing: a lurch, the glasses fly off, arms windmilling; it catches "
             "the glasses mid-air, slides them back on in one smooth move, and leans on an invisible wall as if it "
             "meant all of it")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    # the lurch forward toward +X
    body(c, 10, tilt=4.0, lean=-2.0)
    body(c, 16, tilt=22.0, lean=12.0, x=0.04, i="snap")
    body(c, 22, tilt=12.0, lean=4.0, x=0.03)
    body(c, 30, tilt=-4.0, lean=-2.0, x=0.0)
    c.plant("R", 0, w=1.0, off=(0, 0, 0))
    c.plant("R", 14, w=1.0, off=(0, 0, 0))
    c.plant("R", 16, w=0.0)
    leg(c, "R", 14, kick=0.0, out=0.0, lift=0.0, foot_up=0.0)
    leg(c, "R", 16, kick=-20.0, out=10.0, lift=0.03, foot_up=-20.0, i="snap")
    leg(c, "R", 24, kick=0.0, out=0.0)
    c.plant("R", 24, w=0.0)
    c.plant("R", 27, w=1.0, off=(0.02, 0, 0))
    c.plant("L", 0, w=1.0, off=(0, 0, 0))
    c.plant("L", 16, off=(0.03, 0, 0))
    for side, d in (("L", 0.0), ("R", 2.0)):
        # (a key every other frame, a third of a turn apart: a windmill, not a hand jumping across its circle)
        for f in range(16, 27 if side == "L" else 22, 2):
            a = (f - 16) * 1.1 + d
            arm_to(c, side, f, (0.36 + 0.05 * math.cos(a), -0.14, 0.49 + 0.08 * math.sin(a)), root=shoulder(0.0, 0.05, 0.0),
                   pole=(0.4, 0.5, -0.6), clamp=True, i="smooth", fingers_="spread")
    squash_track(c, [(0, 1.0, "ease"), (16, 0.95, "snap"), (22, 1.04, "ease"), (30, 1.0, "ease")])
    brows(c, 16, up=1.0, tilt=8.0, i="snap")
    brows(c, 36, up=-0.15, tilt=-4.0)
    lids(c, 16, shape=WIDE, up=0.0, i="const")
    lids(c, 36, shape=OPEN, up=0.35, i="const")
    mouth(c, 16, shape=O, open_=0.5, i="const")
    mouth(c, 36, shape=SMILE, width=0.5, i="const")
    # the glasses fly up off its face and flip over once (their temples up over its head, down in front of it, never
    # through it), coming down upright just over its face by 26; the right hand comes in from in front and catches
    # them by the bridge at 28, sliding them back down onto its nose by 36 (the glasses keyed with the hand, the
    # finger on the bridge all the way)
    B = Vector(S.BRIDGE)
    glasses(c, 15, 0.0)
    for f in range(16, 27):
        u = (f - 15) / 11.0
        a = 360.0 * (1.0 - (1.0 - u) ** 1.4) % 360.0       # upright again at 26 (0, not a turn round)
        lift = 0.07 + 0.11 * math.sin(math.pi * u)
        glasses_at(c, f, B + Vector((-0.10 * math.sin(math.pi * u), -0.03 - 0.05 * math.sin(math.pi * u), lift)),
                   (a, 3.0 * math.sin(math.pi * u), 2.0 * math.sin(math.pi * u)), i="linear")
    glasses_at(c, 28, B + Vector((0.0, -0.03, 0.07)), (0.0, 0.0, 0.0))
    glasses_at(c, 32, B + Vector((0.0, -0.015, 0.035)), (0.0, 0.0, 0.0), i="linear")
    glasses(c, 36, 0.0)
    push_glasses(c, "R", 23, 0.0, approach=(0.06, 0.12, -0.04), i="out")
    push_glasses(c, "R", 26, 0.0, approach=(0.0, 0.07, -0.07))
    push_glasses(c, "R", 28, 0.0, approach=(0.0, 0.045, -0.07), i="snap")
    fingers(c, "R", 28, "pinch")
    push_glasses(c, "R", 32, 0.0, approach=(0.0, 0.025, -0.035), i="linear")
    push_glasses(c, "R", 36, 0.0)
    fingers(c, "R", 36, "pinch")
    # leaning on an invisible wall to its left, legs crossed, as if it was all on purpose
    body(c, 44, tilt=10.0, lean=-2.0, x=0.03)
    body(c, 78, tilt=10.0, lean=-2.0, x=0.03)
    arm_to(c, "L", 34, (0.42, -0.12, 0.44), root=shoulder(0.0, 0.05, 0.0), pole=(0.5, 0.1, -0.85), clamp=True,
           fingers_="open")
    arm_to(c, "L", 44, (0.44, -0.04, 0.50), root=shoulder(0.0, 0.05, 0.0), pole=(0.3, 0.4, -0.8),
           hand=(0.3, 0.0, 1.0), thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="open")
    arm_to(c, "L", 78, (0.44, -0.04, 0.50), root=shoulder(0.0, 0.05, 0.0), pole=(0.3, 0.4, -0.8),
           hand=(0.3, 0.0, 1.0), thumb=(0.0, -1.0, 0.0), clamp=True, fingers_="open")
    hand_on_hip(c, "R", 46)
    hand_on_hip(c, "R", 78)
    c.plant("R", 40, w=1.0, off=(0.02, 0, 0))
    c.plant("R", 46, w=1.0, off=(0.07, -0.04, 0.035))
    c.k("foot_R", 40, rot=(0, 0, 0))
    c.k("foot_R", 46, rot=(30.0, 0, -10.0))
    c.k("foot_R", 78, rot=(30.0, 0, -10.0))
    head(c, 44, tilt=-6.0, turn=6.0)
    brow_raise(c, 54, side="L", up=1.0, dur=14)
    mouth(c, 50, shape=SMILE, width=0.6, i="const")
    ting(c, 58, 64)
    leaf_flick(c, 18, amp=1.0)
    c.event("drop", 18)
    c.event("glasses_push", 36)
    follow(c, stem_gain=1.0, limb_gain=0.0)      # (no lag on the arms: the hand holds the glasses' bridge)
    return c


def idle_balance():
    c = Clip("idle_balance", 90, False, 2, "S B",
             "Surfs: up on one foot, the other out behind, arms out low like a surfer, swaying with a wave only it "
             "rides, the leaf streaming; steps down with a shaka")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    body(c, 8, turn=20.0, tilt=-4.0, lean=4.0, x=0.02)
    c.plant("L", 0, w=1.0, off=(0, 0, 0))
    c.plant("L", 70, w=1.0, off=(0, 0, 0))
    c.plant("R", 0, w=1.0, off=(0, 0, 0))
    c.plant("R", 8, w=1.0, off=(0, 0, 0))
    c.plant("R", 12, w=0.0)
    c.plant("R", 68, w=0.0)
    c.plant("R", 72, w=1.0, off=(0, 0, 0))
    leg(c, "R", 8, out=0.0, kick=0.0, lift=0.0, foot_up=0.0)
    leg(c, "R", 12, out=20.0, kick=-24.0, lift=0.03, foot_up=-10.0)
    leg(c, "R", 68, out=20.0, kick=-24.0, lift=0.03, foot_up=-10.0)
    leg(c, "R", 72, out=0.0, kick=0.0, lift=0.0, foot_up=0.0)
    for side, x in (("L", 0.44), ("R", 0.40)):
        arm_to(c, side, 14, (x, -0.16, 0.30), root=shoulder(0.0, 0.0, 0.0), pole=(0.3, 0.6, -0.6), clamp=True,
               fingers_="open")
        arm_to(c, side, 64, (x, -0.16, 0.30), root=shoulder(0.0, 0.0, 0.0), pole=(0.3, 0.6, -0.6), clamp=True,
               fingers_="open")
    for f, a in ((14, -5.0), (26, 6.0), (38, -7.0), (50, 5.0), (62, -4.0), (70, 0.0)):
        body(c, f, tilt=a, i="smooth", layer="surf")
        head(c, f + 3, tilt=-0.7 * a, i="smooth", layer="surf")
    c.k("cog", 0, rot=(0, 0, 0), layer="surf")
    c.k("crown", 0, rot=(0, 0, 0), layer="surf")
    osc(c, "leaf", "rot", 1, 14.0, 12, f0=14, f1=62, layer="wind")
    c.k("leaf", 0, rot=(0, 0, 0), layer="wind")
    body(c, 72, turn=0.0, tilt=-3.0, lean=-2.0, x=0.0)
    arm_to(c, "L", 78, (0.38, -0.12, 0.56), root=shoulder(0.02, 0.06, 0.0), pole=(0.6, 0.3, -0.7),
           hand=(0.0, -0.3, 1.0), thumb=(-1.0, -0.3, 0.0), clamp=True, fingers_="shaka")
    osc(c, "hand_L", "rot", 1, 14.0, 6, f0=78, f1=88, layer="wiggle")
    c.k("hand_L", 0, rot=(0, 0, 0), layer="wiggle")
    relaxed_arms(c, 74)
    hand_on_hip(c, "L", 90)
    gaze(c, 14, 0.4, 0.0)
    chill(c, 14, smile=0.6)
    mouth(c, 78, shape=OPEN_SMILE, open_=0.25, width=0.6, i="const")
    mouth(c, 88, shape=SMILE, width=0.6, i="const")
    brow_raise(c, 78, side="L", up=1.0, dur=10)
    follow(c, stem_gain=1.0, limb_gain=0.3)
    return c


def idle_slow_blink():
    c = Clip("idle_slow_blink", 54, False, 2, "L S B F",
             "Lowers its glasses just enough to look at you over them, a slow fond blink, a little smile, and "
             "slides them back up")
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    push_glasses(c, "L", 6, 0.0)
    push_glasses(c, "L", 14, 0.85, head_rot=(2.8, 4.2, 0.0))
    push_glasses(c, "L", 17, 0.85, head_rot=(3.4, 5.1, 0.0), approach=(0.03, 0.05, 0.03))
    glasses(c, 6, 0.0)
    glasses(c, 14, 0.85)
    relaxed_arms(c, 24)
    lids(c, 14, up=0.15, low=0.05)
    blink(c, 22, base=0.15, dur=14)
    lids(c, 26, up=1.0, shape=HAPPY, i="const")
    lids(c, 34, up=0.15, shape=OPEN, i="const")
    gaze(c, 14, 0.0, 0.0)
    mouth(c, 24, shape=SMILE, width=0.7, i="smooth")
    fx(c, 26, blush=0.45)
    fx(c, 50, blush=0.2)
    brows(c, 14, up=0.4, tilt=4.0)
    brows(c, 40, up=-0.15, tilt=-4.0)
    head(c, 20, tilt=6.0, down=4.0)
    head(c, 40, tilt=0.0, down=0.0)
    push_glasses(c, "L", 34, 0.85, head_rot=(0.8, 1.2, 0.0), approach=(0.04, 0.06, 0.04))
    push_glasses(c, "L", 38, 0.85, head_rot=(0.4, 0.6, 0.0))
    push_glasses(c, "L", 44, 0.0, i="out")
    push_glasses(c, "L", 47, 0.0, approach=(0.03, 0.05, 0.03))
    glasses(c, 38, 0.85)
    glasses(c, 44, 0.0, i="out")
    relaxed_arms(c, 52)
    c.event("glasses_push", 43)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def idle_check_time():
    c = Clip("idle_check_time", 72, False, 2, "S B F",
             "A meeting soon: a finger draws its glasses down its nose, it lifts its wrist and checks it as a watch "
             "over the frame, a brow up; a look at you, at the wrist again; a slow shrug, plenty of time, and the "
             "glasses pushed back up with one finger (glasses_push), a ting")
    import melow_clips_play as PL
    stand(c)
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    stance(c, 0)
    PL._watch_check(c, 8, 12, 36, 58, hold_brow=20)
    arm(c, "L", 44, raise_=6.0, fwd=-4.0, elbow=14.0, wrist=8.0)
    # a look up at you over the frame, then back at the wrist
    gaze(c, 22, 0.0, 0.1)
    head(c, 24, down=4.0, turn=-4.0)
    gaze(c, 30, -0.5, -0.5)
    head(c, 32, down=10.0, turn=-10.0)
    # the shrug
    for side in ("L", "R"):
        arm_to(c, side, 50, (0.36, -0.16, 0.36), root=shoulder(0.0, 0.04, 0.0), pole=(0.4, 0.4, -0.8),
               hand=(0.5, -0.5, 0.6), thumb=(0.0, -0.5, 1.0), clamp=True, fingers_="open")
    arm_to(c, "R", 56, (0.36, -0.16, 0.36), root=shoulder(0.0, 0.04, 0.0), pole=(0.4, 0.4, -0.8),
           hand=(0.5, -0.5, 0.6), thumb=(0.0, -0.5, 1.0), clamp=True, fingers_="open")
    body(c, 50, lean=-4.0, z=0.01)
    head(c, 50, down=-4.0, tilt=6.0, turn=0.0)
    relaxed_arms(c, 68)
    body(c, 64, lean=-3.0, tilt=-3.0, z=0.0, x=0.006)
    ting(c, 62, 68)
    mouth(c, 16, shape=O, open_=0.12, width=-0.2, i="smooth")
    mouth(c, 48, shape=SMILE, width=0.4, i="smooth")
    mouth(c, 62, shape=SMILE, width=0.6, i="smooth")
    c.event("glasses_push", 60)
    follow(c, stem_gain=0.8, limb_gain=0.3)
    return c


def come_back_tada():
    c = Clip("come_back_tada", 40, False, 2, "S Q",
             "Back: lands soft, slides a little, and strikes a pose (tada): one hand behind its head, the other a "
             "finger gun at you, a ting across its lenses and a sheen over its rind, a wink you only half see")
    stand(c)
    rest_face(c)
    glasses(c, 0, 0.0)
    squash_track(c, [(0, 0.9, "ease"), (4, 0.97, "ease"), (8, 1.06, "snap"), (14, 1.0, "ease"), (34, 0.99, "ease"),
                     (40, 1.0, "ease")])
    body(c, 0, lean=8.0, z=-0.02)
    body(c, 8, lean=-4.0, tilt=-4.0, z=0.0, i="snap")
    body(c, 40, lean=-3.0, tilt=-3.0)
    plant_both(c, 0, w=1.0, off=(0.0, 0.0, 0.0))
    plant_both(c, 6, off=(0.015, 0.0, 0.0))
    plant_both(c, 12, off=(0.0, 0.0, 0.0))
    for side in ("L", "R"):
        arm_to(c, side, 2, (0.44, -0.10, 0.36), root=shoulder(0.0, 0.03, 0.0), pole=(0.3, 0.6, -0.6), clamp=True,
               fingers_="open")
    hands_behind_head(c, 9, side="R", i="snap")
    hands_behind_head(c, 40, side="R")
    finger_gun(c, "L", 9, i="snap")
    finger_gun(c, "L", 12, cock=18.0, i="snap")
    finger_gun(c, "L", 30)
    hand_on_hip(c, "L", 40)
    head(c, 9, tilt=6.0, down=-4.0)
    head(c, 40, tilt=4.0, down=0.0)
    ting(c, 9, 16)
    fx(c, 9, sheen=1.0, i="linear")
    fx(c, 20, sheen=1.99, i="linear")
    fx(c, 21, sheen=0.0, i="const")
    lens(c, 18, see=0.0)
    lens(c, 20, see=0.45)
    lens(c, 26, see=0.0)
    lids(c, 20, side="L", up=1.0, shape=HAPPY, i="const")
    lids(c, 26, side="L", up=0.35, shape=OPEN, i="const")
    brow_raise(c, 10, side="L", up=1.0, dur=14)
    mouth(c, 9, shape=SMILE, width=0.8, i="const")
    c.event("sparkle", 9)
    c.event("pew", 12)
    follow(c, stem_gain=1.0, limb_gain=0.3)
    return c


def hide_burrow():
    c = Clip("hide_burrow", 30, False, 1, "S",
             "Into the floor, no fuss: a two-finger salute off its brow as it sinks into a crouch, a lazy hop "
             "with its hands laced behind its head, and it drops straight in like an elevator, legs together, the "
             "leaf last with a flick")
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    # the salute during the behaviour's crouch (0.3 s)
    salute = dict(root=shoulder_at(40.0, 0.52), pole=(0.8, 0.0, -0.6), hand=(-0.45, -0.25, 1.0),
                  thumb=(-0.6, -0.8, 0.0), clamp=True, fingers_="peace")
    arm_to(c, "L", 5, (0.20, -0.25, 0.66), **salute)
    arm_to(c, "L", 8, (0.38, -0.25, 0.70), root=shoulder_at(30.0, 0.52), pole=(0.6, 0.2, -0.7),
           hand=(0.3, -0.5, 1.0), thumb=(-1.0, 0.0, 0.0), i="snap", clamp=True, fingers_="peace")
    squash_track(c, [(0, 1.0, "ease"), (8, 0.93, "ease"), (10, 1.05, "snap"), (15, 1.02, "ease"), (22, 1.04, "ease")])
    body(c, 8, lean=4.0, z=-0.01)
    # the hop (the behaviour's, 0.3 to 0.5 s): hands laced behind its head, legs together and pointed
    hands_behind_head(c, 13)
    hands_behind_head(c, 30)
    plant_both(c, 9, w=1.0)
    plant_both(c, 11, w=0.0)
    body(c, 12, lean=-4.0, z=0.0, i="out")
    body(c, 30, lean=-2.0)
    legs(c, 11)
    legs(c, 16, out=-6.0, foot_up=-34.0)
    legs(c, 30, out=-6.0, foot_up=-34.0)
    body(c, 0, z=0.0, layer="plunge")
    body(c, 15, z=0.0, layer="plunge", i="in")
    body(c, 30, z=-0.40, layer="plunge", i="in")
    head(c, 12, down=-4.0, tilt=3.0)
    brow_raise(c, 4, side="L", up=1.0, dur=10)
    mouth(c, 4, shape=SMILE, width=0.6, i="const")
    leaf_flick(c, 14, amp=0.8)
    c.event("tap", 8)
    follow(c, stem_gain=1.0, limb_gain=0.0)
    return c


def hide_dive():
    c = Clip("hide_dive", 24, False, 1, "S",
             "Leans back off the edge with a lazy salute and lets itself fall away, arms behind its head")
    rest_face(c)
    relaxed_arms(c, 0)
    glasses(c, 0, 0.0)
    body(c, 0, z=0.0, tilt=0.0)
    body(c, 6, z=-0.01, tilt=4.0)
    body(c, 10, z=0.0, tilt=-14.0, i="snap")
    body(c, 24, z=0.0, tilt=-36.0)
    squash_track(c, [(0, 1.0, "ease"), (6, 0.94, "ease"), (9, 1.06, "snap"), (16, 1.0, "ease")])
    jump(c, 8, 13, 24, 0.06)
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 7, w=1.0)
    plant_both(c, 9, w=0.0)
    legs(c, 8)
    legs(c, 14, out=14.0, kick=8.0, foot_up=-20.0)
    legs(c, 24, out=16.0, kick=10.0, foot_up=-20.0)
    salute = dict(root=shoulder_at(40.0, 0.52), pole=(0.8, 0.0, -0.6), hand=(-0.45, -0.25, 1.0),
                  thumb=(-0.6, -0.8, 0.0), clamp=True, fingers_="peace")
    arm_to(c, "L", 4, (0.20, -0.25, 0.66), **salute)
    arm_to(c, "L", 8, (0.38, -0.25, 0.70), root=shoulder_at(30.0, 0.52), pole=(0.6, 0.2, -0.7),
           hand=(0.3, -0.5, 1.0), thumb=(-1.0, 0.0, 0.0), i="snap", clamp=True, fingers_="peace")
    hands_behind_head(c, 14, side="R")
    hands_behind_head(c, 24)
    mouth(c, 4, shape=SMILE, width=0.6, i="const")
    brow_raise(c, 4, side="L", up=1.0, dur=10)
    c.event("tap", 8)
    follow(c, stem_gain=1.0, limb_gain=0.5)
    return c


PEEK_LIFT = 0.31


def peek_loop():
    c = Clip("peek_loop", 120, True, 1, "L S B",
             "Burrowed, its stem, leaf, brows and the top of its shades first: it rides 0.31 m up in the floor; "
             "the glasses slid down a little so its eyes look over them when it rises, sliding one way then the "
             "other, a brow going up; the leaf flicks now and then; risen to look, its hands rest on the floor's "
             "edge, fingers drumming")
    plant_both(c, 0, w=0.0, off=(0, 0, 0))
    body(c, 0, z=PEEK_LIFT, layer="lift")
    for f, a in ((0, -3.0), (30, 3.0), (60, 4.0), (90, -3.0)):
        body(c, f, tilt=a, turn=1.5 * a, i="smooth")
        head(c, f, turn=2.0 * a, down=-4.0, i="smooth")
    # the shades and the leaf first: the glasses low enough that their top shows over the floor as it peeks
    # least, its eyes over them when it rises; the leaf up like a periscope, turning to look round
    glasses(c, 0, 0.45)
    leaf(c, 0, lift=34.0, swing=0.0, roll=10.0)
    for f, sw in ((0, -14.0), (30, 16.0), (60, 18.0), (90, -14.0)):
        leaf(c, f, lift=34.0, swing=sw, roll=10.0 + 0.5 * sw, i="smooth", layer="scope")
    for f, x in ((0, -0.6), (22, -0.6), (32, 0.65), (50, 0.65), (58, 0.0), (68, 0.0), (80, 0.7), (100, -0.6)):
        gaze(c, f, x, 0.35, i="smooth")
    gaze(c, 0, pupil=1.0)
    lids(c, 0, up=0.3, low=0.1, shape=OPEN, tilt=-3.0)
    blink(c, 40, base=0.3)
    blink(c, 104, base=0.3)
    brows(c, 0, up=0.0, tilt=-4.0)
    brows(c, 32, up=0.9, tilt=-6.0, side="L", i="smooth")
    brows(c, 50, up=0.0, tilt=-4.0, side="L", i="smooth")
    brows(c, 80, up=0.9, tilt=-6.0, side="R", i="smooth")
    brows(c, 100, up=0.0, tilt=-4.0, side="R", i="smooth")
    leaf_flick(c, 64, amp=0.8)
    leaf(c, 0, layer="flick")
    stem(c, 0, layer="flick")
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.5)
    for side in ("L", "R"):
        arm_to(c, side, 0, (0.20, -0.32, 0.50), root=shoulder_at(30.0, 0.44), pole=(0.6, 0.3, -0.7),
               hand=(-0.2, -0.8, -0.5), thumb=(-0.8, 0.0, 0.3), body=dict(z=PEEK_LIFT), clamp=True, fingers_="relaxed")
    for f0 in (10, 70):
        for k, n in enumerate(("pinky", "middle", "index")):
            c.k("%s_L" % n, f0 + 2 * k, rot=(0, 0, 0), i="smooth", layer="drum")
            c.k("%s_L" % n, f0 + 2 * k + 2, rot=(-24.0, 0, 0), i="smooth", layer="drum")
            c.k("%s_L" % n, f0 + 2 * k + 4, rot=(0, 0, 0), i="smooth", layer="drum")
    fx(c, 0, blush=0.15, sheen=0.0)
    lens(c, 0, glint=0.0, see=0.0)
    return c


def peek_side_loop():
    c = Clip("peek_side_loop", 90, True, 1, "L S B",
             "Round a side edge (on its left): leant over, a hand on the edge, the glasses lowered so one eye looks "
             "round over the frame, the leaf poking out; a brow raised, a slow blink")
    stand(c)
    osc(c, "cog", "rot", 1, 2.0, 45, base=22.0, layer="bob")
    body(c, 0, turn=6.0, z=0.0, x=0.08)
    body(c, 45, turn=6.0, z=0.004, x=0.08)
    head(c, 0, tilt=8.0, turn=10.0)
    arm_to(c, "L", 0, (0.38, -0.10, 0.56), root=shoulder(0.0, 0.07, 0.0), pole=(0.4, 0.3, -0.8),
           hand=(0.2, -0.2, 1.0), thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="hold")
    relaxed_arms(c, 0)
    arm_to(c, "L", 0, (0.38, -0.10, 0.56), root=shoulder(0.0, 0.07, 0.0), pole=(0.4, 0.3, -0.8),
           hand=(0.2, -0.2, 1.0), thumb=(-0.3, -1.0, 0.0), clamp=True, fingers_="hold")
    glasses(c, 0, 0.75, tilt=4.0)
    for f, x in ((0, 0.55), (40, 0.4), (60, 0.65)):
        gaze(c, f, x, 0.1, i="smooth")
    gaze(c, 0, pupil=1.1)
    lids(c, 0, up=0.2, low=0.05, shape=OPEN)
    blink(c, 28, base=0.2, dur=8)
    blink(c, 72, base=0.2, dur=8)
    brows(c, 0, up=0.7, tilt=-6.0, side="L")
    brows(c, 0, up=-0.1, tilt=-4.0, side="R")
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.5)
    # the leaf round the edge first, perked up and leaning out past it
    leaf(c, 0, lift=30.0, swing=-10.0, roll=12.0)
    osc(c, "leaf", "rot", 1, 6.0, 45, layer="sway")
    fx(c, 0, blush=0.2, sheen=0.0)
    lens(c, 0, glint=0.0, see=0.0)
    return c


ANTICS = [idle_stretch, idle_wave, idle_sneeze, idle_peek, idle_hop, idle_hum, idle_trip, idle_balance,
          idle_slow_blink, idle_check_time, come_back_tada, hide_burrow, hide_dive, peek_loop, peek_side_loop]
