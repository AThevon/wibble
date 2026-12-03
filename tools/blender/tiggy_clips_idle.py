"""Tiggy's idle scenes: what it does with itself at rest, now and then among its fidgets (docs/tiggy.md, "Its idle
scenes"). Each is a tiny story played once in place, from its rest (idle_breathe's pose) back to it, so the mixer's
crossfade never pops: a snub, a stink, a spook, a cosy knead, a fly, a doze and a tail with a mind of its own."""

from tiggy_clips import (CHEW, CLOSED, FLAT, HAPPY, LASH, LOW, O, OPEN, OPEN_SMILE, POUT, PROUD, PUFFED, RELAXED,
                         ROAR, SMILE, SWISH, WIDE, WOBBLY, WRAPPED, arm, arm_to, body, cross_arms, decay, ear,
                         ear_flick, ears, follow, foot_at_turn, fx, gaze, hands_on_hips, head, hop, leg, lids, look,
                         mood, mouth, osc, own_clip, plant_both, puff, rest_face, shoulder, smug, squash,
                         squash_track, tail_mood, tail_swish, tail_to, whiskers)


def settle(c, f, i="ease"):
    """idle_breathe's pose (its frame 0): every scene starts here and comes back here."""
    plant_both(c, f, w=1.0, off=(0.0, 0.0, 0.0), i=i)
    body(c, f, tilt=-2.5, lean=-2.0, turn=0.0, x=0.004, y=0.0, z=0.0, i=i)
    head(c, f, down=-5.0, tilt=4.0, turn=2.0, i=i)
    arm(c, "L", f, raise_=6.0, fwd=4.0, hand=6.0, i=i)
    arm(c, "R", f, raise_=3.0, fwd=8.0, hand=4.0, i=i)
    tail_mood(c, f, "happy", i=i)
    ears(c, f, "up", i=i)
    whiskers(c, f, up=0.0, fwd=0.0, i=i)
    lids(c, f, up=0.10, low=0.0, shape=OPEN, brow=-2.0, i=i)
    mouth(c, f, shape=SMILE, open_=0.0, width=0.3, i=i)
    gaze(c, f, 0.05, 0.02, pupil=1.0, i=i)
    fx(c, f, blush=0.2, glint=0.0, shine=0.0, i=i)
    mood(c, f, mode=RELAXED, swish=0.4, puff_=0.0, i=i)


def begin(c):
    rest_face(c)
    settle(c, 0)
    squash(c, 0, 1.0)


def zero(c, f, *layers_bones):
    """Side layers back to nothing at frame f (pairs of (bone, layer))."""
    for bone, layer in layers_bones:
        c.k(bone, f, rot=(0, 0, 0), layer=layer)


# ================================================================ the snub
def snub_turn():
    c = own_clip("snub_turn", 120, False, 2, "S B F",
                 "The snub: a long flat stare at you, a slow judging blink, then hmph: chin up, head turned sharply "
                 "away, eyes shut, arms crossed, the tail lashing once; one eye cracks open and slides back to see if "
                 "you are still watching; caught, it snaps shut and turns further away, hmph again; then it cannot "
                 "keep it up: a sly grin back at you, and it lets it go")
    begin(c)
    # it notices you: the head squares up, a flat, unimpressed stare
    head(c, 8, down=-3.0, tilt=0.0, turn=0.0)
    gaze(c, 6, 0.0, 0.02, pupil=0.95, i="snap")
    lids(c, 8, up=0.25, low=0.1, brow=-6.0)
    head(c, 22, down=-9.0, tilt=5.0, turn=0.0)          # looking down its nose
    lids(c, 22, up=0.45, low=0.22, brow=-11.0)
    mouth(c, 18, shape=FLAT, open_=0.0, width=-0.2)
    ears(c, 18, "alert", k=0.5)
    tail_mood(c, 16, "swish")
    tail_swish(c, 14, 46, amp=7.0, period=32)
    # the slow judging blink
    lids(c, 30, up=0.48, low=0.22, brow=-11.0)
    lids(c, 37, up=1.0, low=0.22, brow=-12.0, i="in")
    lids(c, 42, up=1.0, low=0.22, brow=-12.0)
    lids(c, 47, up=0.5, low=0.22, brow=-10.0)
    # a breath in (anticipation): the head dips, the arms lift off the body
    head(c, 50, down=-2.0, tilt=3.0, turn=6.0, i="in")
    arm(c, "L", 49, raise_=16.0, fwd=10.0)
    arm(c, "R", 49, raise_=14.0, fwd=12.0)
    squash_track(c, [(0, 1.0, "ease"), (46, 1.0, "ease"), (50, 0.95, "in"), (54, 1.06, "snap"), (62, 1.0, "ease"),
                     (82, 1.0, "ease"), (84, 0.96, "in"), (87, 1.05, "snap"), (95, 1.0, "ease")])
    # hmph: chin up, turned away, eyes shut, arms crossed
    head(c, 54, down=-24.0, tilt=-9.0, turn=-32.0, i="snap")
    head(c, 60, down=-21.0, tilt=-8.0, turn=-28.0)
    body(c, 54, tilt=-3.0, lean=-6.0, turn=-10.0, x=0.0, i="snap")
    body(c, 82, tilt=-3.0, lean=-6.0, turn=-10.0, x=0.0)
    cross_arms(c, 55, i="snap")
    cross_arms(c, 100)
    lids(c, 52, up=1.0, low=0.0, shape=CLOSED, brow=-8.0, i="const")
    mouth(c, 52, shape=POUT, open_=0.0, width=0.3, i="const")
    ears(c, 54, "back", k=0.45, i="snap")
    tail_mood(c, 53, "proud", i="snap")
    tail_mood(c, 66, "swish")
    mood(c, 52, mode=LASH, swish=0.7, i="const")
    fx(c, 54, blush=0.15)
    # one eye cracks open and slides back to you...
    lids(c, 70, up=1.0, low=0.0, shape=CLOSED, side="L", i="const")
    lids(c, 71, up=0.75, low=0.15, shape=OPEN, brow=-6.0, side="L", i="const")
    lids(c, 74, up=0.55, low=0.2, shape=OPEN, brow=-6.0, side="L")
    gaze(c, 70, -0.3, 0.0)
    gaze(c, 76, 0.9, -0.05, pupil=0.9)
    gaze(c, 82, 0.9, -0.05, pupil=0.9)
    # ... caught: it snaps shut and turns further away, hmph again
    lids(c, 83, up=1.0, low=0.0, shape=CLOSED, brow=-10.0, side="L", i="const")
    gaze(c, 84, 0.0, 0.0, i="snap")
    head(c, 83, down=-21.0, tilt=-8.0, turn=-28.0)
    head(c, 87, down=-28.0, tilt=-11.0, turn=-38.0, i="snap")
    head(c, 93, down=-26.0, tilt=-10.0, turn=-36.0)
    body(c, 87, tilt=-4.0, lean=-8.0, turn=-14.0, x=0.0, i="snap")
    body(c, 98, tilt=-4.0, lean=-8.0, turn=-14.0, x=0.0)
    ear_flick(c, "L", 85, amp=18.0)
    tail_mood(c, 86, "proud", i="snap")
    tail_mood(c, 96, "swish")
    # it cracks: a sly grin back at you
    head(c, 100, down=-26.0, tilt=-10.0, turn=-36.0)
    head(c, 106, down=-10.0, tilt=6.0, turn=-12.0)
    lids(c, 101, up=0.45, low=0.12, shape=OPEN, brow=-8.0, i="const")
    gaze(c, 101, 0.75, 0.05, pupil=0.85, i="snap")
    mouth(c, 101, shape=SMILE, open_=0.0, width=0.85, i="const")
    fx(c, 102, blush=0.45)
    ears(c, 102, "smug")
    tail_mood(c, 104, "happy")
    mood(c, 100, mode=PROUD, swish=0.5, i="const")
    smug(c, 110, side_glance=0.3)
    settle(c, 116)
    settle(c, 120)
    follow(c, tail_gain=0.9, ear_gain=0.9, limb_gain=0.3)
    return c


