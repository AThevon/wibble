"""The clips only Tiggy has: its gaits, the pounce game, its landings, its ways of being held, its sleep and
waking, and its idle scenes (docs/tiggy.md)."""

import math

import tiggy_spec as S

from tiggy_clips import (CHEW, CLOSED, DIZZY, FLAT, HAPPY, HANG_Z, LASH, LOW, O, OPEN, OPEN_SMILE,  # noqa: F401
                         POUT, PROUD, PUFFED, RELAXED, ROAR, SMILE, SPARKLE, SWISH, WIDE, WOBBLY, WRAPPED, YAWN, arm, arms_up,
                         arm_to, arms, blink, body, cross_arms, crouch_pose, curl_pose, decay, ear, ear_flick, ears,
                         flex_pose, floor_z, follow, foot_at_turn, fx, gaze, hands_on_hips, head, hero_pose, hop, jump, keen, leg,
                         legs, lids, look, mood, mouth, osc, own_clip, paws_down, plant_both, pounce_air, puff,
                         rest_face, retime, shoulder, sit, smug, squash, squash_track, stand, tail, tail_mood, tail_swish, tail_to,
                         tiptoe, to_body, tuck, whiskers)

STALK = dict(lean=22.0, turn=24.0, z=-0.11, y=-0.03)


def _turned(p, turn):
    """A world point of the unturned pose, turned with the body `turn` degrees toward screen right."""
    a = math.radians(turn)
    return (p[0] * math.cos(a) - p[1] * math.sin(a), p[0] * math.sin(a) + p[1] * math.cos(a), p[2])


def _turned_feet(turn, dx=(0.0, 0.0), lift=(0.0, 0.0)):
    """Plant offsets (L, R) that turn the stance with the body, each foot moved dx along the travel (+X)."""
    out = []
    for k, sx in enumerate((1.0, -1.0)):
        rest = (sx * S.FOOT_C[0], S.FOOT_C[1], 0.0)
        t = _turned(rest, turn)
        out.append((t[0] - rest[0] + dx[k], t[1] - rest[1], lift[k]))
    return out


def _paw_target(side, p, turn):
    """arm_to's target for a paw at the unturned pose's point p (authored for the left side), the body turned."""
    if side == "L":
        return _turned(p, turn)
    w = _turned((-p[0], p[1], p[2]), turn)
    return (-w[0], w[1], w[2])


def _paws_down_turned(c, f, B, spread=0.17, y=-0.27, z=0.05, i="ease"):
    """paws_down for a body turned B["turn"] degrees: the paws on the floor in front of it, turned with it."""
    for side in ("L", "R"):
        arm_to(c, side, f, _paw_target(side, (spread, y, z), B.get("turn", 0.0)), root=shoulder(0.06, -0.02, 0.0),
               bend=-25.0, curl=-35.0, i=i, body=B)


def _stalk_face(c, f, i="ease"):
    keen(c, f, 0.75, -0.05, i=i)
    lids(c, f, up=0.25, low=0.2, shape=OPEN, brow=-8.0, i=i)
    fx(c, f, blush=0.0, glint=0.0, shine=0.5, i=i)


def _tail_whip(c, amp=1.0, period=10):
    """The tail low and hooked, its tip whipping (a wave that grows down the chain), never still."""
    for k, (b, a) in enumerate((("tail_02", 5.0), ("tail_03", 10.0), ("tail_04", 18.0), ("tail_05", 26.0))):
        osc(c, b, "rot", 2, a * amp, period, phase=-0.9 * k, layer="tip")
        osc(c, b, "rot", 0, 0.45 * a * amp, period, phase=-0.9 * k + 1.2, layer="tip")


def stalk_crouch():
    c = own_clip("stalk_crouch", 40, True, 1, "L S F",
                 "Stalking the pointer toward +X: turned three quarters toward it, belly low near the floor, shoulders "
                 "rolling, one paw set down slowly at a time, the head dead level and the eyes locked on, the tail "
                 "low and hooked with its tip whipping (0.05 m a step)")
    T = STALK["turn"]
    body(c, 0, **STALK)
    squash(c, 0, 0.9)
    head(c, 0, down=-26.0, turn=-6.0)
    # the shoulders roll under a head that stays level
    for f, s in ((0, 1.0), (20, -1.0)):
        body(c, f, tilt=5.0 * s, turn=3.0 * s, i="smooth", layer="sway")
        head(c, f, tilt=-5.0 * s, turn=-3.0 * s, i="smooth", layer="sway")
    for side, f0 in (("L", 0), ("R", 20)):
        def paw(f, dx, dz, i="ease", side=side):
            arm_to(c, side, f, _paw_target(side, (0.15 + dx, -0.29, 0.05 + dz), T), root=shoulder(0.06, -0.02, 0.0),
                   bend=-25.0, curl=-35.0, body=STALK, i=i)
        paw(f0, 0.03, 0.0)
        paw((f0 + 6) % 40, 0.0, 0.0)
        paw((f0 + 14) % 40, -0.025, 0.04)
        paw((f0 + 20) % 40, -0.035, 0.0, i="in")
    # the feet turned with it, each planted foot sliding back as it creeps, lifted and set down ahead
    for k, (side, f0) in enumerate((("L", 10), ("R", 30))):
        def foot(f, dx, lift=0.0, i="ease", k=k, side=side):
            o = _turned_feet(T, dx=(dx, dx), lift=(lift, lift))[k]
            c.plant(side, f % 40, w=1.0, off=o, i=i)
        foot(f0, 0.025, i="out")
        foot(f0 + 20, -0.025)
        foot(f0 + 26, -0.005, lift=0.03)
        foot(f0 + 34, 0.02, i="in")
    tail_mood(c, 0, "crouch")
    _tail_whip(c, 1.0, 10)
    ears(c, 0, "perk")
    _stalk_face(c, 0)
    mouth(c, 0, shape=FLAT, open_=0.0, width=-0.3)
    mood(c, 0, mode=LASH, swish=0.3, puff_=0.0)
    follow(c, tail_gain=0.5, ear_gain=0.5, limb_gain=0.0)
    return c


WIGGLE = dict(lean=24.0, turn=34.0, z=-0.13, y=-0.03)


def _wiggle_pose(c, f, i="ease"):
    T = WIGGLE["turn"]
    body(c, f, i=i, **WIGGLE)
    squash(c, f, 0.88, i=i)
    head(c, f, down=-30.0, turn=-8.0, i=i)
    for side in ("L", "R"):
        arm_to(c, side, f, _paw_target(side, (0.14, -0.31, 0.05), T), root=shoulder(0.06, -0.02, 0.0), bend=-25.0,
               curl=-35.0, i=i, body=WIGGLE)
    feet = _turned_feet(T)
    c.plant("L", f, w=1.0, off=feet[0], i=i)
    c.plant("R", f, w=1.0, off=feet[1], i=i)
    tail_mood(c, f, "crouch", i=i)
    ears(c, f, "flat", k=0.4, i=i)
    _stalk_face(c, f, i=i)
    gaze(c, f, 0.75, -0.05, pupil=1.6, i=i)


def butt_wiggle():
    c = own_clip("butt_wiggle", 24, True, 1, "S F",
                 "Coiled to pounce, turned three quarters toward it: down low on its paws, the rear wiggling side to "
                 "side, the feet treading, the tail tip lashing, the pupils huge and the eyes catching the light")
    _wiggle_pose(c, 0)
    mouth(c, 0, shape=FLAT, open_=0.0, width=-0.3)
    # the rear swings and rolls about the planted front paws; the head stays locked on
    osc(c, "cog", "rot", 2, 10.0, 8, layer="wiggle")
    osc(c, "cog", "rot", 1, 7.0, 8, phase=0.6, layer="wiggle")
    osc(c, "cog", "loc", 0, 0.018, 8, phase=0.6, layer="wiggle")
    osc(c, "cog", "loc", 2, 0.006, 4, layer="wiggle")
    osc(c, "crown", "rot", 2, -10.0, 8, layer="wiggle")
    osc(c, "crown", "rot", 1, -7.0, 8, phase=0.6, layer="wiggle")
    _tail_whip(c, 1.2, 6)
    feet = _turned_feet(WIGGLE["turn"])
    for f in (0, 12):
        for k, (side, d) in enumerate((("L", 0), ("R", 6))):
            o = feet[k]
            c.plant(side, f + d, off=o)
            c.plant(side, f + d + 3, off=(o[0], o[1], 0.014))
            c.plant(side, f + d + 6, off=o)
    mood(c, 0, mode=LASH, swish=0.8, puff_=0.0)
    return c


