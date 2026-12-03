"""Tiggy's own acts in the antic slots and its play: a proud strut lap (PeekAround's other act), a swat at
the pointer it hunts, and the glance at its wrist when a meeting is near (docs/tiggy.md, "Its antics")."""

from tiggy_clips import (CLOSED, FLAT, HAPPY, O, OPEN, OPEN_SMILE, PROUD, PUFFED, SMILE, SWISH, WIDE,  # noqa: F401
                         LASH, arm, arm_to, arms, blink, body, ears, follow, foot_at_turn, fx, gaze, hands_on_hips,
                         head, keen, lids, mood, mouth, osc, own_clip, paws_down, puff, rest_face, shoulder, smug,
                         squash_track, stand, tail, tail_mood, tail_swish, whiskers)
from tiggy_clips_own import WIGGLE, _wiggle_pose


def strut_lap():
    c = own_clip("strut_lap", 84, False, 2, "S F",
                 "A proud strut lap on the spot: chest out, chin up, eyes half shut, it struts a full circle with "
                 "big swaggering steps, the tail tall and curled, glancing back over its shoulder as it shows you "
                 "its back; round again to you, a paw on its hip, the other flung out, a wink, a glint sweeping its "
                 "fur (sparkle)")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    # the chest puffs up first
    squash_track(c, [(0, 1.0, "ease"), (5, 0.95, "ease"), (10, 1.05, "out"), (66, 1.03, "ease"), (70, 0.95, "out"),
                     (74, 1.04, "ease"), (84, 1.0, "ease")])
    body(c, 0, lean=0.0, turn=0.0)
    body(c, 10, lean=-12.0, turn=0.0, i="out")
    head(c, 10, down=-22.0)
    tail_mood(c, 10, "strut")
    ears(c, 8, "smug")
    smug(c, 8, side_glance=0.2)
    lids(c, 10, up=0.5, low=0.1, shape=OPEN, brow=-9.0)
    # the lap: twelve quick steps round, each foot lifted high and set down where the turned body wants it
    steps = [(18 + 4 * k, 30.0 * (k + 1)) for k in range(12)]     # (frame the step lands, turn after it)
    c.plant("L", 10, off=(0, 0, 0))
    c.plant("R", 10, off=(0, 0, 0))
    prev = {"L": 0.0, "R": 0.0}
    for k, (f, turn) in enumerate(steps):
        side = "R" if k % 2 == 0 else "L"
        other = "L" if side == "R" else "R"
        a, b = foot_at_turn(side, prev[side]), foot_at_turn(side, turn)
        c.plant(side, f - 4, off=a)
        mid = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, 0.05)
        c.plant(side, f - 2, off=mid, i="out")
        c.plant(side, f, off=b, i="in")
        prev[side] = turn
        sg = 1.0 if side == "L" else -1.0
        # the swagger: down on the foot just set, the hips rolled over it, up as the other passes
        body(c, f, lean=-10.0, tilt=6.0 * sg, turn=turn - 15.0, z=0.0, i="smooth")
        body(c, f + 2, lean=-10.0, tilt=2.0 * sg, turn=turn - 8.0, z=0.02, i="smooth")
        c.k("foot_" + side, f - 4, rot=(0, 0, 0), i="smooth")
        c.k("foot_" + side, f - 2, rot=(22, 0, 0), i="smooth")
        c.k("foot_" + side, f - 1, rot=(-6, 0, 0), i="smooth")
        c.k("foot_" + side, f, rot=(0, 0, 0), i="smooth")
        arm(c, side, f - 2, raise_=8.0, fwd=-10.0, hand=6.0, i="smooth")
        arm(c, other, f - 2, raise_=36.0, fwd=30.0, hand=20.0, i="smooth")
    for side in ("L", "R"):
        c.k("foot_" + side, 0, rot=(0, 0, 0))
    # its back to you: a glance over its shoulder, chin up
    head(c, 30, down=-20.0, turn=0.0)
    head(c, 36, down=-18.0, tilt=10.0, turn=50.0, i="smooth")
    head(c, 46, down=-18.0, tilt=10.0, turn=50.0, i="smooth")
    head(c, 52, down=-22.0, turn=0.0, i="smooth")
    gaze(c, 34, 0.7, 0.1, pupil=0.8)
    gaze(c, 48, 0.2, 0.0)
    tail_swish(c, 12, 62, amp=10.0, period=24)
    osc(c, "tail_05", "rot", 0, 10.0, 12, f0=12, f1=60, layer="tip")
    c.k("tail_05", 0, rot=(0, 0, 0), layer="tip")
    # round to you: the pose
    body(c, 66, lean=-12.0, tilt=0.0, turn=360.0, z=0.0, i="out")
    body(c, 72, lean=-10.0, tilt=-5.0, turn=360.0, z=0.0)
    body(c, 84, lean=-4.0, tilt=0.0, turn=360.0, z=0.0)
    for side in ("L", "R"):
        c.plant(side, 64 if side == "R" else 66, w=1.0, off=foot_at_turn(side, 360.0))
        c.plant(side, 84, w=1.0, off=(0, 0, 0))
    arm_to(c, "R", 66, (0.292, -0.110, 0.238), root=shoulder(0.0, 0.0, 0.0), bend=30.0, curl=-40.0, i="out")
    arm_to(c, "R", 80, (0.292, -0.110, 0.238), root=shoulder(0.0, 0.0, 0.0), bend=30.0, curl=-40.0)
    arm_to(c, "L", 66, (0.42, -0.16, 0.40), root=shoulder(0.0, 0.06, 0.0), curl=-30.0, bend=20.0, i="snap",
           clamp=True)
    arm_to(c, "L", 78, (0.42, -0.16, 0.41), root=shoulder(0.0, 0.06, 0.0), curl=-30.0, bend=20.0, clamp=True)
    arms(c, 84, raise_=0.0)
    head(c, 66, down=-20.0, tilt=10.0, turn=0.0, i="snap")
    head(c, 78, down=-18.0, tilt=10.0)
    head(c, 84, down=-6.0, tilt=0.0)
    gaze(c, 66, 0.0, 0.0, pupil=1.0, i="snap")
    lids(c, 66, up=0.2, low=0.05, shape=OPEN, brow=-10.0, i="const")
    lids(c, 70, side="L", up=0.0, shape=HAPPY, i="const")
    lids(c, 76, side="L", up=0.2, low=0.05, shape=OPEN, i="const")
    mouth(c, 66, shape=OPEN_SMILE, open_=0.35, width=0.7, i="const")
    mouth(c, 74, shape=SMILE, open_=0.0, width=0.9, i="const")
    tail_mood(c, 66, "proud", i="out")
    tail_mood(c, 84, "proud")
    ears(c, 66, "perk", i="snap")
    ears(c, 76, "smug")
    fx(c, 0, glint=0.0)
    fx(c, 10, glint=0.3)
    fx(c, 66, glint=1.0, i="snap")
    fx(c, 76, glint=1.9, i="linear")
    fx(c, 77, glint=0.3, i="const")
    fx(c, 84, glint=0.0, blush=0.25)
    mood(c, 10, mode=PROUD, swish=0.6, i="const")
    c.event("sparkle", 70)
    follow(c, tail_gain=0.9, ear_gain=1.0, limb_gain=0.3)
    return c