# ================================================================ the stink
def sniff_stink():
    c = own_clip("sniff_stink", 126, False, 2, "S B F",
                 "Something in the air: the whiskers twitch, sniff sniff, nose up; it follows the smell to its own "
                 "paw, sniffs it... and pulls the stink face, mouth hanging open, eyes squinting, ears back, the paw "
                 "held out at arm's length, frozen; then its eyes slide to you, suspicious: was that you? It fans "
                 "the air under its nose, chin up, and gets over it")
    begin(c)
    # something in the air: nose up, sniff sniff
    head(c, 10, down=-14.0, tilt=0.0, turn=0.0)
    lids(c, 8, up=0.4, low=0.1, brow=-2.0)
    gaze(c, 8, 0.0, 0.25, pupil=1.1)
    ears(c, 8, "perk")
    for k, f in enumerate((10, 14, 17, 22)):
        head(c, f, down=-4.0, layer="sniff", i="snap")
        head(c, f + 2, down=0.0, layer="sniff")
        whiskers(c, f, up=7.0, fwd=8.0, i="snap")
        whiskers(c, f + 2, up=0.0, fwd=2.0)
    head(c, 0, down=0.0, layer="sniff")
    # it follows the smell down to its own paw
    head(c, 30, down=14.0, tilt=-6.0, turn=10.0)
    gaze(c, 28, 0.35, -0.6, pupil=1.15)
    arm(c, "L", 22, raise_=6.0, fwd=4.0, hand=6.0)
    arm_to(c, "L", 32, (0.07, -0.37, 0.43), root=shoulder(0.09, 0.05, 0.06), curl=20.0, bend=-10.0)
    for f in (33, 37, 40):
        head(c, f, down=4.0, layer="sniff", i="snap")
        head(c, f + 2, down=0.0, layer="sniff")
        whiskers(c, f, up=8.0, fwd=10.0, i="snap")
        whiskers(c, f + 2, up=0.0, fwd=3.0)
    lids(c, 32, up=0.3, low=0.15, brow=0.0)
    # the hit: the stink face, held
    head(c, 44, down=-16.0, tilt=13.0, turn=-8.0, i="snap")
    head(c, 64, down=-14.0, tilt=12.0, turn=-8.0)
    body(c, 44, lean=-9.0, tilt=-3.0, i="snap")
    body(c, 66, lean=-8.0, tilt=-3.0)
    squash_track(c, [(0, 1.0, "ease"), (42, 1.0, "ease"), (44, 0.95, "snap"), (49, 1.02, "ease"), (54, 1.0, "ease")])
    arm_to(c, "L", 45, (0.33, -0.27, 0.42), root=shoulder(0.04, 0.05, 0.0), curl=10.0, bend=20.0, i="snap",
           clamp=True)
    arm_to(c, "L", 64, (0.35, -0.26, 0.41), root=shoulder(0.04, 0.05, 0.0), curl=10.0, bend=20.0, clamp=True)
    mouth(c, 43, shape=ROAR, open_=0.8, width=0.1, i="const")
    mouth(c, 66, shape=ROAR, open_=0.7, width=0.1)
    lids(c, 43, up=1.0, low=0.0, shape=CLOSED, brow=-12.0, side="L", i="const")
    lids(c, 43, up=0.5, low=0.38, shape=OPEN, brow=-15.0, side="R", i="const")
    gaze(c, 43, -0.35, 0.1, pupil=0.7, i="snap")
    ears(c, 44, "back", k=0.9, i="snap")
    whiskers(c, 44, up=-9.0, fwd=-6.0, i="snap")
    puff(c, 43, 0.0)
    puff(c, 45, 0.35, i="snap")
    puff(c, 66, 0.0)
    tail_mood(c, 44, "puffed", i="snap")
    tail_mood(c, 66, "level")
    mood(c, 44, mode=PUFFED, puff_=0.35, i="const")
    mood(c, 66, mode=SWISH, puff_=0.0, swish=0.6, i="const")
    osc(c, "crown", "rot", 1, 1.4, 4, f0=48, f1=64, env=decay(48, 18), layer="shudder")
    zero(c, 0, ("crown", "shudder"))
    # was that you? its eyes slide to you, the paw points
    head(c, 72, down=6.0, tilt=0.0, turn=4.0)
    gaze(c, 68, 0.0, 0.05, pupil=0.9)
    lids(c, 67, up=0.4, low=0.28, shape=OPEN, brow=-13.0, i="const")
    lids(c, 74, up=0.55, low=0.3, brow=-14.0, side="L")
    mouth(c, 67, shape=FLAT, open_=0.0, width=-0.45, i="const")
    ears(c, 70, "flat", k=0.5)
    arm_to(c, "L", 74, (0.22, -0.40, 0.44), root=shoulder(0.09, 0.08, 0.02), curl=-30.0, bend=-20.0, clamp=True)
    arm_to(c, "L", 86, (0.22, -0.40, 0.44), root=shoulder(0.09, 0.08, 0.02), curl=-30.0, bend=-20.0, clamp=True)
    body(c, 74, lean=4.0, tilt=0.0)
    body(c, 86, lean=4.0, tilt=0.0)
    # it fans the air under its nose, chin up, prim
    arm(c, "L", 94, raise_=6.0, fwd=4.0, hand=6.0)
    W = (0.06, -0.38, 0.47)
    kw = dict(root=shoulder(0.09, 0.05, 0.06), curl=-10.0, clamp=True)
    arm(c, "R", 86, raise_=3.0, fwd=8.0, hand=4.0)
    for k, f in enumerate((91, 95, 99, 103)):
        dx = 0.05 if k % 2 == 0 else -0.04
        arm_to(c, "R", f, (W[0] + dx, W[1], W[2]), bend=-25.0 if k % 2 == 0 else 25.0, **kw)
    head(c, 90, down=-14.0, tilt=-6.0, turn=-22.0)
    head(c, 104, down=-14.0, tilt=-6.0, turn=-22.0)
    body(c, 92, lean=-4.0, tilt=0.0)
    lids(c, 90, up=1.0, low=0.0, shape=CLOSED, brow=-6.0, i="const")
    mouth(c, 90, shape=POUT, open_=0.0, width=0.2, i="const")
    ears(c, 90, "smug")
    tail_mood(c, 92, "swish")
    # over it
    lids(c, 106, up=0.4, low=0.1, shape=OPEN, brow=-6.0, i="const")
    gaze(c, 106, 0.3, 0.05, pupil=0.85)
    mouth(c, 106, shape=SMILE, open_=0.0, width=0.5, i="const")
    mood(c, 104, mode=RELAXED, swish=0.4, i="const")
    settle(c, 118)
    settle(c, 126)
    follow(c, tail_gain=0.8, ear_gain=1.0, limb_gain=0.2)
    return c