def pounce():
    c = own_clip("pounce", 60, False, 1, "S Q F",
                 "The pounce, from the wiggle: a last squeeze down, a spring toward +X (pounce, frame 4), stretched long "
                 "with both paws reaching, down paws first (land, frame 16), pinning its prey; a peek under its paws: "
                 "nothing there. A blink, a glance at the pointer just ahead, and it plays it off: sits up, licks a "
                 "paw, chin up, eyes half shut, looking anywhere but at it, the tail flicking; a sly glance back")
    rest_face(c)
    _wiggle_pose(c, 0)
    mouth(c, 0, shape=FLAT, open_=0.0, width=-0.3)
    body(c, 3, lean=28.0, turn=34.0, z=-0.11, y=-0.03, i="in")
    squash_track(c, [(0, 0.88, "ease"), (3, 0.87, "in"), (5, 1.14, "snap"), (10, 1.14, "ease"), (13, 1.06, "ease"),
                     (16, 0.86, "out"), (21, 1.02, "ease"), (26, 1.0, "ease"), (31, 0.97, "ease"), (35, 1.03, "out"),
                     (40, 1.0, "ease")])
    # off the floor already reaching: the body tips over toward it as it springs
    body(c, 6, lean=8.0, tilt=36.0, turn=20.0, x=0.0, z=0.0, i="out")
    pounce_air(c, 10, h=0.22)
    hop(c, 4, 0.0, i="out")
    hop(c, 16, 0.0, i="in")
    B = dict(lean=30.0, tilt=10.0, turn=18.0, x=0.12, z=-0.08)
    body(c, 16, **B)
    _paws_down_turned(c, 16, B, spread=0.20, y=-0.26, z=0.05)
    _paws_down_turned(c, 21, B, spread=0.20, y=-0.26, z=0.05)
    legs(c, 16)
    plant_both(c, 5, w=1.0)
    plant_both(c, 7, w=0.0)
    legs(c, 6)
    plant_both(c, 13, w=0.0)
    for side in ("L", "R"):
        c.plant(side, 14, w=1.0, off=(0.10, 0.0, 0.0))
        c.plant(side, 60, w=1.0, off=(0.10, 0.0, 0.0))
    legs(c, 12, kick=20.0, lift=0.05, foot_up=20.0)
    head(c, 16, down=-10.0, tilt=-10.0)
    # the peek under its paws: they lift, it looks: nothing
    P = dict(lean=26.0, tilt=4.0, turn=12.0, x=0.12, z=-0.07)
    body(c, 24, **P)
    _paws_down_turned(c, 25, P, spread=0.22, y=-0.30, z=0.10)
    _paws_down_turned(c, 29, P, spread=0.22, y=-0.30, z=0.10)
    head(c, 22, down=14.0, tilt=0.0)
    head(c, 26, down=20.0, tilt=-8.0)
    head(c, 30, down=-4.0, tilt=6.0, turn=10.0, i="snap")
    gaze(c, 22, 0.1, -0.85)
    gaze(c, 28, 0.1, -0.85)
    gaze(c, 30, 0.75, 0.0, pupil=1.2, i="snap")
    lids(c, 22, up=0.0, low=0.2, brow=0.0)
    lids(c, 28, shape=WIDE, up=0.0, low=0.0, brow=6.0, i="const")
    blink(c, 31, base=0.1, dur=4)
    ears(c, 4, "back", i="snap")
    ears(c, 17, "perk")
    ears(c, 28, "back", k=0.5)
    # it plays it off: sits up, a lick of its paw, chin up, eyes anywhere but on it
    S_ = dict(lean=-6.0, tilt=0.0, turn=0.0, x=0.10, z=0.0)
    body(c, 36, i="out", **S_)
    body(c, 60, lean=-4.0, turn=0.0, x=0.10, z=0.0)
    arm(c, "R", 34, raise_=0.0)
    arm_to(c, "L", 36, (0.03, -0.34, 0.47), root=shoulder(0.09, 0.04, 0.06), curl=40.0, i="out")
    arm_to(c, "L", 48, (0.03, -0.34, 0.47), root=shoulder(0.09, 0.04, 0.06), curl=40.0)
    arm(c, "L", 56, raise_=0.0)
    for f in (38, 43):
        mouth(c, f, shape=OPEN_SMILE, open_=0.3, i="const")
        mouth(c, f + 3, shape=FLAT, open_=0.0, i="const")
        head(c, f, down=8.0, layer="lick")
        head(c, f + 3, down=0.0, layer="lick")
    head(c, 0, down=0.0, tilt=0.0, turn=0.0, layer="lick")
    head(c, 36, down=-16.0, tilt=-8.0, turn=-14.0)
    head(c, 50, down=-16.0, tilt=-8.0, turn=-14.0)
    head(c, 54, down=-10.0, tilt=4.0, turn=4.0)
    gaze(c, 36, -0.6, 0.15, pupil=0.85)
    gaze(c, 50, -0.6, 0.15)
    gaze(c, 53, 0.55, 0.0, i="snap")
    lids(c, 36, shape=OPEN, up=0.55, low=0.1, brow=-8.0, i="const")
    lids(c, 53, shape=OPEN, up=0.4, low=0.15, brow=-10.0, i="const")
    mouth(c, 50, shape=SMILE, open_=0.0, width=0.5, i="const")
    ears(c, 36, "smug")
    tail_mood(c, 10, "stream")
    tail_mood(c, 16, "puffed")
    tail_mood(c, 24, "crouch")
    tail_mood(c, 30, "swish")
    tail_mood(c, 40, "proud")
    tail_swish(c, 30, 58, amp=12.0, period=10)
    fx(c, 16, shine=0.0)
    fx(c, 28, blush=0.5)
    fx(c, 40, glint=0.3, blush=0.4)
    fx(c, 60, glint=0.0, blush=0.25)
    mood(c, 4, mode=LASH, swish=0.0, i="const")
    mood(c, 30, mode=SWISH, swish=0.6, i="const")
    mood(c, 44, mode=PROUD, swish=0.5, i="const")
    c.event("pounce", 4)
    c.event("launch", 4)
    c.event("land", 16)
    c.event("dust_puff", 16)
    c.event("lick", 38)
    follow(c, tail_gain=1.1, ear_gain=1.0, limb_gain=0.0)
    return c


def pounce_catch():
    c = own_clip("pounce_catch", 60, False, 1, "S Q F",
                 "The pounce that lands on the pointer (Catch): from the pounce's landing pose, paws down pinning "
                 "it, a peek under its paws: got it! Eyes wide, a grin; then a proud little hold, both paws kept "
                 "pressed on it, rear up and wiggling, chin up, a smug look at you, the tail curled proud and "
                 "flicking, a glint; let go, it lifts a paw to peek once more, pats it (tap) and sits up pleased")
    # frame 0 is the pounce's landing (its frame 16), so the switch at the landing is seamless
    B = dict(lean=30.0, tilt=10.0, turn=18.0, x=0.12, z=-0.08)
    body(c, 0, **B)
    squash(c, 0, 0.86)
    _paws_down_turned(c, 0, B, spread=0.20, y=-0.26, z=0.05)
    legs(c, 0)
    for side in ("L", "R"):
        c.plant(side, 0, w=1.0, off=(0.10, 0.0, 0.0))
        c.plant(side, 60, w=1.0, off=(0.10, 0.0, 0.0))
    head(c, 0, down=-10.0, tilt=-10.0, turn=0.0)
    keen(c, 0, 0.75, -0.05)
    lids(c, 0, up=0.25, low=0.2, shape=OPEN, brow=-8.0)
    mouth(c, 0, shape=FLAT, open_=0.0, width=-0.3)
    ears(c, 0, "perk")
    tail_mood(c, 0, "puffed")
    fx(c, 0, blush=0.0, glint=0.0, shine=0.0)
    mood(c, 0, mode=LASH, swish=0.0, i="const")
    squash_track(c, [(0, 0.86, "ease"), (5, 1.02, "ease"), (9, 0.97, "ease"), (12, 1.04, "snap"),
                     (15, 0.98, "ease"), (22, 1.03, "ease"), (28, 0.98, "ease"), (34, 1.03, "ease"),
                     (40, 1.0, "ease"), (47, 0.96, "out"), (51, 1.03, "ease"), (56, 1.0, "ease")])
    # a peek under its paws, pressed down on it
    P = dict(lean=26.0, tilt=4.0, turn=12.0, x=0.12, z=-0.07)
    body(c, 5, **P)
    _paws_down_turned(c, 5, P, spread=0.21, y=-0.27, z=0.045)
    head(c, 4, down=16.0, tilt=0.0)
    head(c, 9, down=20.0, tilt=-6.0)
    gaze(c, 4, 0.1, -0.85)
    gaze(c, 9, 0.1, -0.85)
    lids(c, 4, up=0.0, low=0.2, brow=0.0)
    # got it! the head snaps up to you, eyes wide, a grin
    head(c, 12, down=-8.0, tilt=8.0, turn=-12.0, i="snap")
    gaze(c, 12, -0.2, 0.1, pupil=1.5, i="snap")
    lids(c, 12, shape=WIDE, up=0.0, low=0.0, brow=8.0, i="const")
    mouth(c, 12, shape=OPEN_SMILE, open_=0.5, width=0.6, i="const")
    ears(c, 12, "perk", i="snap")
    tail_mood(c, 12, "proud", i="snap")
    fx(c, 12, shine=0.8, blush=0.3, i="snap")
    # the proud hold: rear up and wiggling, chin up, a smug look at you, the paws kept on it
    H = dict(lean=22.0, tilt=2.0, turn=10.0, x=0.12, z=-0.05)
    body(c, 16, **H)
    body(c, 36, **H)
    _paws_down_turned(c, 16, H, spread=0.21, y=-0.27, z=0.05)
    _paws_down_turned(c, 36, H, spread=0.21, y=-0.27, z=0.05)
    osc(c, "cog", "rot", 1, 4.0, 8, f0=16, f1=36, layer="wiggle", env=decay(16, 24))
    c.k("cog", 0, rot=(0, 0, 0), layer="wiggle")
    c.k("cog", 38, rot=(0, 0, 0), layer="wiggle")
    head(c, 18, down=-18.0, tilt=10.0, turn=-14.0)
    head(c, 34, down=-16.0, tilt=8.0, turn=-12.0)
    gaze(c, 18, -0.35, 0.2, pupil=1.0)
    gaze(c, 34, -0.35, 0.2)
    lids(c, 18, shape=OPEN, up=0.45, low=0.15, brow=-10.0, i="const")
    lids(c, 26, shape=HAPPY, up=0.0, i="const")
    lids(c, 31, shape=OPEN, up=0.45, low=0.15, brow=-10.0, i="const")
    mouth(c, 18, shape=SMILE, open_=0.0, width=0.9, i="const")
    ears(c, 20, "smug")
    tail_mood(c, 24, "proud")
    osc(c, "tail_05", "rot", 0, 14.0, 8, f0=20, f1=40, layer="tip")
    c.k("tail_05", 0, rot=(0, 0, 0), layer="tip")
    fx(c, 20, glint=0.6, blush=0.45)
    fx(c, 34, glint=0.4, shine=0.3)
    mood(c, 16, mode=PROUD, swish=0.4, i="const")
    # let go: a paw lifts to peek once more, a pat, and it sits up pleased
    U = dict(lean=10.0, tilt=0.0, turn=6.0, x=0.11, z=-0.02)
    body(c, 42, **U)
    arm_to(c, "R", 40, _paw_target("R", (0.21, -0.27, 0.05), 10.0), root=shoulder(0.06, -0.02, 0.0), bend=-25.0,
           curl=-35.0, body=H)
    arm_to(c, "L", 42, _paw_target("L", (0.22, -0.28, 0.15), 6.0), root=shoulder(0.07, 0.0, 0.0), bend=-10.0,
           curl=-50.0, body=U)
    arm_to(c, "L", 45, _paw_target("L", (0.22, -0.28, 0.06), 6.0), root=shoulder(0.07, -0.02, 0.0), bend=-25.0,
           curl=-35.0, body=U, i="snap", clamp=True)
    arm(c, "R", 48, raise_=0.0)
    head(c, 41, down=14.0, tilt=0.0, turn=0.0)
    gaze(c, 41, 0.3, -0.7)
    S_ = dict(lean=-4.0, tilt=0.0, turn=0.0, x=0.10, z=0.0)
    body(c, 52, **S_)
    body(c, 60, **S_)
    arm_to(c, "L", 50, _paw_target("L", (0.22, -0.28, 0.12), 0.0), root=shoulder(0.07, -0.02, 0.0), bend=-25.0,
           curl=-35.0, body=dict(lean=2.0, x=0.10, z=-0.01), clamp=True)
    hands_on_hips(c, 56)
    hands_on_hips(c, 60)
    head(c, 50, down=-12.0, tilt=6.0, turn=-6.0)
    head(c, 60, down=-10.0, tilt=4.0, turn=-4.0)
    gaze(c, 48, -0.3, 0.15)
    gaze(c, 60, -0.2, 0.1, pupil=1.0)
    lids(c, 48, shape=OPEN, up=0.4, low=0.15, brow=-8.0, i="const")
    ears(c, 48, "smug")
    tail_mood(c, 50, "happy")
    fx(c, 48, glint=0.0, shine=0.0, blush=0.3)
    c.event("tap", 45)
    follow(c, tail_gain=1.0, ear_gain=1.0, limb_gain=0.0)
    return c