def swat():
    c = own_clip("swat", 24, False, 1, "S Q F",
                 "The pointer in reach of its paw as it hunts: from the wiggle it rears up a little and swats at it "
                 "toward +X, the leading paw out with its claws, a tap (tap), then again, quicker; back down coiled")
    rest_face(c)
    _wiggle_pose(c, 0)
    mouth(c, 0, shape=FLAT, open_=0.0, width=-0.3)
    R = dict(lean=8.0, z=-0.05, y=-0.02, tilt=6.0, turn=20.0)
    body(c, 4, i="out", **R)
    body(c, 18, **R)
    _wiggle_pose(c, 24)
    head(c, 4, down=-10.0, tilt=-6.0)
    head(c, 18, down=-10.0, tilt=-6.0)
    squash_track(c, [(0, 0.88, "ease"), (3, 1.05, "out"), (9, 0.96, "snap"), (12, 1.03, "ease"), (15, 0.97, "snap"),
                     (20, 1.0, "ease"), (24, 0.88, "ease")])
    up = (0.30, -0.26, 0.48)
    hit = (0.44, -0.30, 0.22)
    kw = dict(root=shoulder(0.05, 0.05, 0.0), body=R, clamp=True)
    arm_to(c, "L", 4, up, curl=-70.0, bend=20.0, i="out", **kw)
    arm_to(c, "L", 9, hit, curl=-40.0, bend=-30.0, i="snap", **kw)
    arm_to(c, "L", 12, up, curl=-70.0, bend=20.0, **kw)
    arm_to(c, "L", 15, hit, curl=-40.0, bend=-30.0, i="snap", **kw)
    arm_to(c, "L", 19, up, curl=-60.0, bend=10.0, **kw)
    arm_to(c, "R", 4, (0.18, -0.30, 0.30), root=shoulder(0.06, 0.02, 0.0), curl=-40.0, body=R, clamp=True)
    arm_to(c, "R", 18, (0.18, -0.30, 0.30), root=shoulder(0.06, 0.02, 0.0), curl=-40.0, body=R, clamp=True)
    ears(c, 4, "perk", i="out")
    ears(c, 20, "flat", k=0.4)
    keen(c, 2, 0.8, -0.1)
    gaze(c, 2, 0.8, -0.1, pupil=1.6)
    mouth(c, 8, shape=OPEN_SMILE, open_=0.45, width=0.3, i="const")
    mouth(c, 18, shape=FLAT, open_=0.0, width=-0.3, i="const")
    whiskers(c, 0, up=0.0, fwd=0.0)
    whiskers(c, 8, up=10.0, fwd=14.0, i="snap")
    whiskers(c, 22, up=0.0, fwd=0.0)
    fx(c, 0, shine=0.5)
    fx(c, 9, shine=0.8, i="snap")
    fx(c, 24, shine=0.5)
    osc(c, "tail_05", "rot", 2, 22.0, 6, layer="tip")
    mood(c, 0, mode=LASH, swish=0.8, puff_=0.0)
    c.event("tap", 9)
    follow(c, tail_gain=1.0, ear_gain=1.0, limb_gain=0.0)
    return c