# ================================================================ the spook
def _side_plants(c, f, turn, dx, w=1.0, i="ease"):
    for side in ("L", "R"):
        t = foot_at_turn(side, turn)
        c.plant(side, f, w=w, off=(t[0] + dx, t[1], t[2]), i=i)


def crab_hop():
    c = own_clip("crab_hop", 108, False, 2, "S B F",
                 "Spooked by nothing: it freezes, eyes locked on a spot on the floor, then BOING, the Halloween cat: "
                 "arched up on tiptoe, fur and tail puffed, ears flat, a hiss, it bounces sideways away from it on "
                 "stiff legs, twice; a glare; a bold hop back at it, a stamp (dust_puff)... nothing there. It "
                 "deflates, smooths its fluffed-up bib with a paw, and looks at you as if nothing happened")
    begin(c)
    T = -28.0   # turned toward the thing (screen left), so its side shows
    # the freeze: something on the floor at screen left
    gaze(c, 6, -0.75, -0.55, pupil=1.5, i="snap")
    head(c, 9, down=12.0, tilt=0.0, turn=-16.0, i="snap")
    head(c, 22, down=13.0, tilt=-3.0, turn=-18.0)
    lids(c, 6, up=0.0, low=0.05, shape=OPEN, brow=-3.0, i="const")
    ears(c, 7, "perk", k=1.2, i="snap")
    whiskers(c, 7, up=6.0, fwd=10.0, i="snap")
    body(c, 10, lean=5.0, tilt=0.0, turn=-6.0, x=0.0)
    body(c, 22, lean=6.0, tilt=0.0, turn=-6.0, x=0.0)
    tail_mood(c, 10, "level")
    mood(c, 8, mode=LOW, swish=0.0, i="const")
    osc(c, "tail_05", "rot", 2, 14.0, 6, f0=12, f1=24, layer="twitch")
    zero(c, 0, ("tail_05", "twitch"))
    zero(c, 25, ("tail_05", "twitch"))
    # the coil...
    body(c, 25, lean=2.0, tilt=0.0, turn=T * 0.5, x=0.0, z=-0.03, i="in")
    squash_track(c, [(0, 1.0, "ease"), (22, 1.0, "ease"), (26, 0.9, "in"), (28, 1.1, "snap"),
                     (33, 1.08, "ease"), (35, 0.94, "snap"), (37, 1.1, "out"), (42, 1.08, "ease"),
                     (44, 0.95, "snap"), (47, 1.07, "out"), (56, 1.08, "ease"), (60, 0.93, "in"), (62, 1.06, "out"),
                     (70, 0.9, "snap"), (76, 1.0, "ease")])
    # ... BOING: arched, puffed, two stiff sideways bounces away from it
    lids(c, 27, up=0.0, low=0.0, shape=WIDE, brow=8.0, i="const")
    mouth(c, 27, shape=ROAR, open_=0.45, width=0.1, i="const")
    ears(c, 28, "flat", i="snap")
    puff(c, 26, 0.0)
    puff(c, 28, 1.0, i="snap")
    tail_mood(c, 28, "puffed", i="snap")
    mood(c, 28, mode=PUFFED, puff_=1.0, i="const")
    whiskers(c, 28, up=12.0, fwd=-4.0, i="snap")
    head(c, 28, down=16.0, tilt=10.0, turn=-26.0, i="snap")
    A = dict(lean=-4.0, tilt=11.0, turn=T)
    for k, (f_off, f_land, x0, x1) in enumerate(((28, 35, 0.0, 0.055), (37, 44, 0.055, 0.11))):
        hop(c, f_off, 0.0, i="out")
        hop(c, (f_off + f_land) // 2, 0.055, i="in")
        hop(c, f_land, 0.0)
        body(c, f_off, x=x0, z=0.0, i="out", **A)
        body(c, f_land, x=x1, z=0.0, i="ease", **A)
        t0 = 0.0 if k == 0 else T   # off from where its feet stand
        _side_plants(c, f_off, t0, x0, w=1.0)
        _side_plants(c, f_off + 1, t0, x0, w=0.0)
        _side_plants(c, f_land - 2, T, x1, w=0.0)
        _side_plants(c, f_land - 1, T, x1, w=1.0)
        for side in ("L", "R"):
            leg(c, side, f_off, foot_up=0.0)
            leg(c, side, f_off + 3, out=8.0, foot_up=-22.0)
            leg(c, side, f_land - 1)
    # the arms stiff and down, claws out, like a second pair of legs
    for side in ("L", "R"):
        arm_to(c, side, 28, (0.31, -0.20, 0.13), root=shoulder(0.02, -0.02, 0.0), curl=-50.0, bend=-10.0, i="snap",
               clamp=True)
        arm_to(c, side, 54, (0.31, -0.20, 0.13), root=shoulder(0.02, -0.02, 0.0), curl=-50.0, bend=-10.0,
               clamp=True)
    # the glare from over there, a hiss
    body(c, 54, x=0.11, z=0.0, **A)
    mouth(c, 46, shape=ROAR, open_=0.65, width=0.2, i="ease")
    mouth(c, 54, shape=ROAR, open_=0.4, width=0.1)
    lids(c, 46, up=0.25, low=0.2, shape=OPEN, brow=-14.0, i="const")
    head(c, 50, down=14.0, tilt=8.0, turn=-30.0)
    # a bold hop back at it, and a stamp
    body(c, 60, lean=10.0, tilt=0.0, turn=T, x=0.10, z=-0.04, i="in")
    hop(c, 54, 0.0)
    hop(c, 61, 0.0, i="out")
    hop(c, 65, 0.07, i="in")
    hop(c, 69, 0.0)
    _side_plants(c, 54, T, 0.11, w=1.0)
    _side_plants(c, 61, T, 0.11, w=1.0)
    _side_plants(c, 62, T, 0.11, w=0.0)
    _side_plants(c, 66, T, 0.0, w=0.0)
    _side_plants(c, 67, T, 0.0, w=1.0)
    for side in ("L", "R"):
        leg(c, side, 61)
        leg(c, side, 64, out=6.0, kick=10.0, foot_up=-20.0)
        leg(c, side, 67)
        c.k("foot_" + side, 60, rot=(0.0, 0.0, 0.0))
    B = dict(lean=10.0, tilt=0.0, turn=T, x=0.0)
    body(c, 61, lean=-6.0, tilt=0.0, turn=T, x=0.10, z=0.0, i="out")
    body(c, 69, z=-0.04, i="snap", **B)
    body(c, 78, z=-0.02, **B)
    for side in ("L", "R"):
        arm_to(c, side, 62, (0.36, -0.20, 0.50), root=shoulder(0.03, 0.07, 0.0), curl=-60.0, bend=-10.0, i="out",
               clamp=True)
    for side in ("L", "R"):
        arm_to(c, side, 69, (0.20, -0.30, 0.06), root=shoulder(0.07, -0.02, 0.0), curl=-40.0, bend=-25.0, i="snap",
               clamp=True, body=dict(B, z=-0.04))
        arm_to(c, side, 78, (0.20, -0.30, 0.06), root=shoulder(0.07, -0.02, 0.0), curl=-40.0, bend=-25.0,
               clamp=True, body=dict(B, z=-0.02))
    head(c, 62, down=-6.0, tilt=0.0, turn=-20.0, i="out")
    head(c, 69, down=10.0, tilt=0.0, turn=-24.0, i="snap")
    head(c, 78, down=14.0, tilt=-10.0, turn=-24.0)
    mouth(c, 62, shape=ROAR, open_=0.7, width=0.2, i="const")
    mouth(c, 69, shape=FLAT, open_=0.0, width=-0.2, i="const")
    lids(c, 69, up=0.2, low=0.1, shape=OPEN, brow=-10.0, i="const")
    gaze(c, 69, -0.5, -0.75, pupil=1.4, i="snap")
    c.event("dust_puff", 69)
    # ... nothing there: it deflates
    lids(c, 78, up=0.35, low=0.1, shape=OPEN, brow=6.0, i="const")
    gaze(c, 78, -0.5, -0.75, pupil=1.0)
    mouth(c, 78, shape=WOBBLY, open_=0.0, width=0.1, i="const")
    puff(c, 74, 0.8)
    puff(c, 90, 0.0)
    tail_mood(c, 76, "low")
    mood(c, 76, mode=LOW, puff_=0.0, swish=0.2, i="const")
    ears(c, 76, "back", k=0.6)
    whiskers(c, 76, up=0.0, fwd=0.0)
    fx(c, 80, blush=0.75)
    # up, round to you, and it smooths its fluffed-up bib: as if nothing happened
    body(c, 86, lean=-4.0, tilt=0.0, turn=0.0, x=0.0, z=0.0)
    # a shuffle round to you: each foot lifted and set down where it stands at rest
    for side, f in (("R", 79), ("L", 83)):
        t = foot_at_turn(side, T)
        c.plant(side, f, w=1.0, off=t)
        c.plant(side, f + 2, w=1.0, off=(0.5 * t[0], 0.5 * t[1], 0.025))
        c.plant(side, f + 4, w=1.0, off=(0.0, 0.0, 0.0))
    head(c, 86, down=-6.0, tilt=4.0, turn=0.0)
    gaze(c, 84, 0.0, 0.0, pupil=0.9)
    arm(c, "R", 84, raise_=3.0, fwd=8.0, hand=4.0)
    kw = dict(root=shoulder(0.08, 0.02, 0.06), curl=40.0, bend=-10.0, clamp=True)
    arm_to(c, "L", 84, (0.06, -0.36, 0.40), **kw)
    arm_to(c, "L", 88, (0.04, -0.36, 0.30), **kw)
    arm_to(c, "L", 90, (0.06, -0.36, 0.40), **kw)
    arm_to(c, "L", 94, (0.04, -0.36, 0.30), **kw)
    arm(c, "L", 99, raise_=6.0, fwd=4.0, hand=6.0)
    lids(c, 86, up=0.45, low=0.12, shape=OPEN, brow=-8.0, i="const")
    mouth(c, 86, shape=SMILE, open_=0.0, width=0.6, i="const")
    ears(c, 86, "smug")
    tail_mood(c, 88, "proud")
    mood(c, 88, mode=PROUD, swish=0.4, i="const")
    fx(c, 96, blush=0.35)
    smug(c, 96, side_glance=0.25)
    settle(c, 102)
    settle(c, 108)
    follow(c, tail_gain=1.0, ear_gain=1.1, limb_gain=0.4)
    return c

# ================================================================ the biscuits
def knead_biscuits():
    c = own_clip("knead_biscuits", 136, False, 2, "S B F",
                 "Making biscuits: eyes shut in bliss, a blush, it kneads the air in front of its tummy, paw after "
                 "paw, pads pushed out and claws curled back in, swaying with each press, the tail up and its tip "
                 "quivering, slower and dreamier; one eye opens: you saw. Frozen, wide-eyed, blushing; it turns the "
                 "last knead into a boxer's one-two, jab, jab, paws on its hips, chin up: training, obviously")
    begin(c)
    # cosy: eyes shut, a blush, it leans in
    lids(c, 6, up=0.5, low=0.1, shape=OPEN, brow=2.0)
    lids(c, 11, up=1.0, low=0.0, shape=HAPPY, brow=4.0, i="const")
    mouth(c, 11, shape=SMILE, open_=0.0, width=0.75, i="const")
    fx(c, 14, blush=0.6)
    ears(c, 12, "smug", k=1.1)
    head(c, 14, down=7.0, tilt=7.0, turn=0.0)
    body(c, 14, lean=6.0, tilt=0.0, x=0.0)
    tail_mood(c, 16, "question")
    mood(c, 14, mode=PROUD, swish=0.2, i="const")
    for k, b in enumerate(("tail_04", "tail_05")):
        osc(c, b, "rot", 0, 3.0 + 3.0 * k, 4, f0=18, f1=86, phase=-0.9 * k, layer="quiver")
        c.k(b, 0, rot=(0, 0, 0), layer="quiver")
        c.k(b, 88, rot=(0, 0, 0), layer="quiver")
    # the kneads: paw after paw, slower and dreamier
    UP = (0.13, -0.31, 0.32)
    PUSH = (0.14, -0.37, 0.21)
    kw = dict(root=shoulder(0.08, 0.0, 0.04), clamp=True)
    presses = [("L", 20), ("R", 28), ("L", 36), ("R", 44), ("L", 53), ("R", 63), ("L", 74), ("R", 86)]
    for side in ("L", "R"):
        arm_to(c, side, 12, UP, curl=30.0, bend=-10.0, **kw)
    for n, (side, f) in enumerate(presses):
        slow = 1.0 + 0.12 * max(0, n - 3)
        arm_to(c, side, f - round(5 * slow), UP, curl=30.0, bend=-10.0, **kw)
        arm_to(c, side, f, PUSH, curl=-35.0, bend=-20.0, i="in", **kw)
        arm_to(c, side, f + round(2 * slow), PUSH, curl=-20.0, bend=-20.0, **kw)
        if n < len(presses) - 1:
            arm_to(c, side, f + round(7 * slow), UP, curl=35.0, bend=-10.0, **kw)
        sg = 1.0 if side == "L" else -1.0
        body(c, f, tilt=2.5 * sg, layer="sway")
        head(c, f, down=3.5, tilt=3.0 * sg, layer="sway")
        squash(c, f - 1, 1.0, layer="press")
        squash(c, f + 1, 0.975, i="out", layer="press")
        squash(c, f + 5, 1.0, layer="press")
    body(c, 0, tilt=0.0, layer="sway")
    head(c, 0, down=0.0, tilt=0.0, layer="sway")
    body(c, 94, tilt=0.0, layer="sway")
    head(c, 94, down=0.0, tilt=0.0, layer="sway")
    squash(c, 0, 1.0, layer="press")
    c.event("pat", 20)
    # one eye opens: you saw
    lids(c, 88, up=1.0, low=0.0, shape=HAPPY, side="L", i="const")
    lids(c, 89, up=0.35, low=0.1, shape=OPEN, brow=0.0, side="L", i="const")
    gaze(c, 89, 0.0, 0.02, pupil=1.0, i="snap")
    # frozen, wide-eyed, blushing
    lids(c, 95, up=0.0, low=0.0, shape=WIDE, brow=10.0, i="const")
    mouth(c, 95, shape=O, open_=0.35, width=0.0, i="const")
    fx(c, 96, blush=1.0, i="snap")
    ears(c, 95, "back", k=0.9, i="snap")
    tail_mood(c, 95, "puffed", i="snap")
    puff(c, 94, 0.0)
    puff(c, 96, 0.5, i="snap")
    puff(c, 110, 0.0)
    mood(c, 95, mode=PUFFED, puff_=0.5, i="const")
    head(c, 95, down=-4.0, tilt=0.0, turn=0.0, i="snap")
    body(c, 95, lean=-6.0, tilt=0.0, x=0.0, i="snap")
    squash_track(c, [(0, 1.0, "ease"), (93, 1.0, "ease"), (95, 1.06, "snap"), (100, 1.0, "ease"),
                     (103, 0.97, "ease"), (105, 1.03, "snap"), (109, 1.03, "snap"), (114, 1.0, "ease")])
    # the cover-up: a boxer's guard, jab, jab
    GUARD = (0.12, -0.36, 0.40)
    gk = dict(root=shoulder(0.09, 0.04, 0.05), clamp=True)
    for side in ("L", "R"):
        arm_to(c, side, 95, PUSH if side == "R" else UP, curl=-20.0, bend=-20.0, **kw)
        arm_to(c, side, 98, PUSH if side == "R" else UP, curl=-20.0, bend=-20.0, **kw)
        arm_to(c, side, 101, GUARD, curl=60.0, bend=-20.0, **gk)
    arm_to(c, "L", 103, GUARD, curl=60.0, bend=-20.0, **gk)
    arm_to(c, "L", 105, (0.37, -0.30, 0.45), curl=60.0, bend=10.0, i="snap", root=shoulder(0.06, 0.08, 0.0),
           clamp=True)
    arm_to(c, "L", 108, GUARD, curl=60.0, bend=-20.0, **gk)
    arm_to(c, "R", 107, GUARD, curl=60.0, bend=-20.0, **gk)
    arm_to(c, "R", 109, (0.37, -0.30, 0.45), curl=60.0, bend=10.0, i="snap", root=shoulder(0.06, 0.08, 0.0),
           clamp=True)
    arm_to(c, "R", 112, GUARD, curl=60.0, bend=-20.0, **gk)
    body(c, 101, lean=2.0, tilt=0.0, turn=0.0, x=0.0)
    body(c, 105, lean=2.0, tilt=5.0, turn=-6.0, x=0.0, i="snap")
    body(c, 109, lean=2.0, tilt=-5.0, turn=6.0, x=0.0, i="snap")
    body(c, 113, lean=-4.0, tilt=0.0, turn=0.0, x=0.0)
    lids(c, 101, up=0.25, low=0.2, shape=OPEN, brow=-13.0, i="const")
    mouth(c, 101, shape=FLAT, open_=0.0, width=-0.3, i="const")
    head(c, 101, down=4.0, tilt=0.0, turn=0.0)
    ears(c, 101, "flat", k=0.5)
    fx(c, 104, blush=0.6)
    # paws on its hips, chin up: training, obviously
    hands_on_hips(c, 117)
    hands_on_hips(c, 124)
    head(c, 117, down=-12.0, tilt=6.0, turn=0.0)
    smug(c, 117, side_glance=0.25)
    ears(c, 117, "smug")
    tail_mood(c, 112, "proud")
    mood(c, 112, mode=PROUD, puff_=0.0, swish=0.5, i="const")
    fx(c, 120, blush=0.45)
    settle(c, 131)
    settle(c, 136)
    follow(c, tail_gain=0.8, ear_gain=0.9, limb_gain=0.2)
    return c


# ================================================================ the fly
def fly_snap():
    c = own_clip("fly_snap", 150, False, 2, "S B F",
                 "A fly only it can see: its eyes and head follow it round and round, the ears swivelling after it; a "
                 "swipe up at it, missed; a clap of both paws in front of its face (pat); it peeks inside: empty. The "
                 "fly buzzes past its nose again and SNAP, its jaws get it; a chew, a gulp, a lick of its lips "
                 "(lick), and a smug look at you")
    begin(c)
    # it notices: the eyes go after it, the head a little later
    ears(c, 5, "perk", i="snap")
    whiskers(c, 5, up=5.0, fwd=8.0, i="snap")
    lids(c, 5, up=0.0, low=0.08, shape=OPEN, brow=-2.0, i="const")
    path = [(6, 0.55, 0.45), (13, 0.05, 0.85), (19, -0.6, 0.55), (25, -0.75, -0.05), (31, -0.15, -0.35),
            (36, 0.45, 0.1), (41, 0.6, 0.6)]
    for f, x, y in path:
        look(c, f, x, y, turn=24.0 * x, tilt=-10.0 * x, i="smooth", lag=3)
        gaze(c, f, pupil=1.4)
        ear(c, "L", f + 2, back=-4.0, out=-6.0 + 10.0 * max(0.0, -x), twist=-14.0 * x, i="smooth")
        ear(c, "R", f + 4, back=-4.0, out=-6.0 + 10.0 * max(0.0, x), twist=14.0 * x, i="smooth")
    head(c, 10, down=-8.0)
    head(c, 30, down=6.0)
    # a swipe up at it: missed, it is over its head
    arm_to(c, "L", 38, (0.26, -0.27, 0.42), root=shoulder(0.04, 0.04, 0.0), curl=10.0, **dict(clamp=True))
    arm_to(c, "L", 42, (0.33, -0.25, 0.64), root=shoulder(0.03, 0.12, 0.0), curl=-50.0, i="snap", clamp=True)
    arm_to(c, "L", 46, (0.32, -0.22, 0.58), root=shoulder(0.03, 0.10, 0.0), curl=-40.0, clamp=True)
    arm(c, "L", 54, raise_=12.0, fwd=6.0, hand=6.0)
    squash_track(c, [(0, 1.0, "ease"), (39, 0.97, "in"), (42, 1.07, "snap"), (48, 1.0, "ease"),
                     (60, 1.0, "ease"), (63, 0.95, "in"), (66, 1.05, "snap"), (72, 1.0, "ease"),
                     (93, 1.0, "ease"), (95, 0.96, "in"), (97, 1.06, "snap"), (103, 1.0, "ease")])
    look(c, 44, 0.1, 1.0, turn=4.0, tilt=0.0, i="smooth", lag=2)
    head(c, 44, down=-22.0)
    look(c, 50, -0.35, 0.6, turn=-10.0, tilt=6.0, i="smooth", lag=2)
    look(c, 56, 0.0, -0.1, turn=0.0, tilt=0.0, i="smooth", lag=2)
    head(c, 54, down=0.0)
    # the clap: paws drawn back, eyes narrowed... clap
    for side in ("L", "R"):
        arm(c, side, 58, raise_=34.0, fwd=10.0, hand=10.0)
        arm(c, side, 62, raise_=46.0, fwd=16.0, hand=16.0)
        arm_to(c, side, 66, (0.05, -0.40, 0.47), root=shoulder(0.10, 0.08, 0.06), curl=10.0, bend=-60.0, i="snap",
               clamp=True)
        arm_to(c, side, 78, (0.05, -0.40, 0.46), root=shoulder(0.10, 0.08, 0.06), curl=10.0, bend=-60.0,
               clamp=True)
    lids(c, 58, up=0.3, low=0.25, shape=OPEN, brow=-12.0, i="const")
    mouth(c, 58, shape=FLAT, open_=0.0, width=-0.3, i="const")
    lids(c, 65, up=1.0, low=0.0, shape=CLOSED, brow=-6.0, i="const")
    ears(c, 65, "back", k=0.6, i="snap")
    whiskers(c, 65, up=10.0, fwd=-6.0, i="snap")
    c.event("pat", 66)
    # it peeks inside: empty
    lids(c, 72, up=0.2, low=0.1, shape=OPEN, brow=0.0, i="const")
    gaze(c, 72, 0.0, -0.6, pupil=1.2)
    head(c, 76, down=12.0)
    for side in ("L", "R"):
        arm_to(c, side, 84, (0.09, -0.39, 0.44), root=shoulder(0.10, 0.07, 0.06), curl=20.0, bend=-40.0,
               clamp=True)
    lids(c, 84, up=0.45, low=0.15, shape=OPEN, brow=6.0, i="const")
    mouth(c, 84, shape=WOBBLY, open_=0.0, width=0.0, i="const")
    ears(c, 84, "droop", k=0.6)
    whiskers(c, 84, up=-6.0, fwd=0.0)
    tail_mood(c, 84, "low")
    mood(c, 84, mode=LOW, swish=0.1, i="const")
    # bzz: past its nose again... SNAP
    head(c, 87, turn=0.0, tilt=0.0, layer="look")
    look(c, 88, 0.6, 0.15, turn=14.0, tilt=0.0, i="snap", lag=1)
    gaze(c, 88, pupil=1.5)
    lids(c, 88, up=0.0, low=0.05, shape=OPEN, brow=-6.0, i="const")
    ears(c, 88, "perk", i="snap")
    look(c, 93, 0.3, 0.3, turn=8.0, tilt=0.0, i="smooth", lag=1)
    for side in ("L", "R"):
        arm(c, side, 92, raise_=8.0, fwd=6.0, hand=6.0)
    head(c, 93, down=4.0)
    head(c, 96, down=-14.0, i="snap")
    head(c, 104, down=-4.0)
    look(c, 96, 0.5, 0.35, turn=18.0, tilt=-8.0, i="snap", lag=0)
    look(c, 104, 0.1, 0.0, turn=4.0, tilt=0.0, lag=1)
    body(c, 93, lean=-2.0, tilt=0.0, x=0.0)
    body(c, 96, lean=-6.0, tilt=4.0, x=0.0, i="snap")
    body(c, 106, lean=0.0, tilt=0.0, x=0.0)
    mouth(c, 94, shape=ROAR, open_=1.0, width=0.3, i="const")
    mouth(c, 97, shape=FLAT, open_=0.0, width=-0.2, i="const")
    lids(c, 97, up=1.0, low=0.0, shape=CLOSED, brow=-6.0, i="const")
    whiskers(c, 97, up=10.0, fwd=10.0, i="snap")
    # a chew, a gulp, a lick of its lips
    lids(c, 101, up=1.0, low=0.0, shape=HAPPY, brow=2.0, i="const")
    for f in (101, 106, 111):
        mouth(c, f, shape=CHEW, open_=0.3, width=0.2, i="const")
        mouth(c, f + 3, shape=CHEW, open_=0.0, width=0.2, i="const")
        head(c, f, down=3.0, layer="chew")
        head(c, f + 3, down=0.0, layer="chew")
    head(c, 0, down=0.0, layer="chew")
    head(c, 117, down=8.0, i="in")
    head(c, 120, down=-6.0)
    squash_track(c, [(103, 1.0, "ease"), (117, 0.97, "in"), (119, 1.02, "out"), (124, 1.0, "ease")],
                 layer="gulp")
    squash(c, 0, 1.0, layer="gulp")
    mouth(c, 117, shape=FLAT, open_=0.0, width=0.0, i="const")
    mouth(c, 122, shape=OPEN_SMILE, open_=0.3, width=0.5, i="const")
    mouth(c, 127, shape=SMILE, open_=0.0, width=0.85, i="const")
    c.event("lick", 122)
    tail_mood(c, 104, "happy")
    tail_mood(c, 122, "proud")
    mood(c, 104, mode=PROUD, swish=0.5, i="const")
    ears(c, 104, "smug")
    whiskers(c, 106, up=0.0, fwd=0.0)
    smug(c, 127, side_glance=0.1)
    fx(c, 127, blush=0.35)
    look(c, 127, 0.1, 0.05, turn=0.0, tilt=0.0, lag=2)
    settle(c, 143)
    settle(c, 150)
    follow(c, tail_gain=0.8, ear_gain=0.9, limb_gain=0.3)
    return c


# ================================================================ the loaf
def loaf_doze():
    c = own_clip("loaf_doze", 168, False, 2, "S B F",
                 "If it fits it sits: it settles down into a loaf, low and round, paws tucked together in front of "
                 "its feet, the tail wrapped round them, eyes half shut; a slow blink; its head starts to nod... "
                 "lower... and it jerks awake, ears up, eyes wide, and looks round as if it had never been asleep; "
                 "the lids grow heavy again, the head drops, a second jerk, and it gets up and shakes it off, chin up")
    begin(c)
    L = dict(lean=4.0, tilt=0.0, x=0.0, z=-0.055)
    # down into a loaf
    body(c, 8, lean=-3.0, tilt=0.0, x=0.0, z=0.01)
    body(c, 22, **L)
    body(c, 96, **L)
    squash_track(c, [(0, 1.0, "ease"), (8, 1.02, "ease"), (22, 0.92, "ease"), (26, 0.935, "ease"),
                     (84, 0.92, "ease"), (86, 1.0, "snap"), (92, 0.95, "ease"), (98, 0.92, "ease"),
                     (130, 0.92, "ease"), (132, 0.99, "snap"), (140, 1.04, "ease"), (150, 1.0, "ease")])
    PAW = (0.08, -0.31, 0.15)
    pk = dict(root=shoulder(0.07, -0.02, 0.02), curl=55.0, bend=-20.0, clamp=True)
    for f, paw, sq in ((22, PAW, 0.92), (84, PAW, 0.92), (86, (0.10, -0.31, 0.21), 1.0),
                       (90, (0.09, -0.31, 0.17), 0.95), (98, PAW, 0.92), (128, PAW, 0.92)):
        for side in ("L", "R"):
            arm_to(c, side, f, paw, body=dict(L, sq=sq), i="snap" if f == 86 else "ease", **pk)
    tail_mood(c, 24, "wrap")
    mood(c, 22, mode=WRAPPED, swish=0.1, i="const")
    ears(c, 20, "smug", k=0.8)
    lids(c, 18, up=0.5, low=0.15, shape=OPEN, brow=2.0)
    mouth(c, 20, shape=SMILE, open_=0.0, width=0.5)
    head(c, 22, down=4.0, tilt=3.0, turn=0.0)
    gaze(c, 22, 0.0, -0.1, pupil=1.0)
    fx(c, 24, blush=0.35)
    # a slow, content blink
    lids(c, 34, up=0.55, low=0.15)
    lids(c, 40, up=1.0, low=0.0, shape=OPEN)
    lids(c, 41, up=1.0, low=0.0, shape=HAPPY, i="const")
    lids(c, 47, up=1.0, low=0.0, shape=HAPPY, i="const")
    lids(c, 48, up=0.8, low=0.1, shape=OPEN, i="const")
    lids(c, 54, up=0.6, low=0.15)
    # nodding off: heavier, lower...
    lids(c, 80, up=0.95, low=0.15, i="in")
    head(c, 56, down=5.0, tilt=3.0, turn=0.0)
    head(c, 83, down=22.0, tilt=10.0, turn=0.0, i="in")
    ears(c, 82, "droop", k=0.8)
    whiskers(c, 82, up=-6.0)
    # ... and it jerks awake
    head(c, 86, down=-10.0, tilt=0.0, turn=0.0, i="snap")
    lids(c, 85, up=0.0, low=0.0, shape=WIDE, brow=8.0, i="const")
    ears(c, 86, "perk", k=1.2, i="snap")
    whiskers(c, 86, up=8.0, fwd=4.0, i="snap")
    ear_flick(c, "R", 87, amp=16.0)
    tail_mood(c, 86, "question", i="snap")
    mood(c, 86, mode=SWISH, swish=0.5, i="const")
    gaze(c, 86, 0.0, 0.1, pupil=1.3, i="snap")
    # ... and looks round as if it had never been asleep
    head(c, 88, turn=0.0, tilt=0.0, layer="look")
    look(c, 91, 0.7, 0.05, turn=16.0, tilt=0.0, lag=2)
    look(c, 98, -0.7, 0.05, turn=-16.0, tilt=0.0, lag=2)
    look(c, 105, 0.0, 0.0, turn=0.0, tilt=0.0, lag=2)
    lids(c, 92, up=0.2, low=0.12, shape=OPEN, brow=-10.0, i="const")
    head(c, 104, down=-6.0, tilt=0.0, turn=0.0)
    mouth(c, 92, shape=FLAT, open_=0.0, width=-0.2, i="const")
    ears(c, 100, "up")
    whiskers(c, 100, up=0.0, fwd=0.0)
    tail_mood(c, 100, "wrap")
    mood(c, 100, mode=WRAPPED, swish=0.1, i="const")
    # heavy again; the head drops, quicker this time
    lids(c, 108, up=0.3, low=0.12, brow=-4.0)
    lids(c, 126, up=0.9, low=0.15, brow=0.0, i="in")
    head(c, 112, down=0.0, tilt=0.0, turn=0.0)
    head(c, 129, down=20.0, tilt=-9.0, turn=0.0, i="in")
    ears(c, 126, "droop", k=0.7)
    # the second jerk: that is it, up it gets
    head(c, 132, down=-8.0, tilt=0.0, turn=0.0, i="snap")
    lids(c, 131, up=0.0, low=0.0, shape=WIDE, brow=8.0, i="const")
    ears(c, 132, "perk", i="snap")
    tail_mood(c, 132, "question", i="snap")
    body(c, 132, **L)
    body(c, 141, lean=-5.0, tilt=0.0, x=0.0, z=0.012)
    for side in ("L", "R"):
        arm(c, side, 138, raise_=20.0, fwd=6.0, hand=8.0)
    osc(c, "crown", "rot", 2, 14.0, 5, f0=139, f1=151, env=decay(139, 12), layer="shake")
    zero(c, 0, ("crown", "shake"))
    lids(c, 139, up=1.0, low=0.0, shape=CLOSED, brow=0.0, i="const")
    lids(c, 151, up=0.35, low=0.1, shape=OPEN, brow=-7.0, i="const")
    mouth(c, 139, shape=FLAT, open_=0.0, width=0.0, i="const")
    smug(c, 152, side_glance=0.2)
    tail_mood(c, 146, "proud")
    mood(c, 140, mode=PROUD, swish=0.4, i="const")
    fx(c, 146, blush=0.2)
    settle(c, 160)
    settle(c, 168)
    follow(c, tail_gain=0.7, ear_gain=1.0, limb_gain=0.3)
    return c


# ================================================================ the tail
TAIL_EAR = [(-0.15, 0.22, 0.25), (-0.27, 0.18, 0.35), (-0.36, 0.12, 0.46), (-0.39, 0.04, 0.58),
            (-0.34, -0.03, 0.69)]
TAIL_FRONT = [(-0.15, 0.12, 0.20), (-0.27, 0.03, 0.22), (-0.33, -0.09, 0.27), (-0.36, -0.13, 0.39),
              (-0.35, -0.12, 0.51)]


def tail_scold():
    c = own_clip("tail_scold", 144, False, 2, "S B F",
                 "Its tail has a mind of its own: the tip twitches; its eyes slide to it, and it stops dead. Again, "
                 "bigger: it whips round and glares, and the tail sinks down slowly, all innocence. It turns back; "
                 "the tail creeps up behind its head and tickles its ear, flick, flick; it grabs it in one paw, "
                 "holds it up in front of it and wags a claw at it, a talking-to; let go, the tail slinks off "
                 "low, and it gives you a smug look: under control")
    begin(c)
    # the tip twitches on its own; the eyes slide to it, and it stops dead
    osc(c, "tail_05", "rot", 2, 22.0, 5, f0=8, f1=18, layer="twitch")
    osc(c, "tail_04", "rot", 2, 9.0, 5, f0=8, f1=18, phase=0.9, layer="twitch")
    for b in ("tail_04", "tail_05"):
        c.k(b, 0, rot=(0, 0, 0), layer="twitch")
        c.k(b, 19, rot=(0, 0, 0), layer="twitch")
    gaze(c, 15, -0.85, -0.25, pupil=1.1)
    gaze(c, 24, -0.85, -0.25, pupil=1.1)
    lids(c, 15, up=0.3, low=0.1, shape=OPEN, brow=-8.0)
    mouth(c, 15, shape=FLAT, open_=0.0, width=-0.1, i="const")
    gaze(c, 30, 0.05, 0.02, pupil=1.0)
    lids(c, 30, up=0.2, low=0.05, brow=-4.0)
    # again, bigger: it rises like a question...
    tail_mood(c, 32, "happy")
    tail_mood(c, 42, "swish", i="out")
    osc(c, "tail_05", "rot", 0, 16.0, 6, f0=34, f1=46, layer="curl")
    c.k("tail_05", 0, rot=(0, 0, 0), layer="curl")
    c.k("tail_05", 47, rot=(0, 0, 0), layer="curl")
    # ... it whips round and glares; the tail sinks, all innocence
    head(c, 42, turn=0.0, tilt=0.0, layer="look")
    gaze(c, 42, 0.05, 0.02)
    look(c, 44, -0.6, 0.05, turn=-36.0, tilt=-8.0, i="snap", lag=1)
    body(c, 45, lean=0.0, tilt=0.0, turn=-12.0, x=0.0, i="snap")
    lids(c, 44, up=0.35, low=0.22, shape=OPEN, brow=-15.0, i="const")
    mouth(c, 44, shape=FLAT, open_=0.0, width=-0.4, i="const")
    ears(c, 45, "flat", k=0.6, i="snap")
    squash_track(c, [(0, 1.0, "ease"), (43, 0.97, "in"), (46, 1.04, "snap"), (52, 1.0, "ease")])
    tail_mood(c, 48, "swish")
    tail_mood(c, 62, "low", i="in")
    mood(c, 48, mode=LOW, swish=0.0, i="const")
    # it turns back, pleased with itself
    look(c, 64, 0.05, 0.02, turn=0.0, tilt=0.0, lag=2)
    body(c, 64, lean=-2.0, tilt=-2.5, turn=0.0, x=0.004)
    lids(c, 65, up=0.4, low=0.1, shape=OPEN, brow=-6.0, i="const")
    mouth(c, 65, shape=SMILE, open_=0.0, width=0.5, i="const")
    ears(c, 64, "smug")
    # the tail creeps up behind its head and tickles its ear
    tail_mood(c, 70, "low")
    tail_to(c, 80, TAIL_EAR, i="ease")
    tail_to(c, 92, TAIL_EAR)
    osc(c, "tail_05", "rot", 1, 18.0, 4, f0=80, f1=92, layer="tickle")
    c.k("tail_05", 0, rot=(0, 0, 0), layer="tickle")
    c.k("tail_05", 93, rot=(0, 0, 0), layer="tickle")
    gaze(c, 80, 0.05, 0.02)
    gaze(c, 84, -0.55, 0.45, pupil=1.1)
    gaze(c, 91, -0.55, 0.45, pupil=1.1)
    ear_flick(c, "R", 82, amp=24.0)
    ear_flick(c, "R", 88, amp=28.0)
    lids(c, 83, up=0.6, low=0.1, shape=OPEN, brow=-10.0, side="R", i="const")
    lids(c, 89, up=0.75, low=0.15, shape=OPEN, brow=-12.0, i="const")
    mouth(c, 84, shape=FLAT, open_=0.0, width=-0.3, i="const")
    # it grabs it, holds it up in front of it and wags a claw at it
    tail_to(c, 96, TAIL_FRONT, i="snap")
    tail_to(c, 118, TAIL_FRONT)
    GRIP = (0.345, -0.15, 0.29)
    arm_to(c, "R", 93, (0.27, -0.20, 0.36), root=shoulder(0.03, 0.04, 0.0), curl=-30.0, clamp=True)
    arm_to(c, "R", 96, GRIP, root=shoulder(0.0, 0.0, 0.0), curl=60.0, bend=-10.0, i="snap", clamp=True)
    arm_to(c, "R", 118, GRIP, root=shoulder(0.0, 0.0, 0.0), curl=60.0, bend=-10.0, clamp=True)
    head(c, 92, turn=0.0, tilt=0.0, layer="look")
    look(c, 94, -0.75, -0.05, turn=-24.0, tilt=-6.0, i="snap", lag=1)
    head(c, 96, down=3.0, tilt=-4.0, turn=0.0, i="snap")
    head(c, 118, down=2.0, tilt=-4.0, turn=0.0)
    body(c, 96, lean=4.0, tilt=0.0, turn=-8.0, x=0.0)
    body(c, 118, lean=4.0, tilt=0.0, turn=-8.0, x=0.0)
    lids(c, 95, up=0.3, low=0.2, shape=OPEN, brow=-14.0, i="const")
    WAG = (0.14, -0.39, 0.50)
    wk = dict(root=shoulder(0.09, 0.07, 0.05), curl=-40.0, clamp=True)
    arm_to(c, "L", 98, WAG, bend=0.0, **wk)
    for k, f in enumerate((101, 104, 107, 110, 113)):
        arm_to(c, "L", f, (WAG[0] + (0.035 if k % 2 == 0 else -0.035), WAG[1], WAG[2]),
               bend=(-25.0 if k % 2 == 0 else 25.0), i="smooth", **wk)
        mouth(c, f, shape=O if k % 2 == 0 else FLAT, open_=0.35 if k % 2 == 0 else 0.0, width=0.0, i="const")
    arm_to(c, "L", 116, WAG, bend=0.0, **wk)
    # the tail, told off: its tip droops in its paw
    for b, a in (("tail_04", 0.0), ("tail_05", 0.0)):
        c.k(b, 0, rot=(0, 0, 0), layer="droop")
        c.k(b, 100, rot=(0, 0, 0), layer="droop")
    c.k("tail_04", 108, rot=(-12.0, 0, 0), layer="droop")
    c.k("tail_05", 110, rot=(-26.0, 0, 0), layer="droop")
    c.k("tail_04", 122, rot=(0, 0, 0), layer="droop")
    c.k("tail_05", 122, rot=(0, 0, 0), layer="droop")
    # let go: it slinks off low; a smug look at you, under control
    arm(c, "R", 124, raise_=3.0, fwd=8.0, hand=4.0)
    arm(c, "L", 122, raise_=6.0, fwd=4.0, hand=6.0)
    tail_mood(c, 126, "low")
    tail_mood(c, 136, "happy")
    look(c, 122, 0.15, 0.05, turn=0.0, tilt=0.0, lag=2)
    head(c, 124, down=-12.0, tilt=6.0, turn=0.0)
    body(c, 124, lean=-4.0, tilt=0.0, turn=0.0, x=0.0)
    smug(c, 124, side_glance=0.15)
    ears(c, 124, "smug")
    mood(c, 124, mode=RELAXED, swish=0.3, i="const")
    fx(c, 126, blush=0.3, glint=0.4)
    fx(c, 136, glint=0.0)
    settle(c, 138)
    settle(c, 144)
    follow(c, tail_gain=0.6, ear_gain=0.9, limb_gain=0.2)
    return c


IDLE = [snub_turn, sniff_stink, crab_hop, knead_biscuits, fly_snap, loaf_doze, tail_scold]