def strut():
    c = own_clip("strut", 32, True, 1, "L S Q F B",
                 "Showing off toward +X (two steps of 0.10 m): chest out, chin up, eyes half shut, a swagger of the "
                 "hips over each step and a bounce, the arms swinging wide, the tail tall and curled, swaying")
    body(c, 0, lean=-11.0)
    for f0, s in ((0, 1.0), (16, -1.0)):
        # down on the planted foot, the hips rolled over it; up and across as the other passes
        body(c, f0, tilt=11.0 * s, turn=10.0 * s, x=0.016 * s, z=-0.008, i="smooth", layer="sway")
        body(c, f0 + 8, tilt=3.0 * s, turn=3.0 * s, x=0.0, z=0.024, i="smooth", layer="sway")
        head(c, f0 + 2, tilt=-9.0 * s, turn=-6.0 * s, i="smooth", layer="sway")
        head(c, f0 + 10, tilt=-2.0 * s, turn=-1.0 * s, i="smooth", layer="sway")
    head(c, 0, down=-20.0)
    squash_track(c, [(0, 0.95, "out"), (8, 1.04, "ease"), (16, 0.95, "out"), (24, 1.04, "ease"), (32, 0.95, "out")])
    c.plant("R", 0, w=1.0, off=(-0.05, 0, 0.0), i="out")
    c.plant("R", 6, off=(-0.02, -0.01, 0.06))
    c.plant("R", 12, off=(0.04, -0.01, 0.03), i="in")
    c.plant("R", 16, off=(0.05, 0, 0.0), i="linear")
    c.plant("L", 0, w=1.0, off=(0.05, 0, 0.0), i="linear")
    c.plant("L", 16, off=(-0.05, 0, 0.0), i="out")
    c.plant("L", 22, off=(-0.02, -0.01, 0.06))
    c.plant("L", 28, off=(0.04, -0.01, 0.03), i="in")
    c.k("foot_R", 0, rot=(0, 0, 0), i="smooth").k("foot_R", 5, rot=(30, 0, 0), i="smooth")
    c.k("foot_R", 11, rot=(-24, 0, 0), i="smooth").k("foot_R", 16, rot=(0, 0, 0), i="smooth")
    c.k("foot_L", 16, rot=(0, 0, 0), i="smooth").k("foot_L", 21, rot=(30, 0, 0), i="smooth")
    c.k("foot_L", 27, rot=(-24, 0, 0), i="smooth").k("foot_L", 0, rot=(0, 0, 0), i="smooth")
    for f, rl, rr in ((3, -4.0, 40.0), (11, 10.0, 10.0), (19, 40.0, -4.0), (27, 10.0, 10.0)):
        arm(c, "L", f, raise_=rl, fwd=0.8 * abs(rl), hand=0.6 * rl, i="smooth")
        arm(c, "R", f, raise_=rr, fwd=0.8 * abs(rr), hand=0.6 * rr, i="smooth")
    tail_mood(c, 0, "strut")
    tail_swish(c, 0, 32, amp=8.0, period=32, loop=True)
    # the curled tip bobs with each step
    osc(c, "tail_05", "rot", 0, 9.0, 16, layer="tip")
    ears(c, 0, "smug")
    smug(c, 0, side_glance=0.4)
    lids(c, 0, up=0.5, low=0.1, shape=OPEN, brow=-9.0)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.85)
    fx(c, 0, blush=0.2, glint=0.3, shine=0.0)
    mood(c, 0, mode=PROUD, swish=0.6, puff_=0.0)
    follow(c, tail_gain=0.8, ear_gain=0.9, limb_gain=0.3)
    return c


PROWL = dict(lean=12.0, z=-0.05)


def prowl():
    c = own_clip("prowl", 40, True, 1, "L S F B",
                 "Sneaking toward +X (two steps of 0.07 m): low, on tiptoe, each foot lifted high and set down slowly "
                 "and silently, a pause on each, the head held steady and low, eyes narrowed, the tail low and level "
                 "with its tip curling")
    body(c, 0, **PROWL)
    for f0, s in ((0, 1.0), (20, -1.0)):
        body(c, f0 + 4, tilt=4.0 * s, z=0.006, i="smooth", layer="sway")
        body(c, f0 + 14, tilt=1.0 * s, z=-0.004, i="smooth", layer="sway")
        head(c, f0 + 4, tilt=-4.0 * s, down=-3.0, i="smooth", layer="sway")
        head(c, f0 + 14, tilt=-1.0 * s, down=0.0, i="smooth", layer="sway")
    head(c, 0, down=-14.0)
    c.plant("R", 0, w=1.0, off=(-0.035, 0, 0.0))
    c.plant("R", 4, off=(-0.035, 0, 0.0), i="out")
    c.plant("R", 10, off=(-0.01, -0.01, 0.06))
    c.plant("R", 16, off=(0.03, -0.01, 0.02))
    c.plant("R", 20, off=(0.035, 0, 0.0), i="in")
    c.plant("L", 0, w=1.0, off=(0.035, 0, 0.0), i="linear")
    c.plant("L", 20, off=(-0.035, 0, 0.0))
    c.plant("L", 24, off=(-0.035, 0, 0.0), i="out")
    c.plant("L", 30, off=(-0.01, -0.01, 0.06))
    c.plant("L", 36, off=(0.03, -0.01, 0.02))
    for side, f0 in (("R", 0), ("L", 20)):
        c.k("foot_" + side, f0, rot=(0, 0, 0), i="smooth")
        c.k("foot_" + side, f0 + 4, rot=(0, 0, 0), i="smooth")
        c.k("foot_" + side, f0 + 10, rot=(34, 0, 0), i="smooth")
        c.k("foot_" + side, f0 + 16, rot=(-24, 0, 0), i="smooth")
    for f, rl, rr in ((6, 26.0, -6.0), (26, -6.0, 26.0)):
        arm(c, "L", f, raise_=-10.0 + 0.3 * rl, fwd=rl, hand=-0.8 * rl, i="smooth")
        arm(c, "R", f, raise_=-10.0 + 0.3 * rr, fwd=rr, hand=-0.8 * rr, i="smooth")
    tail_to(c, 0, [(-0.15, 0.26, 0.15), (-0.26, 0.29, 0.12), (-0.36, 0.28, 0.12), (-0.43, 0.23, 0.18),
                   (-0.45, 0.16, 0.29)])
    osc(c, "tail_05", "rot", 0, 10.0, 20, layer="tip")
    ears(c, 0, "perk")
    keen(c, 0, 0.7, -0.1)
    lids(c, 0, up=0.35, low=0.2, brow=-8.0)
    mouth(c, 0, shape=FLAT, open_=0.0, width=-0.2)
    fx(c, 0, blush=0.0, glint=0.0, shine=0.35)
    mood(c, 0, mode=LOW, swish=0.2, puff_=0.0)
    follow(c, tail_gain=0.5, ear_gain=0.6, limb_gain=0.2)
    return c


def tiny_roar():
    c = own_clip("tiny_roar", 60, False, 2, "S B F",
                 "Rears up, a huge breath, claws up and the biggest roar... and out comes a squeak (squeak). Frozen, "
                 "ears up, a blush; a look round; then it snaps into its fiercest pose (roar), claws out, as if the "
                 "squeak was the scary part")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    body(c, 8, lean=-12.0, z=0.01)
    body(c, 11, lean=-8.0, z=0.02, i="out")
    body(c, 15, lean=-10.0, z=0.02)
    body(c, 16, lean=6.0, z=0.0, i="snap")
    body(c, 22, lean=4.0)
    squash_track(c, [(0, 1.0, "ease"), (8, 1.06, "ease"), (11, 1.12, "out"), (15, 1.1, "ease"), (16, 0.97, "snap"),
                     (22, 1.0, "ease"), (34, 0.92, "snap"), (38, 1.02, "ease"), (52, 1.0, "ease")])
    tiptoe(c, 0, 0.0)
    tiptoe(c, 10, 20.0)
    tiptoe(c, 15, 0.0)
    for side in ("L", "R"):
        # the claws flung up and wide for the roar, held, then snatched in for the squeak
        arm_to(c, side, 11, (0.40, -0.14, 0.60), root=shoulder(0.02, 0.08, 0.0), curl=-75.0, bend=-10.0, i="out",
               clamp=True)
        arm_to(c, side, 15, (0.41, -0.14, 0.61), root=shoulder(0.02, 0.08, 0.0), curl=-75.0, bend=-10.0, clamp=True)
        arm_to(c, side, 16, (0.24, -0.30, 0.50), root=shoulder(0.06, 0.06, 0.0), curl=-70.0, bend=-20.0, i="snap",
               clamp=True)
    arms(c, 22, raise_=-6.0, fwd=10.0)
    head(c, 8, down=-16.0)
    head(c, 11, down=-10.0, i="out")
    head(c, 15, down=-12.0)
    head(c, 16, down=4.0, i="snap")
    head(c, 22, down=0.0)
    mouth(c, 8, shape=O, open_=0.2, i="const")
    mouth(c, 11, shape=ROAR, open_=1.0, i="const")
    mouth(c, 16, shape=O, open_=0.15, i="const")
    mouth(c, 21, shape=FLAT, open_=0.0, width=-0.3, i="const")
    lids(c, 8, up=0.0, brow=-8.0)
    lids(c, 11, up=0.3, low=0.2, brow=-20.0, i="out")
    whiskers(c, 11, up=16.0, fwd=10.0, i="out")
    whiskers(c, 16, up=0.0, fwd=0.0, i="snap")
    lids(c, 17, shape=WIDE, up=0.0, brow=6.0, i="const")
    ears(c, 10, "flat")
    ears(c, 17, "perk", k=1.4, i="snap")
    fx(c, 17, blush=0.2)
    fx(c, 22, blush=0.9)
    fx(c, 30, blush=0.7)
    look(c, 24, -0.8, 0.0, turn=-14.0)
    look(c, 28, 0.8, 0.0, turn=14.0)
    look(c, 32, 0.0, 0.1, turn=0.0)
    tail_mood(c, 17, "puffed", i="snap")
    puff(c, 16, 0.0)
    puff(c, 17, 0.5, i="snap")
    # the fierce pose: crouched, claws up, the brow down, a growl of a face (all show)
    B = dict(lean=10.0, z=-0.05, tilt=-4.0)
    body(c, 34, i="snap", **B)
    body(c, 52, **B)
    for side, z in (("L", 0.50), ("R", 0.44)):
        # claws out wide to the sides, curled like hooks
        arm_to(c, side, 34, (0.40, -0.20, z), root=shoulder(0.04, 0.07, 0.0), curl=-85.0, bend=-25.0, i="snap",
               clamp=True)
        arm_to(c, side, 52, (0.40, -0.20, z + 0.01), root=shoulder(0.04, 0.07, 0.0), curl=-85.0, bend=-25.0,
               clamp=True)
    head(c, 34, down=10.0, tilt=-8.0, i="snap")
    head(c, 52, down=8.0, tilt=-8.0)
    lids(c, 34, shape=OPEN, up=0.38, low=0.28, brow=-24.0, i="const")
    mouth(c, 34, shape=ROAR, open_=0.75, width=0.2, i="const")
    ears(c, 34, "flat", i="snap")
    puff(c, 34, 1.0, i="snap")
    puff(c, 52, 0.8)
    tail_mood(c, 34, "puffed", i="snap")
    whiskers(c, 34, up=14.0, fwd=10.0, i="snap")
    fx(c, 34, blush=0.3, shine=0.6, i="snap")
    # and it relaxes, very pleased with how scary that was
    body(c, 60, lean=-4.0, z=0.0, tilt=0.0)
    hands_on_hips(c, 58)
    head(c, 60, down=-12.0, tilt=6.0)
    puff(c, 59, 0.0)
    tail_mood(c, 60, "proud")
    ears(c, 58, "smug")
    whiskers(c, 58, up=0.0, fwd=0.0)
    smug(c, 56, side_glance=0.3)
    fx(c, 58, shine=0.0, glint=0.5, blush=0.3)
    mood(c, 17, mode=PUFFED, puff_=0.5, i="const")
    mood(c, 34, mode=LASH, puff_=1.0, i="const")
    mood(c, 56, mode=PROUD, puff_=0.0, i="const")
    c.event("squeak", 16)
    c.event("roar", 34)
    follow(c, tail_gain=1.0, ear_gain=1.2, limb_gain=0.3)
    # the Sneeze slot's length: the fierce pose held longer, a growl of a tremble in it
    retime(c, 66, [(0, 0), (34, 34), (52, 58), (60, 66)])
    osc(c, "cog", "rot", 1, 1.6, 3, f0=36, f1=56, layer="tremble")
    c.k("cog", 0, rot=(0, 0, 0), layer="tremble")
    c.k("cog", 58, rot=(0, 0, 0), layer="tremble")
    return c