WATCH = (0.10, -0.33, 0.36)


def watch_glance():
    c = own_clip("watch_glance", 45, False, 1, "S B",
                 "A meeting soon: a casual glance at its wrist as at a watch, a double take, ears up, eyes wide, oh!; "
                 "it sees you saw, lowers the paw slowly and nods as if it had known all along, chin up, eyes half "
                 "shut, a flick of the tail")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    arm(c, "L", 0)
    kw = dict(root=shoulder(0.08, 0.03, 0.04), curl=-40.0, bend=-30.0)
    arm_to(c, "L", 6, WATCH, i="out", **kw)
    arm_to(c, "L", 18, WATCH, **kw)
    arm_to(c, "L", 28, (0.18, -0.30, 0.30), root=shoulder(0.04, 0.02, 0.02), curl=-20.0, bend=-10.0)
    arm(c, "L", 36, raise_=0.0)
    head(c, 6, down=14.0, turn=6.0)
    head(c, 9, down=14.0, turn=6.0)
    head(c, 11, down=-8.0, turn=0.0, i="snap")     # the double take
    head(c, 13, down=16.0, turn=6.0, i="snap")
    head(c, 19, down=4.0, turn=0.0)
    head(c, 24, down=-14.0, tilt=6.0)
    for f in (30, 36):
        head(c, f, down=0.0, layer="nod")
        head(c, f + 3, down=10.0, layer="nod")
    head(c, 0, down=0.0, layer="nod")
    head(c, 42, down=0.0, layer="nod")
    head(c, 45, down=0.0, tilt=0.0)
    body(c, 13, lean=-6.0, z=0.012, i="snap")
    body(c, 20, lean=0.0, z=0.0)
    body(c, 26, lean=-6.0)
    body(c, 45, lean=0.0)
    gaze(c, 6, 0.3, -0.7, i="snap")
    gaze(c, 11, 0.0, 0.1, i="snap")
    gaze(c, 13, 0.3, -0.7, i="snap")
    gaze(c, 19, 0.0, 0.0, i="snap")
    lids(c, 6, up=0.35, low=0.1, brow=-4.0, i="const")
    lids(c, 13, shape=WIDE, up=0.0, low=0.0, brow=10.0, i="const")
    lids(c, 22, shape=OPEN, up=0.45, low=0.15, brow=-8.0, i="const")
    lids(c, 42, shape=OPEN, up=0.1, low=0.0, brow=0.0)
    mouth(c, 13, shape=O, open_=0.5, i="const")
    mouth(c, 22, shape=SMILE, open_=0.0, width=0.7, i="const")
    ears(c, 13, "perk", k=1.3, i="snap")
    ears(c, 24, "smug")
    ears(c, 44, "up")
    puff(c, 12, 0.0)
    puff(c, 13, 0.4, i="snap")
    puff(c, 24, 0.0)
    tail_mood(c, 13, "puffed", i="snap")
    tail_mood(c, 26, "happy")
    tail_swish(c, 26, 44, amp=10.0, period=9)
    fx(c, 13, blush=0.5, i="snap")
    fx(c, 40, blush=0.25)
    mood(c, 13, mode=PUFFED, puff_=0.4, i="const")
    mood(c, 24, mode=PROUD, puff_=0.0, swish=0.4, i="const")
    follow(c, tail_gain=0.8, ear_gain=1.0, limb_gain=0.3)
    return c


PLAY = [strut_lap, swat, watch_glance]