def land_cat():
    c = own_clip("land_cat", 40, False, 1, "S Q R F",
                 "A hard landing (impact) taken like a cat: down on its feet in a superhero pose, turned three quarters "
                 "toward screen right, one paw on the floor ahead, the other arm flung back and up, a knee down, the "
                 "head turned to you, chin up, a dust puff; it holds it a beat (a glint), then rises, turns back to "
                 "you, paws on its hips, with a smug flick of the tail")
    stand(c)
    rest_face(c)
    squash_track(c, [(0, 0.86, "out"), (3, 0.97, "ease"), (6, 1.02, "ease"), (9, 1.0, "ease"), (20, 0.98, "ease"),
                     (24, 1.06, "out"), (28, 1.0, "ease")])
    hero_pose(c, 0, depth=1.35, lean=30.0, i="out")
    hero_pose(c, 4, i="ease")
    hero_pose(c, 18, i="smooth")
    # up, turned back to the viewer, paws on its hips
    body(c, 25, lean=-6.0, tilt=0.0, turn=0.0, z=0.012, i="out")
    body(c, 30, lean=-4.0, tilt=0.0, turn=0.0, z=0.0)
    hands_on_hips(c, 25, i="out")
    hands_on_hips(c, 40)
    plant_both(c, 24, w=1.0, off=(0.0, 0.0, 0.0), i="out")
    c.k("foot_L", 24, rot=(0, 0, 0), i="out")
    c.k("foot_R", 24, rot=(0, 0, 0), i="out")
    head(c, 25, down=-16.0, tilt=7.0, turn=0.0, i="out")
    head(c, 40, down=-14.0, tilt=6.0, turn=0.0)
    # the tail: puffed on impact, up in an S behind it through the pose, then curled proud and flicked
    tail_mood(c, 0, "puffed", i="out")
    tail(c, 5, up=32.0, swing=50.0, curl=14.0, tip=34.0)
    tail(c, 18, up=26.0, swing=48.0, curl=16.0, tip=40.0, i="smooth")
    tail_mood(c, 27, "proud", i="out")
    tail_mood(c, 40, "proud")
    osc(c, "tail_05", "rot", 2, 20.0, 5, f0=28, f1=38, layer="flick")
    c.k("tail_05", 0, rot=(0, 0, 0), layer="flick")
    c.k("tail_05", 40, rot=(0, 0, 0), layer="flick")
    puff(c, 0, 0.9, i="out")
    puff(c, 8, 0.0)
    ears(c, 0, "flat", k=0.6)
    ears(c, 4, "back", k=0.6)
    ears(c, 18, "up")
    ears(c, 26, "smug")
    lids(c, 0, shape=CLOSED, up=1.0, i="const")
    lids(c, 3, shape=OPEN, up=0.32, low=0.12, brow=-14.0, i="const")
    blink(c, 21, base=0.32, dur=4)
    mouth(c, 0, shape=FLAT, width=-0.2, i="const")
    mouth(c, 3, shape=SMILE, width=0.7, i="const")
    smug(c, 27, side_glance=0.2)
    fx(c, 3, glint=0.0)
    fx(c, 8, glint=1.0, i="snap")
    fx(c, 15, glint=1.9)
    fx(c, 18, glint=0.2)
    fx(c, 40, glint=0.0)
    mood(c, 0, mode=PUFFED, puff_=0.9, i="const")
    mood(c, 4, mode=PROUD, puff_=0.0, swish=0.4, i="const")
    c.event("impact", 0)
    c.event("dust_puff", 0)
    c.event("sparkle", 9)
    follow(c, tail_gain=1.2, ear_gain=1.2, limb_gain=0.3)
    return c


SIDE = dict(tilt=82.0, lean=0.0, turn=0.0)


def land_overdo():
    c = own_clip("land_overdo", 54, False, 1, "S Q R F",
                 "A superhero landing that overdoes it: the pose, a wobble forward, too far, and it topples over onto "
                 "its side, legs in the air, dizzy; it springs back up, dusts itself off and poses as if that was the "
                 "plan")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "puffed")
    squash_track(c, [(0, 0.86, "ease"), (4, 1.0, "ease"), (17, 0.92, "out"), (21, 1.0, "ease"), (34, 0.9, "ease"),
                     (37, 1.1, "snap"), (42, 1.0, "ease")])
    hero_pose(c, 0, depth=1.35, lean=30.0, i="out")
    hero_pose(c, 5)
    # too proud: it leans into the pose, further, and over it goes toward screen right (the tail side up)
    body(c, 9, lean=34.0, tilt=10.0, turn=34.0, z=-0.07)
    body(c, 12, lean=18.0, tilt=34.0, turn=16.0, z=-0.06, i="in")
    plant_both(c, 14, w=1.0, off=(0.04, 0.0, 0.0))
    plant_both(c, 16, w=0.0)
    legs(c, 16)
    # on its side the ball is wider than tall: it lands back toward the middle of its window
    body(c, 17, z=floor_z(0.0, 82.0) + 0.006, x=-0.06, i="in", **SIDE)
    body(c, 30, z=floor_z(0.0, 82.0) + 0.018, x=-0.06, **SIDE)
    leg(c, "L", 18, out=30.0, kick=10.0, foot_up=-30.0)
    leg(c, "R", 18, out=-10.0, kick=10.0, lift=0.04, foot_up=-30.0)
    for f in (20, 24, 28):
        leg(c, "L", f, out=40.0, kick=20.0, foot_up=-20.0, i="smooth")
        leg(c, "R", f + 2, out=-5.0, kick=-10.0, foot_up=-40.0, i="smooth")
    for side in ("L", "R"):
        arm(c, side, 10, raise_=60.0, fwd=20.0, hand=20.0)
        arm(c, side, 18, raise_=40.0, fwd=10.0, hand=-20.0)
        arm(c, side, 30, raise_=30.0, fwd=10.0, hand=-20.0)
    head(c, 18, tilt=-10.0, down=0.0, turn=0.0)
    head(c, 30, tilt=-14.0, turn=0.0)
    lids(c, 10, shape=WIDE, up=0.0, i="const")
    lids(c, 18, shape=DIZZY, up=0.0, i="const")
    lids(c, 32, shape=OPEN, up=0.1, i="const")
    mouth(c, 10, shape=O, open_=0.5, i="const")
    mouth(c, 18, shape=WOBBLY, open_=0.1, i="const")
    tail_mood(c, 12, "swish")
    tail_mood(c, 20, "level")
    ears(c, 12, "flat")
    ears(c, 20, "droop")
    # back up in one spring
    body(c, 34, lean=10.0, tilt=20.0, turn=0.0, z=-0.05, x=0.0)
    body(c, 38, lean=-4.0, tilt=0.0, turn=0.0, z=0.0, i="snap")
    plant_both(c, 33, w=0.0)
    plant_both(c, 37, w=1.0, off=(0, 0, 0))
    legs(c, 34)
    hop(c, 30, 0.0)
    hop(c, 33, 0.09, i="out")
    hop(c, 37, 0.0, i="in")
    arms(c, 36, raise_=20.0)
    # pats itself down, then the pose
    for k, f in enumerate((40, 43, 46)):
        side = "L" if k % 2 == 0 else "R"
        arm_to(c, side, f, (0.10, -0.31, 0.25), root=shoulder(0.06, 0.0, 0.03), curl=20.0)
        arm(c, side, f + 3, raise_=10.0)
    c.event("pat", 41)
    hands_on_hips(c, 50)
    hands_on_hips(c, 54)
    head(c, 50, down=-16.0, tilt=8.0)
    tail_mood(c, 40, "happy")
    tail_mood(c, 50, "proud")
    ears(c, 38, "up")
    ears(c, 50, "smug")
    lids(c, 38, shape=OPEN, up=0.2, brow=-4.0, i="const")
    smug(c, 50)
    fx(c, 38, blush=0.7)
    fx(c, 54, blush=0.4)
    mood(c, 12, mode=PUFFED, puff_=0.0, i="const")
    mood(c, 40, mode=PROUD, swish=0.5, i="const")
    c.event("impact", 0)
    c.event("dust_puff", 0)
    c.event("dust_puff_2", 17)
    follow(c, tail_gain=1.2, ear_gain=1.2, limb_gain=0.3)
    return c


def grabbed_cool():
    c = own_clip("grabbed_cool", 60, True, 1, "P S",
                 "Held and playing it cool: arms crossed, chin up, eyes half shut and turned away, 'I meant to be up "
                 "here'; the legs swinging idly, the tail hanging and swishing slowly side to side, one slow "
                 "unimpressed blink, a glance down, a smug look back at you")
    plant_both(c, 0, w=0.0)
    body(c, 0, z=-0.012, lean=-3.0, tilt=0.0)
    body(c, 30, z=-0.006, lean=-5.0, tilt=-2.0, i="smooth")
    body(c, 60, z=-0.012, lean=-3.0, tilt=0.0, i="smooth")
    squash(c, 0, 1.05)
    cross_arms(c, 0, snug=1.0)
    legs(c, 0, kick=6.0, out=4.0, foot_up=-20.0)
    osc(c, "leg_L", "rot", 0, 10.0, 30, layer="swing")
    osc(c, "leg_R", "rot", 0, 10.0, 30, phase=1.6, layer="swing")
    # nose in the air, turned away; a glance down; then a smug look back at you, and away again
    head(c, 0, down=-14.0, tilt=8.0, turn=-16.0)
    head(c, 22, down=-16.0, tilt=9.0, turn=-18.0, i="smooth")
    head(c, 34, down=-8.0, tilt=6.0, turn=-12.0, i="smooth")
    head(c, 44, down=-12.0, tilt=4.0, turn=-2.0, i="smooth")
    head(c, 52, down=-14.0, tilt=8.0, turn=-16.0, i="smooth")
    head(c, 60, down=-14.0, tilt=8.0, turn=-16.0, i="smooth")
    tail_mood(c, 0, "hang")
    tail_swish(c, 0, 60, amp=11.0, period=30, loop=True, axis=1)
    ears(c, 0, "smug")
    smug(c, 0, side_glance=-0.5)
    blink(c, 14, base=0.42, dur=10)
    gaze(c, 30, 0.05, -0.65, i="smooth")
    gaze(c, 36, 0.05, -0.65, i="smooth")
    gaze(c, 42, 0.25, 0.1, pupil=0.7, i="smooth")
    lids(c, 42, up=0.5, low=0.14, brow=-9.0, i="smooth")
    gaze(c, 50, 0.25, 0.1, pupil=0.7, i="smooth")
    gaze(c, 56, -0.5, 0.05, pupil=0.8, i="smooth")
    lids(c, 56, up=0.42, low=0.12, brow=-7.0, i="smooth")
    mouth(c, 42, shape=SMILE, open_=0.0, width=0.75, i="smooth")
    mouth(c, 56, shape=SMILE, open_=0.0, width=0.55, i="smooth")
    fx(c, 0, blush=0.25, glint=0.0, shine=0.0)
    mood(c, 0, mode=SWISH, swish=0.5, puff_=0.0)
    follow(c, tail_gain=0.5, ear_gain=0.5, limb_gain=0.0)
    return c


def _windmill(c, f, ph):
    """The flail at frame f, its phase ph (radians): both paws whirling in whole circles up beside the head, out
    of step (the shoulder riding round with them), the legs bicycling, the body jolting."""
    for side, d in (("L", 0.0), ("R", 2.4)):
        a = ph + d
        ca, sa = math.cos(a), math.sin(a)
        tgt = (0.36 + 0.10 * ca, -0.18 + 0.09 * ca, 0.52 + 0.13 * sa)
        arm_to(c, side, f, tgt, root=shoulder(0.03, 0.08 + 0.05 * sa, 0.0), bend=-10.0 + 25.0 * sa,
               curl=-30.0 + 30.0 * ca, i="smooth", clamp=True)
    for side, d in (("L", 0.0), ("R", math.pi)):
        a = 1.4 * ph + d
        leg(c, side, f, kick=44.0 * math.sin(a), out=12.0, lift=0.04 * max(0.0, math.cos(a)),
            foot_up=34.0 * math.cos(a), i="smooth")
    j = math.sin(1.5 * ph) + 0.5 * math.sin(3.7 * ph)
    body(c, f, tilt=7.0 * j, lean=4.0 * math.cos(2.0 * ph), i="smooth")
    head(c, f, tilt=-10.0 * j, down=-6.0 + 5.0 * math.sin(2.3 * ph), turn=7.0 * math.sin(1.1 * ph), i="smooth")


def grabbed_flail():
    c = own_clip("grabbed_flail", 36, True, 1, "P S",
                 "Carried fast: a burst of flailing, arms windmilling in whole circles out of step, legs bicycling, "
                 "the body jolting, ears flat, eyes huge, tail puffed and thrashing; then it snaps its arms across, "
                 "chin up, a cool face, holding it a beat with a tremble and one eye twitching (the tail still "
                 "thrashing gives it away); it cracks, and flails again")
    plant_both(c, 0, w=0.0)
    body(c, 0, z=-0.01)
    squash_track(c, [(0, 1.06, "ease"), (4, 1.1, "ease"), (8, 1.04, "ease"), (12, 1.1, "ease"), (16, 1.05, "ease"),
                     (20, 1.08, "ease"), (22, 1.0, "snap"), (30, 1.02, "ease"), (32, 1.1, "snap"), (36, 1.06, "ease")])
    # the flail 0..20 and 32..36, a circle every 8 frames, phased so frame 36 is frame 0
    for f in range(0, 21):
        _windmill(c, f, 2.0 * math.pi * f / 8.0)
    # it cracks: the arms burst up and out, and the windmill is back
    arms_up(c, 31, i="out", z=0.56, x=0.40)
    for f in (33, 34, 35, 36):
        _windmill(c, f, 2.0 * math.pi * (f - 36) / 8.0)
    # the cool beat, 22..30: arms snapped across, legs together, chin up and turned away
    cross_arms(c, 22, i="snap")
    cross_arms(c, 30)
    legs(c, 22, kick=4.0, out=4.0, foot_up=-20.0, i="snap")
    legs(c, 30, kick=4.0, out=4.0, foot_up=-20.0)
    body(c, 22, tilt=0.0, lean=-5.0, i="snap")
    body(c, 30, tilt=0.0, lean=-5.0)
    osc(c, "cog", "rot", 1, 1.0, 3, f0=23, f1=30, layer="tremble")
    c.k("cog", 0, rot=(0, 0, 0), layer="tremble")
    c.k("cog", 36, rot=(0, 0, 0), layer="tremble")
    head(c, 22, down=-20.0, tilt=8.0, turn=-18.0, i="snap")
    head(c, 30, down=-20.0, tilt=8.0, turn=-18.0)
    tail_mood(c, 0, "puffed")
    tail_swish(c, 0, 36, amp=20.0, period=6, loop=True)
    puff(c, 0, 1.0)
    puff(c, 20, 1.0)
    puff(c, 23, 0.55)
    puff(c, 30, 0.6)
    puff(c, 32, 1.0, i="snap")
    ears(c, 0, "flat")
    ears(c, 20, "flat")
    ears(c, 22, "smug", i="snap")
    ears(c, 30, "smug")
    ears(c, 32, "flat", i="snap")
    lids(c, 0, shape=WIDE, up=0.0, brow=8.0, i="const")
    lids(c, 22, shape=OPEN, up=0.42, low=0.12, brow=-7.0, i="const")
    lids(c, 26, side="L", up=0.0, i="snap")
    lids(c, 27, side="L", up=0.42, i="ease")
    lids(c, 28, side="L", up=0.05, i="snap")
    lids(c, 29, side="L", up=0.42, i="ease")
    lids(c, 32, shape=WIDE, up=0.0, brow=8.0, i="const")
    mouth(c, 0, shape=O, open_=1.0, width=0.3, i="const")
    mouth(c, 10, shape=WOBBLY, open_=0.6, width=0.6, i="const")
    mouth(c, 16, shape=O, open_=1.0, width=0.3, i="const")
    mouth(c, 22, shape=SMILE, open_=0.0, width=0.5, i="const")
    mouth(c, 28, shape=WOBBLY, open_=0.05, width=0.4, i="const")
    mouth(c, 32, shape=O, open_=1.0, width=0.3, i="const")
    gaze(c, 0, 0.0, 0.0, pupil=0.5, i="const")
    gaze(c, 22, -0.5, 0.05, pupil=0.85, i="const")
    gaze(c, 32, 0.0, 0.0, pupil=0.5, i="const")
    fx(c, 0, blush=0.4, glint=0.0, shine=0.0)
    fx(c, 22, blush=0.8)
    fx(c, 32, blush=0.5)
    mood(c, 0, mode=PUFFED, swish=0.0, puff_=1.0)
    return c


def sleep_curl():
    c = own_clip("sleep_curl", 90, False, 2, "B M",
                 "Stirs in its sleep: a twitch of the ear, it rolls a little onto its back with a paw stretched out "
                 "and kneading the air, a mumble, then curls up tighter and flicks its tail back over its nose "
                 "(starts and ends in sleep_loop's pose)")
    from tiggy_clips_core import _sleeping
    _sleeping(c, 0)
    c.k("cog", 0, scale=(1, 1, 1), loc=(0, 0, 0), layer="sq")
    ear_flick(c, "R", 6, amp=16.0)
    ear(c, "L", 0, layer="flick")
    T = dict(tilt=60.0, lean=-6.0)
    body(c, 24, z=floor_z(-6.0, 60.0), x=-0.06, **T)
    body(c, 52, z=floor_z(-6.0, 60.0), x=-0.06, **T)
    head(c, 24, down=-4.0, tilt=-24.0, turn=-4.0)
    head(c, 52, down=-4.0, tilt=-24.0, turn=-4.0)
    for f in (30, 38, 46):
        arm_to(c, "L", f, (0.32, -0.20, 0.52), root=shoulder(0.0, 0.06, 0.0), curl=20.0, clamp=True)
        arm_to(c, "L", f + 4, (0.30, -0.22, 0.48), root=shoulder(0.0, 0.06, 0.0), curl=60.0, clamp=True)
    legs(c, 26, out=10.0)
    tail_mood(c, 28, "happy")
    tail_mood(c, 54, "happy")
    mouth(c, 32, shape=CHEW, open_=0.2, i="const")
    mouth(c, 42, shape=O, open_=0.06, width=-0.3, i="const")
    mouth(c, 50, shape=SMILE, open_=0.0, width=0.4, i="const")
    mouth(c, 62, shape=O, open_=0.06, width=-0.3, i="const")
    _sleeping(c, 70)
    squash(c, 66, 0.96)
    squash(c, 72, 1.0)
    osc(c, "tail_05", "rot", 2, 16.0, 6, f0=74, f1=86, layer="flick")
    c.k("tail_05", 0, rot=(0, 0, 0), layer="flick")
    c.k("tail_05", 74, rot=(0, 0, 0), layer="flick")
    c.k("tail_05", 88, rot=(0, 0, 0), layer="flick")
    _sleeping(c, 90)
    fx(c, 0, blush=0.3)
    fx(c, 40, blush=0.5)
    fx(c, 90, blush=0.3)
    follow(c, tail_gain=0.6, ear_gain=0.6, limb_gain=0.0)
    return c


def ear_twitch():
    c = own_clip("ear_twitch", 16, False, 2, "B",
                 "An ear twitch, any time, awake or asleep: the right ear flicks back and out, the left answers")
    ear(c, "L", 0)
    ear(c, "R", 0)
    ear(c, "R", 2, back=14.0, out=24.0, twist=10.0, i="out")
    ear(c, "R", 5, back=-3.0, out=-5.0, twist=0.0)
    ear(c, "R", 9, back=0.0, out=0.0)
    ear(c, "L", 6, back=0.0, out=0.0)
    ear(c, "L", 8, back=10.0, out=18.0, twist=8.0, i="out")
    ear(c, "L", 11, back=-2.0, out=-4.0)
    ear(c, "L", 15, back=0.0, out=0.0, twist=0.0)
    ear(c, "R", 15, back=0.0, out=0.0, twist=0.0)
    whiskers(c, 0, up=0.0)
    whiskers(c, 3, up=6.0, i="snap")
    whiskers(c, 8, up=0.0)
    return c


def tail_chase():
    c = own_clip("tail_chase", 78, False, 2, "S B F",
                 "Spots its own tail: a stare, a wiggle, a pounce at it (pounce); round and round after it, faster, "
                 "two turns, the tail always just out of reach; it stops dizzy, spirals in its eyes, its "
                 "head going round, a wobble, a plonk onto its bottom (dust_puff); a shake of the head, and it sits "
                 "there smug as if it had won")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    # it sees it
    look(c, 2, -0.9, -0.2, turn=-30.0, tilt=-10.0)
    ears(c, 4, "perk")
    keen(c, 5, -0.9, -0.2)
    tail_mood(c, 5, "swish")
    tail_swish(c, 5, 16, amp=18.0, period=6)
    B = dict(lean=14.0, z=-0.06, turn=-30.0)
    body(c, 8, **B)
    body(c, 12, **B)
    osc(c, "cog", "rot", 1, 4.0, 2, f0=8, f1=12, layer="wiggle")
    c.k("cog", 0, rot=(0, 0, 0), layer="wiggle")
    c.k("cog", 13, rot=(0, 0, 0), layer="wiggle")
    # round and round, faster, the tail swung out ahead of its nose
    body(c, 15, lean=8.0, z=0.0, turn=-80.0, i="in")
    body(c, 27, lean=10.0, z=0.0, turn=-310.0, i="linear")
    body(c, 37, lean=12.0, z=0.0, turn=-570.0, i="linear")
    body(c, 44, lean=8.0, z=0.0, turn=-700.0, i="linear")
    body(c, 48, lean=4.0, z=0.0, turn=-720.0, i="out")
    head(c, 14, turn=-30.0, tilt=-10.0, down=10.0)
    head(c, 44, turn=-34.0, tilt=-12.0, down=12.0)
    chase = [(-0.16, 0.20, 0.15), (-0.27, 0.10, 0.15), (-0.29, -0.03, 0.17), (-0.22, -0.14, 0.20),
             (-0.10, -0.22, 0.24)]
    tail_to(c, 16, chase)
    tail_to(c, 44, chase)
    for f in range(16, 46, 4):
        c.plant("L", f, w=1.0, off=(0.0, 0.0, 0.0))
        c.plant("L", f + 2, w=1.0, off=(0.0, 0.0, 0.035))
        c.plant("R", f + 2, w=1.0, off=(0.0, 0.0, 0.0))
        c.plant("R", f + 4, w=1.0, off=(0.0, 0.0, 0.035))
    plant_both(c, 47, w=1.0, off=(0, 0, 0))
    for side in ("L", "R"):
        arm_to(c, side, 15, (0.16, -0.33, 0.36), root=shoulder(0.07, 0.03, 0.04), curl=-40.0, clamp=True)
        arm_to(c, side, 44, (0.16, -0.33, 0.36), root=shoulder(0.07, 0.03, 0.04), curl=-40.0, clamp=True)
    osc(c, "arm_L_01", "rot", 0, 18.0, 4, f0=16, f1=44, layer="bat")
    osc(c, "arm_R_01", "rot", 0, 18.0, 4, f0=16, f1=44, phase=3.14, layer="bat")
    c.k("arm_L_01", 0, rot=(0, 0, 0), layer="bat")
    c.k("arm_R_01", 0, rot=(0, 0, 0), layer="bat")
    # dizzy: spirals, the head going round, a wobble and a plonk
    lids(c, 46, shape=3, up=0.0, low=0.0, brow=4.0, i="const")
    mouth(c, 46, shape=WOBBLY, open_=0.2, width=0.3, i="const")
    for k, f in enumerate(range(46, 62, 4)):
        a = 10.0 - 1.2 * k
        head(c, f, tilt=a, down=6.0, turn=-a * 0.5, i="smooth", layer="woozy")
        head(c, f + 2, tilt=-a, down=-6.0, turn=a * 0.5, i="smooth", layer="woozy")
        body(c, f + 1, tilt=a * 0.6, i="smooth", layer="woozy")
        body(c, f + 3, tilt=-a * 0.6, i="smooth", layer="woozy")
    for b in ("crown", "cog"):
        c.k(b, 0, rot=(0, 0, 0), layer="woozy")
        c.k(b, 64, rot=(0, 0, 0), layer="woozy")
    arms(c, 48, raise_=40.0, fwd=10.0)
    arms(c, 54, raise_=20.0, fwd=20.0)
    # the plonk: down on its bottom
    sit(c, 56, lean=-6.0, turn=-720.0, i="in")
    sit(c, 68, lean=-4.0, turn=-720.0)
    # up again, pleased with itself
    body(c, 75, lean=-6.0, tilt=0.0, turn=-720.0, x=0.0, y=0.0, z=0.0, i="out")
    plant_both(c, 74, w=1.0, off=(0.0, 0.0, 0.0), i="out")
    for side in ("L", "R"):
        c.k("foot_" + side, 74, rot=(0.0, 0.0, 0.0), i="out")
    squash_track(c, [(0, 1.0, "ease"), (55, 1.02, "ease"), (57, 0.9, "snap"), (61, 1.0, "ease")])
    tail_mood(c, 50, "low")
    tail_mood(c, 60, "wrap")
    ears(c, 46, "droop")
    ears(c, 66, "smug")
    # a shake of the head, and it won
    osc(c, "crown", "rot", 2, 16.0, 4, f0=62, f1=70, env=decay(62, 8), layer="shake")
    c.k("crown", 0, rot=(0, 0, 0), layer="shake")
    lids(c, 62, shape=CLOSED, up=1.0, i="const")
    lids(c, 70, shape=OPEN, up=0.4, low=0.1, brow=-8.0, i="const")
    mouth(c, 62, shape=FLAT, open_=0.0, i="const")
    head(c, 70, turn=0.0, tilt=6.0, down=-12.0)
    head(c, 78, turn=0.0, tilt=6.0, down=-12.0)
    gaze(c, 70, 0.0, 0.0, pupil=0.85)
    hands_on_hips(c, 70)
    smug(c, 72, side_glance=0.2)
    tail_mood(c, 72, "proud")
    fx(c, 46, blush=0.6)
    fx(c, 72, blush=0.3, glint=0.3)
    fx(c, 78, glint=0.0)
    mood(c, 5, mode=LASH, swish=0.8)
    mood(c, 50, mode=RELAXED, swish=0.2, i="const")
    mood(c, 72, mode=PROUD, swish=0.4, i="const")
    c.event("pounce", 14)
    c.event("dust_puff", 57)
    follow(c, tail_gain=0.8, ear_gain=1.0, limb_gain=0.3)
    return c


LICK = (0.03, -0.34, 0.47)


def groom_paw():
    c = own_clip("groom_paw", 84, False, 2, "S B F",
                 "Grooming: licks its paw three times (lick), wipes it over its face and back over its ear, the ear "
                 "folding under it and springing up; again; then a satisfied look")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    sit(c, 0, lean=0.0)
    sit(c, 10, lean=-4.0)
    sit(c, 84, lean=-4.0)
    tail_mood(c, 12, "wrap")
    arm(c, "L", 0)
    arm_to(c, "L", 12, LICK, root=shoulder(0.09, 0.04, 0.06), curl=40.0)
    for f in (14, 20, 26):
        mouth(c, f, shape=OPEN_SMILE, open_=0.3, i="const")
        mouth(c, f + 3, shape=FLAT, open_=0.0, i="const")
        head(c, f, down=12.0, layer="lick")
        head(c, f + 3, down=2.0, layer="lick")
    head(c, 0, down=0.0, tilt=0.0, turn=0.0, layer="lick")
    for f0 in (32, 56):
        arm_to(c, "L", f0, (0.09, -0.36, 0.56), root=shoulder(0.07, 0.10, 0.03), curl=50.0, clamp=True)
        arm_to(c, "L", f0 + 6, (0.22, -0.30, 0.64), root=shoulder(0.04, 0.10, 0.02), curl=60.0, clamp=True)
        arm_to(c, "L", f0 + 12, (0.39, -0.14, 0.62), root=shoulder(0.02, 0.10, 0.02), curl=60.0, clamp=True)
        head(c, f0 + 4, tilt=14.0, down=8.0)
        head(c, f0 + 12, tilt=18.0, down=10.0)
        ear(c, "L", f0 + 6, back=0.0, out=0.0)
        ear(c, "L", f0 + 10, back=40.0, out=30.0, i="out")
        ear(c, "L", f0 + 14, back=-8.0, out=-6.0, i="snap")
        ear(c, "L", f0 + 18, back=0.0, out=0.0)
        lids(c, f0, up=1.0, shape=HAPPY, i="const")
        lids(c, f0 + 16, shape=OPEN, up=0.4, i="const")
        arm_to(c, "L", f0 + 18, LICK, root=shoulder(0.09, 0.04, 0.06), curl=40.0)
    head(c, 76, tilt=6.0, down=-8.0)
    arm(c, "L", 80)
    lids(c, 76, shape=OPEN, up=0.35, low=0.1, brow=-4.0, i="const")
    smug(c, 78)
    lids(c, 14, up=0.7, low=0.1)
    tail_mood(c, 78, "happy")
    c.event("lick", 14)
    follow(c, tail_gain=0.5, ear_gain=0.6, limb_gain=0.0)
    return c


def _pebble(c, f, world, B=None, i="ease"):
    """The pebble's centre at a world point, with the body in pose B (to_body)."""
    import tiggy_spec as S
    p = to_body(world, **(B or {}))
    c.k("pebble", f, loc=(p[0] - S.PEBBLE_REST[0], p[1] - S.PEBBLE_REST[1], p[2] - S.PEBBLE_REST[2]), i=i)


def knock_off():
    c = own_clip("knock_off", 120, False, 2, "S B F",
                 "The cat thing: it sets a little pebble by its feet, stares right at you, and without looking pushes "
                 "it toward the edge with one paw (tap), a pause, a nudge (tap), still staring; the last tap sends it "
                 "over (pebble_drop); a slow, satisfied blink")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    B0 = {}
    # brings it out from behind its back and sets it down at its left foot
    _pebble(c, 0, (0.0, 0.0, 0.30), B0)
    _pebble(c, 6, (0.02, 0.12, 0.30), B0, i="in")
    arm(c, "L", 0)
    arm_to(c, "L", 6, (0.38, 0.06, 0.24), root=shoulder(-0.03, 0.0, 0.0), curl=30.0, clamp=True)
    _pebble(c, 10, (0.25, 0.02, 0.22), B0)
    arm_to(c, "L", 10, (0.36, -0.08, 0.22), root=shoulder(0.0, 0.0, 0.0), curl=30.0, clamp=True)
    P = dict(tilt=18.0, lean=6.0, z=-0.06)
    body(c, 16, **P)
    _pebble(c, 16, (0.27, -0.16, 0.03), P)
    arm_to(c, "L", 16, (0.27, -0.17, 0.08), root=shoulder(0.04, -0.02, 0.0), curl=-30.0, body=P, clamp=True)
    arm(c, "L", 22, raise_=8.0)
    head(c, 10, down=14.0, turn=10.0)
    head(c, 16, down=10.0, turn=10.0, tilt=-18.0)
    gaze(c, 10, 0.5, -0.6)
    # the stare
    head(c, 22, down=-2.0, turn=0.0, tilt=-14.0)
    head(c, 96, down=-2.0, turn=0.0, tilt=-14.0)
    gaze(c, 22, 0.0, 0.05, pupil=1.2, i="snap")
    lids(c, 22, up=0.3, low=0.18, brow=-6.0)
    mouth(c, 22, shape=FLAT, open_=0.0, width=-0.1, i="const")
    ears(c, 22, "alert")
    tail_mood(c, 24, "swish")
    tail_swish(c, 26, 100, amp=10.0, period=20)
    # three pushes toward the edge, eyes on you the whole time; the pebble slides on past the paw
    xs = (0.27, 0.33, 0.40, 0.56)
    for k, f in enumerate((34, 56, 78)):
        x0, x1 = xs[k], xs[k + 1]
        kw = dict(root=shoulder(0.04, -0.02, 0.0), body=P, clamp=True)
        arm_to(c, "L", f - 6, (x0 - 0.05, -0.19, 0.09), curl=-40.0, **kw)
        arm_to(c, "L", f, (x0 - 0.035, -0.17, 0.06), curl=-50.0, i="in", **kw)
        arm_to(c, "L", f + 3, (min(x1, 0.40) - 0.04, -0.17, 0.07), curl=-50.0, i="out", **kw)
        arm_to(c, "L", f + 10, (min(x1, 0.40) - 0.06, -0.19, 0.09), curl=-40.0, **kw)
        _pebble(c, f, (x0, -0.16, 0.03), P)
        _pebble(c, f + 5, (x1, -0.16, 0.03), P, i="out")
        body(c, f, tilt=4.0, layer="push")
        body(c, f + 6, tilt=0.0, layer="push")
        c.event("tap" if k == 0 else "tap_%d" % (k + 1), f)
    body(c, 0, tilt=0.0, layer="push")
    body(c, 92, **P)
    body(c, 102, tilt=0.0, lean=0.0, z=0.0)
    _pebble(c, 90, (0.64, -0.16, -0.06), P, i="in")
    _pebble(c, 100, (0.70, -0.16, -0.40), P, i="in")
    _pebble(c, 101, (0.0, 0.0, 0.30), i="const")
    c.event("pebble_drop", 85)
    arm(c, "L", 96, raise_=0.0)
    for f in (36, 58, 80):
        lids(c, f, up=0.32, low=0.18, brow=-6.0)
    ear_flick(c, "R", 64, amp=14.0)
    # the slow, satisfied blink
    lids(c, 96, up=0.3, low=0.18)
    lids(c, 104, up=1.0, shape=OPEN)
    lids(c, 105, up=1.0, shape=HAPPY, i="const")
    lids(c, 112, up=0.4, low=0.1, shape=OPEN, brow=-8.0, i="const")
    mouth(c, 104, shape=SMILE, width=0.8, i="const")
    tail_mood(c, 108, "proud")
    smug(c, 114, side_glance=0.0)
    fx(c, 100, blush=0.2, shine=0.0)
    fx(c, 40, shine=0.4)
    mood(c, 24, mode=SWISH, swish=0.4)
    mood(c, 104, mode=PROUD, swish=0.5)
    follow(c, tail_gain=0.6, ear_gain=0.8, limb_gain=0.0)
    # the Balance slot's length: the set-down and the stare quicker, the pushes kept at their pace
    return retime(c, 90, [(0, 0), (22, 14), (100, 76), (120, 90)])


def flex():
    c = own_clip("flex", 60, False, 2, "S B F",
                 "Shows off its muscles: a double biceps, chest out, paws curled, three pumps, a wink, a glint over its "
                 "fur and a sparkle, the tail curled proud")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    body(c, 6, z=-0.02, lean=4.0)
    squash_track(c, [(0, 1.0, "ease"), (6, 0.94, "ease"), (12, 1.06, "snap"), (52, 1.04, "ease"), (60, 1.0, "ease")])
    arms(c, 7, raise_=55.0, fwd=15.0, hand=10.0)
    flex_pose(c, 12, k=1.0)
    for f in (20, 30, 40):
        flex_pose(c, f - 4, k=0.7)
        flex_pose(c, f, k=1.0, i="snap")
        squash(c, f - 4, 1.03)
        squash(c, f, 1.07, i="snap")
    flex_pose(c, 50)
    arms(c, 58, raise_=0.0)
    body(c, 60, lean=0.0)
    head(c, 12, down=-12.0, tilt=10.0)
    head(c, 50, down=-12.0, tilt=-6.0)
    head(c, 60, down=0.0, tilt=0.0)
    tail_mood(c, 12, "proud")
    tail_mood(c, 60, "happy")
    ears(c, 12, "perk")
    ears(c, 50, "smug")
    lids(c, 12, shape=OPEN, up=0.2, brow=-10.0, i="const")
    lids(c, 42, side="L", shape=HAPPY, up=0.0, i="const")
    lids(c, 50, side="L", shape=OPEN, up=0.2, i="const")
    mouth(c, 12, shape=OPEN_SMILE, open_=0.4, width=0.6, i="const")
    mouth(c, 42, shape=SMILE, open_=0.0, width=0.9, i="const")
    fx(c, 12, glint=1.0, i="linear")
    fx(c, 30, glint=1.99, i="linear")
    fx(c, 31, glint=0.4, i="const")
    fx(c, 60, glint=0.0)
    mood(c, 12, mode=PROUD, swish=0.4)
    c.event("sparkle", 42)
    follow(c, tail_gain=0.8, ear_gain=0.8, limb_gain=0.0)
    return c


def stretch_cat():
    c = own_clip("stretch_cat", 75, False, 2, "S B F",
                 "A proper cat stretch, turned three quarters so it reads: front-low, its paws walked far out ahead, "
                 "chest to the floor, rear and tail up, toes spread, a squeaky yawn; then the back stretch, leaning "
                 "back with one hind leg stretched out behind; round to you again and a shake from ears to tail")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    T = 55.0
    import math as _m
    ca, sa = _m.cos(_m.radians(T)), _m.sin(_m.radians(T))

    def ahead(x, y, z):
        """A point (x, y) from its feet in its own frame, turned with it, as arm_to's left-side world point."""
        return (x * ca - y * sa, x * sa + y * ca, z)

    def ahead_r(x, y, z):
        w = ahead(-x, y, z)
        return (-w[0], w[1], w[2])

    # turned and down: the front-low
    body(c, 6, turn=T, i="out")
    F = dict(lean=42.0, z=-0.09, y=-0.03, turn=T)
    F2 = dict(lean=48.0, z=-0.10, y=-0.04, turn=T)
    body(c, 14, **F)
    body(c, 30, **F2)
    for side in ("L", "R"):
        c.plant(side, 6, w=1.0, off=foot_at_turn(side, T))
    for f, reach, B in ((14, 0.34, F), (22, 0.42, F2), (32, 0.44, F2)):
        arm_to(c, "L", f, ahead(0.12, -reach, 0.05), root=shoulder(0.09, -0.02, 0.0), curl=-40.0, bend=-20.0,
               body=B, clamp=True)
        arm_to(c, "R", f, ahead_r(0.12, -reach, 0.05), root=shoulder(0.09, -0.02, 0.0), curl=-40.0, bend=-20.0,
               body=B, clamp=True)
    head(c, 14, down=-30.0, turn=-20.0)
    head(c, 30, down=-36.0, turn=-24.0)
    tail(c, 14, up=60.0, swing=20.0, curl=6.0, tip=10.0)
    tail(c, 30, up=70.0, swing=15.0, curl=4.0, tip=-10.0)
    osc(c, "tail_05", "rot", 2, 12.0, 4, f0=18, f1=30, layer="quiver")
    c.k("tail_05", 0, rot=(0, 0, 0), layer="quiver")
    c.k("tail_05", 32, rot=(0, 0, 0), layer="quiver")
    mouth(c, 16, shape=ROAR, open_=0.5, i="ease")
    mouth(c, 22, shape=ROAR, open_=0.9, i="ease")
    mouth(c, 29, shape=SMILE, open_=0.0, i="const")
    lids(c, 14, up=1.0, shape=CLOSED, i="const")
    lids(c, 30, shape=HAPPY, up=0.0, i="const")
    ears(c, 14, "back", k=0.7)
    ears(c, 30, "up")
    c.event("squeak", 22)
    # the back stretch: up, leaning back, a hind leg out behind
    body(c, 40, lean=-16.0, z=0.0, y=0.0, turn=T)
    body(c, 52, lean=-14.0, z=0.0, y=0.0, turn=T)
    c.plant("R", 36, w=1.0, off=foot_at_turn("R", T))
    c.plant("R", 39, w=0.0)
    c.plant("R", 52, w=0.0)
    c.plant("R", 56, w=1.0, off=foot_at_turn("R", T))
    leg(c, "R", 0)
    leg(c, "R", 38)
    leg(c, "R", 42, kick=-60.0, out=6.0, lift=0.03, foot_up=34.0)
    leg(c, "R", 52, kick=-64.0, out=6.0, lift=0.03, foot_up=38.0)
    leg(c, "R", 56)
    for side in ("L", "R"):
        arm_to(c, side, 40, (0.20, -0.34, 0.42), root=shoulder(0.08, 0.04, 0.0), curl=-30.0, clamp=True)
    arms(c, 56, raise_=0.0)
    head(c, 40, down=-18.0, turn=-30.0)
    head(c, 52, down=-14.0, turn=-30.0)
    tail_mood(c, 42, "proud")
    lids(c, 40, shape=HAPPY, up=0.0, i="const")
    lids(c, 56, shape=OPEN, up=0.25, i="const")
    # round to you, and a shake
    body(c, 60, lean=0.0, turn=0.0, z=0.0)
    for side in ("L", "R"):
        c.plant(side, 60, w=1.0, off=(0, 0, 0))
    head(c, 60, down=0.0, turn=0.0)
    osc(c, "cog", "rot", 2, 10.0, 4, f0=62, f1=72, env=decay(62, 10), layer="shake")
    osc(c, "crown", "rot", 2, 16.0, 4, f0=61, f1=71, env=decay(61, 10), layer="shake")
    for b_ in ("cog", "crown"):
        c.k(b_, 0, rot=(0, 0, 0), layer="shake")
    lids(c, 61, shape=CLOSED, up=1.0, i="const")
    lids(c, 70, shape=OPEN, up=0.3, low=0.1, brow=-6.0, i="const")
    tail_mood(c, 66, "happy")
    smug(c, 71)
    follow(c, tail_gain=1.0, ear_gain=1.2, limb_gain=0.3)
    return c


def yawn_big():
    c = own_clip("yawn_big", 60, False, 2, "S B M",
                 "The biggest yawn: the head thrown back, the mouth wide open with its fangs and curled tongue, ears "
                 "flat, eyes squeezed; it ends in a squeak and a lip smack, eyes heavy")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    squash_track(c, [(0, 1.0, "ease"), (8, 0.96, "ease"), (24, 1.1, "ease"), (38, 1.08, "ease"), (44, 0.97, "ease"),
                     (52, 1.0, "ease")])
    body(c, 8, lean=4.0, z=-0.01)
    body(c, 24, lean=-12.0, z=0.0)
    body(c, 38, lean=-10.0)
    body(c, 46, lean=2.0)
    body(c, 60, lean=0.0)
    head(c, 8, down=10.0)
    head(c, 24, down=-32.0)
    head(c, 38, down=-28.0)
    head(c, 44, down=6.0, i="snap")
    head(c, 60, down=0.0)
    arms(c, 10, raise_=-10.0, hand=-10.0)
    arms(c, 24, raise_=30.0, fwd=10.0, hand=20.0)
    arms(c, 40, raise_=26.0, hand=10.0)
    arms(c, 50, raise_=0.0)
    ears(c, 10, "up")
    ears(c, 20, "flat")
    ears(c, 40, "flat")
    ears(c, 48, "droop", k=0.5)
    tail_mood(c, 22, "puffed")
    tail_mood(c, 44, "low")
    whiskers(c, 24, up=16.0)
    whiskers(c, 44, up=0.0)
    lids(c, 10, up=0.5)
    lids(c, 18, up=1.0, shape=CLOSED, brow=8.0, i="const")
    lids(c, 44, up=0.65, shape=OPEN, brow=0.0, i="const")
    lids(c, 60, up=0.5, low=0.1)
    mouth(c, 12, shape=ROAR, open_=0.3, i="const")
    mouth(c, 24, open_=1.0)
    mouth(c, 38, open_=1.0)
    mouth(c, 42, shape=O, open_=0.15, i="const")
    mouth(c, 46, shape=CHEW, open_=0.2, i="const")
    mouth(c, 52, shape=SMILE, open_=0.0, width=0.1, i="const")
    c.event("squeak", 42)
    follow(c, tail_gain=0.8, ear_gain=1.0, limb_gain=0.3)
    return c


def fall_brace():
    c = own_clip("fall_brace", 8, False, 1, "S",
                 "The floor rushing up: paws reaching down and out, legs stretched for it, the tail up for balance, "
                 "ears back, eyes fixed on the landing spot (holds its last frame)", hold_last=True)
    rest_face(c)
    plant_both(c, 0, w=0.0)
    tail_mood(c, 0, "rest")
    for side in ("L", "R"):
        arm_to(c, side, 5, (0.30, -0.22, 0.12), root=shoulder(0.06, -0.02, 0.0), curl=-50.0, bend=-20.0)
        arm_to(c, side, 7, (0.30, -0.22, 0.11), root=shoulder(0.06, -0.02, 0.0), curl=-50.0, bend=-20.0)
    legs(c, 5, kick=10.0, out=10.0, lift=-0.02, foot_up=10.0)
    legs(c, 7, kick=10.0, out=10.0, lift=-0.02, foot_up=10.0)
    body(c, 5, lean=12.0)
    body(c, 7, lean=12.0)
    squash(c, 0, 1.0)
    squash(c, 5, 1.06)
    squash(c, 7, 1.06)
    head(c, 5, down=10.0)
    head(c, 7, down=10.0)
    tail_mood(c, 5, "proud")
    tail_mood(c, 7, "proud")
    ears(c, 5, "back")
    ears(c, 7, "back")
    lids(c, 3, up=0.2, low=0.15, brow=-12.0)
    lids(c, 7, up=0.2, low=0.15, brow=-12.0)
    gaze(c, 3, 0.0, -0.8)
    gaze(c, 7, 0.0, -0.8)
    mouth(c, 3, shape=FLAT, width=-0.3, i="const")
    mood(c, 3, mode=PROUD, swish=0.0, i="const")
    return c


def wake_up():
    c = own_clip("wake_up", 84, False, 1, "S B F",
                 "Wakes from sleep_loop's pose: an ear twitches, one eye opens, the head comes up, a yawn with its "
                 "fangs; it rolls up to sit and stretches, arms high, the head thrown back, eyes squeezed shut, "
                 "trembling at the top with its tail up straight; lets go with a shiver, hops to its feet and gives "
                 "you a look as if it had been awake the whole time")
    from tiggy_clips_core import _sleeping
    _sleeping(c, 0)
    c.k("cog", 0, scale=(1, 1, 1), loc=(0, 0, 0), layer="sq")
    c.k("crown", 0, rot=(0, 0, 0), layer="look")
    c.k("tail_01", 0, scale=(1, 1, 1), layer="puff")
    ear_flick(c, "R", 3, amp=18.0)
    ear(c, "L", 0, layer="flick")
    lids(c, 10, side="R", up=1.0, shape=CLOSED, i="const")
    lids(c, 11, side="R", up=0.5, shape=OPEN, i="const")
    lids(c, 16, side="L", up=0.6, shape=OPEN, i="const")
    head(c, 14, down=-6.0, tilt=-20.0)
    # the yawn, lying down
    mouth(c, 18, shape=ROAR, open_=0.3, i="const")
    mouth(c, 24, open_=1.0)
    mouth(c, 30, open_=0.9)
    mouth(c, 33, shape=CHEW, open_=0.2, i="const")
    mouth(c, 37, shape=SMILE, open_=0.0, width=0.1, i="const")
    lids(c, 20, up=1.0, shape=CLOSED, i="const")
    lids(c, 33, up=0.5, shape=OPEN, i="const")
    ears(c, 20, "flat", k=0.5)
    # rolls up to sit
    sit(c, 40, lean=-6.0)
    tail_mood(c, 40, "wrap")
    head(c, 40, down=-10.0, tilt=0.0, turn=0.0)
    ears(c, 40, "up")
    lids(c, 40, up=0.45, shape=OPEN, i="const")
    # the stretch: tall, arms high, head back, eyes squeezed, a tremble at the top
    squash_track(c, [(40, 1.0, "ease"), (44, 0.96, "ease"), (50, 1.12, "out"), (57, 1.13, "ease"),
                     (60, 0.92, "snap"), (63, 1.0, "ease")], layer="sq")
    sit(c, 50, lean=-14.0)
    sit(c, 57, lean=-15.0)
    arms_up(c, 44, curl=10.0, z=0.46)
    arms_up(c, 50, curl=-30.0, bend=20.0, z=0.60, x=0.40)
    arms_up(c, 57, curl=-34.0, bend=24.0, z=0.61, x=0.40)
    arms(c, 61, raise_=10.0, fwd=10.0, hand=-10.0, i="out")
    head(c, 50, down=-26.0, tilt=4.0, i="out")
    head(c, 57, down=-27.0, tilt=-4.0)
    head(c, 61, down=-6.0, tilt=0.0, i="out")
    osc(c, "cog", "rot", 1, 1.4, 3, f0=51, f1=57, layer="tremble")
    c.k("cog", 40, rot=(0, 0, 0), layer="tremble")
    c.k("cog", 61, rot=(0, 0, 0), layer="tremble")
    lids(c, 46, up=1.0, shape=CLOSED, i="const")
    lids(c, 61, up=0.4, shape=OPEN, i="const")
    mouth(c, 47, shape=O, open_=0.35, i="const")
    mouth(c, 60, shape=SMILE, open_=0.0, width=0.3, i="const")
    ears(c, 47, "back")
    ears(c, 60, "up", i="snap")
    tail_mood(c, 47, "puffed")
    tail_mood(c, 61, "rest", i="out")
    osc(c, "tail_05", "rot", 0, 10.0, 3, f0=51, f1=57, layer="quiver")
    c.k("tail_05", 40, rot=(0, 0, 0), layer="quiver")
    c.k("tail_05", 61, rot=(0, 0, 0), layer="quiver")
    c.event("squeak", 52)
    # up on its feet
    body(c, 68, lean=4.0, tilt=0.0, z=-0.02, x=0.0)
    body(c, 72, lean=-6.0, z=0.0)
    plant_both(c, 64, w=1.0, off=(0.02, -0.075, 0.004))
    plant_both(c, 70, w=1.0, off=(0.0, 0.0, 0.0))
    for side in ("L", "R"):
        c.k("foot_" + side, 64, rot=(-35.0, 0.0, 0.0))
        c.k("foot_" + side, 70, rot=(0.0, 0.0, 0.0))
    hands_on_hips(c, 75)
    tail_mood(c, 70, "happy")
    tail_mood(c, 82, "proud")
    head(c, 75, down=-14.0, tilt=6.0)
    smug(c, 75)
    ears(c, 75, "smug")
    fx(c, 40, blush=0.3)
    mood(c, 40, mode=WRAPPED, i="const")
    mood(c, 70, mode=PROUD, swish=0.5, i="const")
    follow(c, tail_gain=0.8, ear_gain=1.0, limb_gain=0.3)
    return c


OWN = [stalk_crouch, butt_wiggle, pounce, pounce_catch, strut, prowl, tiny_roar, land_cat, land_overdo, grabbed_cool,
       grabbed_flail, sleep_curl, ear_twitch, tail_chase, groom_paw, knock_off, flex, stretch_cat, yawn_big,
       fall_brace, wake_up]

