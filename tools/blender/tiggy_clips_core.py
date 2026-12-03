"""Tiggy's version of the jelly's first 30 clips: same names, lengths, loops and layers, acted as a cocky cub."""

from tiggy_clips import (CHEW, CLOSED, DIZZY, FLAT, HAPPY, LASH, LOW, O, OPEN, OPEN_SMILE, POUT, PROUD,  # noqa: F401
                         PUFFED, RELAXED, ROAR, SMILE, SPARKLE, SWISH, WIDE, WOBBLY, WRAPPED, YAWN, Clip, arm, arm_rest,
                         arm_to, arms, arms_rest, blink, body, cross_arms, curl_pose, decay, ear, ear_flick, ears,
                         flex_pose, floor_z, follow, front, fx, gaze, hands_on_hips, hang_pose, head, hero_pose, hop,
                         jump, keen, leg, legs, lids, limb_follow, look, mood, mouth, osc, paws_down, plant_both,
                         pounce_air, puff, rest_face, shoulder, sit, smug, squash, squash_track, stand, tail,
                         tail_follow, tail_mood, tail_swish, tail_to, tiptoe, to_body, tuck, whiskers, crouch_pose,
                         HANG_Z, CURL, arms_up)
from tiggy_clips_dance import dance_loop


def idle_breathe():
    c = Clip("idle_breathe", 90, True, 1, "L S B F M",
             "A cocky stance: weight on one foot, chest out, chin up; a slow breath swells it, the tail tip curls "
             "and uncurls, an ear flicks, a slow blink")
    stand(c)
    body(c, 0, tilt=-2.5, lean=-2.0, x=0.004)
    squash(c, 0, 1.0, i="smooth")
    squash(c, 40, 1.022, i="smooth")
    squash(c, 70, 0.995, i="smooth")
    squash(c, 90, 1.0, i="smooth")
    head(c, 0, down=-5.0, tilt=4.0, turn=2.0)
    osc(c, "crown", "rot", 0, 1.6, 90, phase=0.6)
    osc(c, "crown", "rot", 1, 1.0, 90, phase=2.0)
    arm(c, "L", 0, raise_=6.0, fwd=4.0, hand=6.0)
    arm(c, "R", 0, raise_=3.0, fwd=8.0, hand=4.0)
    osc(c, "arm_L_01", "rot", 1, 1.5, 90, phase=0.3)
    osc(c, "arm_R_01", "rot", 1, -1.5, 90, phase=0.6)
    tail_mood(c, 0, "happy")
    tail_swish(c, 0, 90, amp=5.0, period=90, loop=True)
    osc(c, "tail_05", "rot", 0, 9.0, 45, phase=1.0, layer="tip")
    ears(c, 0, "up")
    ear_flick(c, "R", 52, amp=20.0)
    whiskers(c, 0, up=0.0)
    osc(c, "whisker_L", "rot", 1, 2.0, 45, phase=0.0, layer="wh")
    lids(c, 0, up=0.10, low=0.0, shape=OPEN, brow=-2.0)
    blink(c, 64, base=0.10, dur=7)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.3)
    gaze(c, 0, 0.05, 0.02, pupil=1.0)
    fx(c, 0, blush=0.2, glint=0.0, shine=0.0)
    mood(c, 0, mode=RELAXED, swish=0.4, puff_=0.0)
    follow(c, tail_gain=0.6, ear_gain=0.6, limb_gain=0.4)
    return c


def walk_waddle():
    c = Clip("walk_waddle", 24, True, 1, "L S Q F B",
             "Its everyday walk toward +X (two steps of 0.10 m): a confident bouncy trot, up on each passing, a "
             "springy dip on each contact, the arms swinging, the tail up and swaying, the ears bobbing after")
    # the body bounces: a dip into each contact, up at each passing; it sways over the stance foot
    for f0 in (0, 12):
        body(c, f0, z=-0.006, i="out")
        body(c, f0 + 6, z=0.022, i="in")
    body(c, 24, z=-0.006, i="out")
    squash_track(c, [(0, 0.95, "out"), (3, 1.0, "ease"), (6, 1.035, "ease"), (10, 1.0, "in"), (12, 0.95, "out"),
                     (15, 1.0, "ease"), (18, 1.035, "ease"), (22, 1.0, "in"), (24, 0.95, "out")])
    for f, ry, x, rz in ((1, 4.0, 0.010, 4.0), (7, 7.5, 0.014, 2.0), (13, 4.0, -0.010, -4.0),
                         (19, 0.5, -0.014, -2.0)):
        body(c, f, tilt=ry, x=x, turn=rz, i="smooth", layer="sway")
    body(c, 0, lean=-3.0)
    # the feet: lifted high and snappy, the toe up as it swings, set down flat
    c.plant("R", 0, w=1.0, off=(-0.05, 0, 0.0), i="out")
    c.plant("R", 4, off=(-0.020, 0, 0.060), i="ease")
    c.plant("R", 9, off=(0.040, 0, 0.026), i="in")
    c.plant("R", 12, off=(0.05, 0, 0.0), i="linear")
    c.plant("L", 0, w=1.0, off=(0.05, 0, 0.0), i="linear")
    c.plant("L", 12, off=(-0.05, 0, 0.0), i="out")
    c.plant("L", 16, off=(-0.020, 0, 0.060), i="ease")
    c.plant("L", 21, off=(0.040, 0, 0.026), i="in")
    c.k("foot_R", 0, rot=(0, 0, 0), i="smooth").k("foot_R", 3, rot=(22, 0, 0), i="smooth")
    c.k("foot_R", 8, rot=(-18, 0, 0), i="smooth").k("foot_R", 12, rot=(0, 0, 0), i="smooth")
    c.k("foot_L", 12, rot=(0, 0, 0), i="smooth").k("foot_L", 15, rot=(22, 0, 0), i="smooth")
    c.k("foot_L", 20, rot=(-18, 0, 0), i="smooth").k("foot_L", 0, rot=(0, 0, 0), i="smooth")
    for f, rl, rr in ((2, -14.0, 22.0), (8, 0.0, 0.0), (14, 22.0, -14.0), (20, 0.0, 0.0)):
        arm(c, "L", f, raise_=rl, fwd=0.6 * abs(rl), hand=0.5 * rl, i="smooth")
        arm(c, "R", f, raise_=rr, fwd=0.6 * abs(rr), hand=0.5 * rr, i="smooth")
    # the head rides the bounce a frame late, a little nod into each contact
    for f, d in ((2, 4.0), (8, -3.0), (14, 4.0), (20, -3.0)):
        head(c, f, down=d - 4.0, tilt=0.0, turn=4.0, i="smooth")
    tail_mood(c, 0, "happy")
    tail_swish(c, 0, 24, amp=7.0, period=24, loop=True)
    ears(c, 0, "alert")
    gaze(c, 0, 0.35, -0.02)
    lids(c, 0, up=0.08, low=0.0, shape=OPEN, brow=-4.0)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.45)
    fx(c, 0, blush=0.2, glint=0.0, shine=0.0)
    mood(c, 0, mode=PROUD, swish=0.5, puff_=0.0)
    follow(c, tail_gain=0.9, ear_gain=1.0, limb_gain=0.4)
    return c




def idle_lookaround():
    c = Clip("idle_lookaround", 72, False, 2, "S B F",
             "Checks its turf: the eyes snap one way, the head follows quick as a cat's, the ears swivel after; "
             "the other way; a look up with its tail tip hooking like a question; a satisfied little nod")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    for f, x, y, turn, tilt in ((3, -0.75, 0.05, -18.0, -4.0), (20, 0.75, 0.05, 18.0, 4.0), (40, 0.1, 0.7, 2.0, 8.0),
                                (58, 0.0, 0.0, 0.0, 0.0)):
        look(c, f, x, y, turn=turn, tilt=tilt, lag=2)
    head(c, 16, turn=-17.0, tilt=-4.0, layer="look")
    head(c, 34, turn=17.0, tilt=4.0, layer="look")
    head(c, 52, turn=2.0, tilt=8.0, down=-14.0, layer="look")
    head(c, 62, turn=0.0, tilt=0.0, down=5.0, layer="look", i="snap")
    head(c, 68, turn=0.0, tilt=0.0, down=0.0, layer="look")
    for f, tw in ((0, 0.0), (6, -24.0), (23, 24.0), (43, 0.0), (60, 0.0)):
        ear(c, "L", f, twist=tw, out=-abs(tw) * 0.2)
        ear(c, "R", f + 1, twist=-tw, out=-abs(tw) * 0.2)
    ears(c, 44, "perk")
    ears(c, 62, "up")
    body(c, 0, turn=0.0)
    body(c, 8, turn=-6.0)
    body(c, 25, turn=6.0)
    body(c, 46, turn=0.0, lean=-4.0)
    body(c, 64, turn=0.0, lean=0.0)
    tail_mood(c, 38, "rest")
    tail_mood(c, 46, "question")
    tail_mood(c, 66, "rest")
    blink(c, 18)
    smug(c, 60, side_glance=0.0)
    lids(c, 72, up=0.1, low=0.0, brow=-2.0)
    follow(c, ear_gain=1.0)
    return c


def roll_loop():
    c = Clip("roll_loop", 16, True, 1, "S Q",
             "A fuzzy ball tumbling: paws and feet tucked in, the head down, the tail wrapped round, eyes squeezed "
             "shut with a grin; the runtime spins it (r = 0.32 m), the clip a little bump each half turn")
    plant_both(c, 0, w=0.0)
    tuck(c, 0, 1.0)
    head(c, 0, down=22.0)
    tail_to(c, 0, [(-0.12, 0.26, 0.24), (-0.18, 0.24, 0.36), (-0.16, 0.12, 0.46), (-0.08, -0.04, 0.50),
                   (0.04, -0.18, 0.47)])
    ears(c, 0, "back")
    squash(c, 0, 0.94, i="smooth")
    squash(c, 4, 0.97, i="smooth")
    squash(c, 8, 0.94, i="smooth")
    squash(c, 12, 0.97, i="smooth")
    lids(c, 0, up=1.0, low=0.0, shape=CLOSED, brow=-4.0)
    mouth(c, 0, shape=OPEN_SMILE, open_=0.3, width=0.4)
    gaze(c, 0, 0.0, 0.0)
    fx(c, 0, blush=0.4, glint=0.0, shine=0.0)
    mood(c, 0, mode=WRAPPED, swish=0.0, puff_=0.0)
    return c


def dizzy():
    c = Clip("dizzy", 45, False, 2, "S Q B",
             "Spiral eyes, the head wobbling round, the ears flopping, the tail limp; a fast shake of the head "
             "that flaps its ears and cheeks, and it is fine, of course it is, chin up")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    tail_mood(c, 6, "low")
    tail_mood(c, 38, "low")
    tail_mood(c, 45, "happy")
    lids(c, 0, shape=DIZZY, up=0.0, low=0.0, i="const")
    lids(c, 32, shape=CLOSED, up=1.0, i="const")
    lids(c, 37, shape=OPEN, up=0.35, low=0.1, brow=-6.0, i="const")
    lids(c, 45, up=0.2, low=0.05)
    for f, rx, ry in ((0, 0.0, 0.0), (5, 6.0, 7.0), (11, -2.0, 11.0), (17, -7.0, 0.0), (23, 0.0, -10.0),
                      (29, 5.0, -3.0), (32, 0.0, 0.0)):
        body(c, f, lean=0.6 * rx, tilt=0.6 * ry, i="smooth")
        head(c, f + 2, down=rx, tilt=ry * 1.2, i="smooth")
    osc(c, "crown", "rot", 2, 16.0, 4, f0=32, f1=42, env=decay(32, 10), layer="shake")
    c.k("crown", 0, rot=(0, 0, 0), layer="shake")
    head(c, 45, down=-6.0, tilt=0.0)
    body(c, 45, lean=-3.0, tilt=0.0)
    ears(c, 4, "droop")
    ears(c, 32, "droop")
    ears(c, 36, "flat", k=0.4)
    ears(c, 42, "up")
    arms(c, 0)
    arms(c, 8, raise_=-8.0, hand=-14.0)
    arms(c, 32, raise_=-6.0)
    hands_on_hips(c, 40)
    mouth(c, 0, shape=WOBBLY, open_=0.15, width=0.0, i="const")
    mouth(c, 37, shape=SMILE, open_=0.0, width=0.5, i="const")
    mood(c, 0, mode=LOW, swish=0.0)
    mood(c, 38, mode=PROUD, swish=0.3, i="const")
    follow(c, tail_gain=1.2, ear_gain=1.4)
    return c


def sleep_enter():
    c = Clip("sleep_enter", 60, False, 1, "S B M",
             "Turns round once on the spot like a cat making its bed, flops down onto its side, curls up, tucks its "
             "tail over its nose; the eyes close in two heavy blinks")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    # the little turn on the spot: kneading feet, the body turning away and back
    body(c, 0, turn=0.0)
    body(c, 8, turn=-30.0, lean=4.0, z=-0.01)
    body(c, 16, turn=10.0, lean=6.0, z=-0.02)
    body(c, 22, turn=0.0, lean=8.0, z=-0.03)
    for f in (4, 10, 16):
        c.plant("L", f, w=1.0, off=(0.0, 0.0, 0.03), i="ease")
        c.plant("L", f + 3, w=1.0, off=(0.0, 0.0, 0.0))
        c.plant("R", f + 3, w=1.0, off=(0.0, 0.0, 0.03))
        c.plant("R", f + 6, w=1.0, off=(0.0, 0.0, 0.0))
    tail_mood(c, 12, "behind")
    # the flop onto its side, a little bounce, the curl
    curl_pose(c, 34, i="in")
    squash(c, 34, 0.94, i="out")
    squash(c, 38, 1.0)
    curl_pose(c, 60)
    plant_both(c, 24, w=1.0)
    plant_both(c, 30, w=0.0)
    head(c, 34, down=10.0, tilt=-20.0, turn=-6.0)
    lids(c, 0, up=0.15)
    lids(c, 20, up=0.45, low=0.1)
    lids(c, 30, up=0.6)
    lids(c, 36, up=1.0, i="in")
    lids(c, 40, up=0.55)
    lids(c, 46, up=0.7)
    lids(c, 50, up=1.0, i="in")
    lids(c, 52, up=1.0, shape=CLOSED, i="const")
    mouth(c, 36, shape=O, open_=0.1, width=-0.2, i="const")
    mouth(c, 44, shape=SMILE, open_=0.0, width=0.1, i="const")
    gaze(c, 20, 0.0, -0.3)
    fx(c, 60, blush=0.3)
    mood(c, 30, mode=WRAPPED, swish=0.0, i="const")
    c.event("dust_puff", 34)
    follow(c, tail_gain=0.8, ear_gain=0.8, limb_gain=0.3)
    return c


def _sleeping(c, f, i="ease", breath=0.0):
    curl_pose(c, f, i=i, breath=breath)
    lids(c, f, up=1.0, low=0.0, shape=CLOSED, brow=0.0, i=i)
    mouth(c, f, shape=O, open_=0.06, width=-0.3, i=i)
    gaze(c, f, 0.0, -0.2, pupil=1.0, wet=0.0, i=i)
    fx(c, f, blush=0.3, glint=0.0, shine=0.0, i=i)
    mood(c, f, mode=WRAPPED, swish=0.0, puff_=0.0, i=i)


def sleep_loop():
    c = Clip("sleep_loop", 120, True, 1, "B M",
             "Curled up asleep on its side, its tail over its nose: two slow breaths that swell it, a tiny snore at "
             "each, an ear twitches, the tail tip flicks, the whiskers quiver")
    _sleeping(c, 0)
    for f0 in (0, 60):
        squash(c, f0, 1.0, i="smooth")
        squash(c, f0 + 26, 1.035, i="smooth")
        squash(c, f0 + 40, 1.012, i="smooth")
        mouth(c, f0 + 24, shape=O, open_=0.18, i="smooth")
        mouth(c, f0 + 30, shape=O, open_=0.04, i="smooth")
        mouth(c, f0 + 50, shape=O, open_=0.06, i="smooth")
        c.event("snore" if f0 == 0 else "snore_2", f0 + 26)
    ear_flick(c, "R", 78, amp=16.0)
    ear(c, "R", 0, layer="flick")
    osc(c, "tail_05", "rot", 2, 10.0, 12, f0=96, f1=108, layer="tip")
    c.k("tail_05", 0, rot=(0, 0, 0), layer="tip")
    c.k("tail_05", 96, rot=(0, 0, 0), layer="tip")
    c.k("tail_05", 110, rot=(0, 0, 0), layer="tip")
    osc(c, "whisker_L", "rot", 1, 5.0, 6, f0=40, f1=52, layer="wh")
    c.k("whisker_L", 0, rot=(0, 0, 0), layer="wh")
    c.k("whisker_L", 40, rot=(0, 0, 0), layer="wh")
    c.k("whisker_L", 54, rot=(0, 0, 0), layer="wh")
    fx(c, 0, blush=0.3, glint=0.0, shine=0.0)
    return c


def sleepy_yawn():
    c = Clip("sleepy_yawn", 60, False, 2, "S B M",
             "A huge yawn for so small a cub: ears flat back, the mouth wide with its little fangs, arms up, a "
             "stretch onto its toes and a shiver; a lip smack, the lids heavy")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    body(c, 0, lean=0.0)
    body(c, 10, lean=4.0, z=-0.01)
    body(c, 22, lean=-10.0, z=0.01)
    body(c, 36, lean=-8.0, z=0.0)
    body(c, 46, lean=2.0, z=-0.01)
    body(c, 60, lean=0.0, z=0.0)
    squash_track(c, [(0, 1.0, "ease"), (10, 0.96, "ease"), (22, 1.08, "ease"), (36, 1.06, "ease"),
                     (44, 0.98, "ease"), (52, 1.0, "ease")])
    tiptoe(c, 0, 0.0)
    tiptoe(c, 22, 24.0)
    tiptoe(c, 36, 24.0)
    tiptoe(c, 44, 0.0)
    head(c, 10, down=8.0)
    head(c, 22, down=-24.0)
    head(c, 36, down=-20.0)
    head(c, 46, down=4.0)
    head(c, 60, down=0.0)
    arms(c, 10, raise_=-6.0)
    arms_up(c, 24, curl=30.0)
    arms_up(c, 36, curl=40.0, z=0.52)
    arms(c, 46, raise_=10.0, hand=10.0)
    arms(c, 56, raise_=0.0)
    osc(c, "cog", "rot", 1, 2.0, 3, f0=37, f1=44, layer="shiver")
    c.k("cog", 0, rot=(0, 0, 0), layer="shiver")
    c.k("cog", 46, rot=(0, 0, 0), layer="shiver")
    ears(c, 12, "up")
    ears(c, 20, "flat")
    ears(c, 38, "flat")
    ears(c, 46, "droop", k=0.5)
    tail_mood(c, 22, "puffed")
    tail_mood(c, 40, "puffed")
    tail_mood(c, 52, "low")
    lids(c, 10, up=0.4)
    lids(c, 18, up=1.0, shape=CLOSED, brow=6.0, i="const")
    lids(c, 42, up=0.6, shape=OPEN, brow=0.0, i="const")
    lids(c, 60, up=0.45, low=0.1)
    mouth(c, 12, shape=ROAR, open_=0.2, width=0.0, i="const")
    mouth(c, 22, open_=1.0)
    mouth(c, 36, open_=0.95)
    mouth(c, 42, open_=0.1)
    mouth(c, 43, shape=CHEW, open_=0.2, i="const")
    mouth(c, 50, shape=SMILE, open_=0.0, width=0.1, i="const")
    whiskers(c, 22, up=12.0)
    whiskers(c, 44, up=0.0)
    gaze(c, 44, 0.0, -0.15)
    follow(c, tail_gain=0.8)
    return c


def pet_loop():
    c = Clip("pet_loop", 40, True, 1, "L S Q R B",
             "Petted: leans into the hand and rubs its head up against it, eyes ^^, blushing, a purr that buzzes "
             "through it, the tail up and quivering at the tip")
    stand(c)
    body(c, 0, tilt=8.0, lean=-4.0, i="smooth")
    body(c, 20, tilt=12.0, lean=-6.0, z=0.006, i="smooth")
    head(c, 0, tilt=16.0, down=-10.0, turn=6.0, i="smooth")
    head(c, 12, tilt=24.0, down=-14.0, turn=10.0, i="smooth")
    head(c, 26, tilt=12.0, down=-8.0, turn=4.0, i="smooth")
    osc(c, "cog", "rot", 0, 0.6, 2, layer="purr")
    osc(c, "crown", "rot", 1, 0.5, 2, layer="purr", phase=1.0)
    squash(c, 0, 1.0, i="smooth")
    squash(c, 20, 1.025, i="smooth")
    arms(c, 0, raise_=6.0, fwd=10.0, hand=10.0)
    for side in ("L", "R"):
        arm_to(c, side, 0, (0.10, -0.31, 0.29), root=shoulder(0.06, 0.0, 0.03), bend=-20.0, curl=40.0)
    ears(c, 0, "smug")
    tail_mood(c, 0, "proud")
    osc(c, "tail_05", "rot", 2, 8.0, 4, layer="tip")
    osc(c, "tail_04", "rot", 0, 4.0, 4, layer="tip", phase=1.0)
    lids(c, 0, up=0.0, low=0.0, shape=HAPPY, brow=4.0)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.8)
    gaze(c, 0, 0.0, 0.0)
    fx(c, 0, blush=0.85, glint=0.4, shine=0.0)
    fx(c, 20, blush=0.95, glint=0.55)
    mood(c, 0, mode=PROUD, swish=0.2)
    whiskers(c, 0, up=6.0)
    follow(c, tail_gain=0.5, ear_gain=0.6, limb_gain=0.0)
    return c


def grabbed_kick():
    c = Clip("grabbed_kick", 30, False, 1, "P S",
             "Scruffed: a quick startled jolt, tail puffed, legs bicycling, a hiss of a face; then it remembers it "
             "is a cat: arms crossed, chin up, the tail let down to hang, as if this was its idea")
    rest_face(c)
    plant_both(c, 0, w=1.0)
    plant_both(c, 2, w=0.0)
    body(c, 0, z=0.0)
    body(c, 3, z=0.02, lean=-6.0, i="snap")
    body(c, 12, z=-0.01, lean=0.0)
    body(c, 18, z=-0.012, lean=-3.0, i="out")
    body(c, 30, z=-0.012, lean=-3.0)
    squash(c, 0, 1.0)
    squash(c, 3, 1.10, i="snap")
    squash(c, 10, 1.04)
    squash(c, 18, 1.05)
    squash(c, 30, 1.05)
    for k, f in enumerate(range(3, 12, 3)):
        s = 1.0 if k % 2 == 0 else -1.0
        leg(c, "L", f, kick=26.0 * s, out=8.0, foot_up=20.0 * s, i="smooth")
        leg(c, "R", f, kick=-26.0 * s, out=8.0, foot_up=-20.0 * s, i="smooth")
    legs(c, 16, kick=6.0, out=4.0, foot_up=-20.0)
    legs(c, 30, kick=6.0, out=4.0, foot_up=-20.0)
    arms(c, 3, raise_=70.0, fwd=10.0, hand=20.0, i="snap")
    arms(c, 9, raise_=50.0, fwd=0.0, hand=10.0)
    # it catches itself: the arms snap across, the chin goes up, turned away (grabbed_cool's pose)
    cross_arms(c, 15, i="out")
    cross_arms(c, 30)
    puff(c, 0, 0.0)
    puff(c, 3, 1.0, i="snap")
    puff(c, 11, 0.5)
    puff(c, 18, 0.0)
    tail_mood(c, 3, "puffed", i="snap")
    tail_mood(c, 9, "puffed")
    tail_mood(c, 13, "behind")
    tail_mood(c, 17, "hang", i="out")
    tail_mood(c, 30, "hang")
    ears(c, 2, "flat", i="snap")
    ears(c, 11, "flat", k=0.6)
    ears(c, 17, "smug")
    head(c, 12, down=0.0, tilt=0.0, turn=0.0)
    head(c, 17, down=-14.0, tilt=8.0, turn=-16.0, i="out")
    head(c, 30, down=-14.0, tilt=8.0, turn=-16.0)
    lids(c, 2, shape=WIDE, up=0.0, i="const")
    lids(c, 14, shape=OPEN, up=0.42, low=0.12, brow=-7.0, i="const")
    lids(c, 30, shape=OPEN, up=0.42, low=0.12, brow=-7.0)
    mouth(c, 2, shape=ROAR, open_=0.5, i="const")
    mouth(c, 12, shape=FLAT, open_=0.0, width=-0.2, i="const")
    mouth(c, 17, shape=SMILE, width=0.55, i="const")
    gaze(c, 2, 0.0, 0.2, pupil=0.6, i="snap")
    gaze(c, 15, -0.5, 0.05, pupil=0.8)
    fx(c, 17, blush=0.25)
    mood(c, 2, mode=PUFFED, swish=0.0, puff_=1.0, i="const")
    mood(c, 16, mode=SWISH, swish=0.5, puff_=0.0)
    follow(c, tail_gain=0.8, limb_gain=0.0)
    return c


def grabbed_dangle():
    c = Clip("grabbed_dangle", 60, True, 1, "P S",
             "Hung by the scruff like a kitten: limp, legs dangling, paws curled, the tail hanging; unimpressed "
             "half-lidded blinks, a little swing of the feet")
    plant_both(c, 0, w=0.0)
    body(c, 0, z=-0.012, lean=3.0)
    squash(c, 0, 1.06)
    legs(c, 0, kick=4.0, out=4.0, foot_up=-26.0)
    osc(c, "leg_L", "rot", 0, 6.0, 60, layer="swing")
    osc(c, "leg_R", "rot", 0, 6.0, 60, phase=1.2, layer="swing")
    for side in ("L", "R"):
        arm(c, side, 0, raise_=6.0, fwd=10.0, hand=-40.0)
    osc(c, "arm_L_01", "rot", 1, -3.0, 30, layer="swing")
    osc(c, "arm_R_01", "rot", 1, 3.0, 30, layer="swing", phase=1.0)
    head(c, 0, down=4.0, tilt=-6.0)
    tail_mood(c, 0, "down")
    tail_swish(c, 0, 60, amp=6.0, period=60, loop=True, axis=1)
    ears(c, 0, "smug")
    lids(c, 0, up=0.5, low=0.12, shape=OPEN, brow=-5.0)
    blink(c, 22, base=0.5, dur=8)
    gaze(c, 0, -0.3, 0.0)
    gaze(c, 34, 0.3, 0.1, i="smooth")
    gaze(c, 50, -0.3, 0.0, i="smooth")
    mouth(c, 0, shape=FLAT, open_=0.0, width=-0.1)
    fx(c, 0, blush=0.2, glint=0.0, shine=0.0)
    mood(c, 0, mode=LOW, swish=0.2, puff_=0.0)
    follow(c, tail_gain=0.5, ear_gain=0.5, limb_gain=0.0)
    return c


def fall_tumble():
    c = Clip("fall_tumble", 20, True, 1, "S Q M",
             "Falling: spread out like a flying squirrel, ears flat in the wind, the tail streaming and puffed, "
             "eyes wide; the runtime spins it")
    plant_both(c, 0, w=0.0)
    for side in ("L", "R"):
        arm_to(c, side, 0, (0.38, -0.12, 0.44), root=shoulder(0.0, 0.05, -0.01), bend=-10.0, curl=-20.0)
    osc(c, "arm_L_01", "rot", 1, -10.0, 10, layer="flap")
    osc(c, "arm_R_01", "rot", 1, 10.0, 10, layer="flap", phase=0.6)
    legs(c, 0, out=26.0, kick=6.0, foot_up=-20.0)
    osc(c, "leg_L", "rot", 1, -8.0, 10, layer="flap", phase=1.5)
    osc(c, "leg_R", "rot", 1, 8.0, 10, layer="flap", phase=2.1)
    squash(c, 0, 1.05)
    tail_mood(c, 0, "puffed")
    tail_swish(c, 0, 20, amp=12.0, period=10, loop=True)
    ears(c, 0, "flat")
    osc(c, "ear_L", "rot", 0, 6.0, 5, layer="flutter")
    osc(c, "ear_R", "rot", 0, 6.0, 5, layer="flutter", phase=1.0)
    lids(c, 0, shape=WIDE, up=0.0, low=0.0, brow=8.0)
    mouth(c, 0, shape=O, open_=0.7, width=0.0)
    gaze(c, 0, 0.0, -0.3, pupil=0.7)
    fx(c, 0, blush=0.3, glint=0.0, shine=0.0)
    mood(c, 0, mode=PUFFED, swish=0.0, puff_=1.0)
    puff(c, 0, 1.0)
    return c


def land_bounce():
    c = Clip("land_bounce", 24, False, 1, "S Q R F",
             "Lands on its feet like a cat: a deep soft squash, front paws touching down, the tail and ears "
             "carrying on down and swinging back; up already, chin high")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "puffed")
    squash_track(c, [(0, 0.88, "ease"), (4, 1.05, "out"), (9, 0.98, "ease"), (14, 1.0, "ease")])
    B = crouch_pose(c, 0, depth=0.6, lean=20.0, head_down=-10.0, tail_=None)
    body(c, 4, lean=-3.0, z=0.0, y=0.0)
    body(c, 10, lean=2.0)
    body(c, 18, lean=-3.0)
    body(c, 24, lean=0.0)
    head(c, 4, down=-8.0)
    head(c, 12, down=4.0)
    head(c, 24, down=-4.0)
    arms(c, 5, raise_=24.0, hand=14.0, i="snap")
    arms(c, 12, raise_=-4.0)
    hands_on_hips(c, 20)
    tail_mood(c, 6, "happy")
    tail_mood(c, 24, "proud")
    ears(c, 0, "flat", k=0.5)
    ears(c, 5, "up", i="snap")
    lids(c, 0, up=0.6, low=0.2, shape=OPEN, brow=-4.0, i="const")
    lids(c, 4, up=0.05, low=0.0, brow=0.0)
    smug(c, 16, side_glance=0.2)
    mouth(c, 0, shape=FLAT, open_=0.0, width=-0.2, i="const")
    mood(c, 0, mode=PUFFED, puff_=0.4, i="const")
    mood(c, 8, mode=PROUD, puff_=0.0, swish=0.5)
    c.event("dust_puff", 0)
    follow(c, tail_gain=1.2, ear_gain=1.2, limb_gain=0.6)
    return c


def cling_wall_loop():
    c = Clip("cling_wall_loop", 60, True, 1, "S B",
             "Clinging to a wall on its left by its claws, arms up the wall, feet braced against it; cool about "
             "it, until its back feet scrabble for a hold; ears back, a glance down, a glance at you")
    plant_both(c, 0, w=0.0)
    body(c, 0, tilt=10.0, x=0.03)
    arm_to(c, "L", 0, (0.34, -0.02, 0.56), root=shoulder(0.0, 0.06, 0.0), curl=30.0, clamp=True)
    arm_to(c, "R", 0, (-0.30, -0.10, 0.50), root=shoulder(0.02, 0.06, 0.06), curl=30.0, clamp=True)
    legs(c, 0, out=-14.0, kick=4.0, foot_up=-30.0)
    for f in (30, 34, 38):
        leg(c, "L", f, out=-24.0, kick=20.0, foot_up=-10.0, i="snap", layer="scrab")
        leg(c, "L", f + 2, out=0.0, kick=-6.0, foot_up=0.0, layer="scrab")
        leg(c, "R", f + 1, out=-20.0, kick=-18.0, i="snap", layer="scrab")
        leg(c, "R", f + 3, out=0.0, kick=0.0, layer="scrab")
    legs(c, 0, layer="scrab")
    legs(c, 44, layer="scrab")
    head(c, 0, turn=-14.0, tilt=-6.0)
    head(c, 26, turn=-14.0, tilt=-6.0, down=14.0, i="snap")
    head(c, 44, turn=-18.0, tilt=-8.0, down=0.0)
    tail_mood(c, 0, "low")
    tail_swish(c, 0, 60, amp=8.0, period=30, loop=True)
    ears(c, 0, "back", k=0.7)
    lids(c, 0, up=0.3, low=0.1, shape=OPEN, brow=-4.0)
    lids(c, 28, up=0.0, shape=WIDE, i="const")
    lids(c, 42, up=0.3, shape=OPEN, i="const")
    gaze(c, 0, -0.5, 0.0)
    gaze(c, 26, 0.0, -0.7, i="snap")
    gaze(c, 44, -0.6, 0.1, i="snap")
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.2)
    mouth(c, 28, shape=O, open_=0.3, i="const")
    mouth(c, 42, shape=SMILE, width=0.2, i="const")
    fx(c, 0, blush=0.3, glint=0.0, shine=0.0)
    mood(c, 0, mode=LOW, swish=0.4, puff_=0.0)
    return c


def wall_hop_down():
    c = Clip("wall_hop_down", 24, False, 1, "S Q F",
             "Kicks off the wall (on its left) with both feet, a twist in the air, lands light on all fours in a "
             "crouch and pops up as if it planned it")
    rest_face(c)
    plant_both(c, 0, w=0.0)
    body(c, 0, tilt=10.0, x=0.03)
    body(c, 4, tilt=18.0, x=0.05, lean=6.0, i="ease")
    body(c, 7, tilt=-18.0, x=-0.03, lean=-6.0, i="snap")
    body(c, 13, tilt=-6.0, x=0.0, lean=10.0)
    body(c, 15, tilt=0.0, x=0.0, lean=18.0, z=-0.06)
    body(c, 19, tilt=0.0, lean=2.0, z=0.0)
    body(c, 24, lean=0.0)
    squash_track(c, [(0, 1.0, "ease"), (4, 0.92, "ease"), (7, 1.1, "snap"), (13, 1.02, "ease"),
                     (15, 0.88, "out"), (19, 1.04, "ease"), (24, 1.0, "ease")])
    legs(c, 0, out=-14.0, kick=4.0, foot_up=-30.0)
    legs(c, 4, out=-30.0, kick=10.0, foot_up=-30.0)
    legs(c, 8, out=20.0, kick=-10.0, foot_up=0.0, i="snap")
    legs(c, 13, out=4.0, kick=0.0)
    plant_both(c, 13, w=0.0)
    plant_both(c, 15, w=1.0, off=(0, 0, 0))
    arms(c, 0, raise_=60.0)
    arms(c, 7, raise_=100.0, fwd=10.0, i="snap")
    arms(c, 13, raise_=30.0, fwd=20.0)
    arms(c, 16, raise_=10.0, fwd=30.0, hand=-20.0)
    arms(c, 22, raise_=0.0)
    tail_mood(c, 0, "low")
    tail_mood(c, 8, "level", i="snap")
    tail_mood(c, 18, "proud")
    ears(c, 0, "back", k=0.7)
    ears(c, 8, "flat")
    ears(c, 16, "up")
    lids(c, 4, up=0.2, brow=-8.0)
    lids(c, 16, up=0.0, brow=0.0)
    smug(c, 20, side_glance=0.3)
    gaze(c, 2, 0.0, -0.6)
    mouth(c, 4, shape=FLAT, width=-0.2, i="const")
    mood(c, 18, mode=PROUD, swish=0.4)
    c.event("dust_puff", 15)
    follow(c, tail_gain=1.0, ear_gain=1.0, limb_gain=0.5)
    return c


def hang_top_loop():
    c = Clip("hang_top_loop", 60, True, 1, "S P",
             "Hanging from the top edge by both paws (socket_cling_top), legs kicking for a hold, the tail swinging "
             "as a counterweight; a determined face that slips into a worried glance down and back")
    plant_both(c, 0, w=0.0)
    hang_pose(c, 0)
    hang_pose(c, 30, lift=0.012)
    head(c, 0, down=-20.0)
    head(c, 36, down=10.0, i="smooth")
    head(c, 46, down=-20.0)
    for f, s in ((0, 1.0), (10, -1.0), (20, 1.0), (30, -1.0), (40, 1.0), (50, -1.0)):
        leg(c, "L", f, kick=18.0 * s, out=6.0, foot_up=12.0 * s, i="smooth")
        leg(c, "R", f, kick=-18.0 * s, out=6.0, foot_up=-12.0 * s, i="smooth")
    tail_mood(c, 0, "down")
    tail_swish(c, 0, 60, amp=14.0, period=30, loop=True)
    ears(c, 0, "back", k=0.6)
    lids(c, 0, up=0.15, low=0.1, shape=OPEN, brow=-8.0)
    lids(c, 36, up=0.0, low=0.0, brow=8.0, i="smooth")
    lids(c, 48, up=0.15, low=0.1, brow=-8.0, i="smooth")
    gaze(c, 0, 0.0, 0.5)
    gaze(c, 36, 0.0, -0.7, i="smooth")
    gaze(c, 48, 0.0, 0.5, i="smooth")
    mouth(c, 0, shape=FLAT, open_=0.0, width=-0.3)
    mouth(c, 36, shape=WOBBLY, open_=0.1)
    mouth(c, 48, shape=FLAT, open_=0.0, width=-0.3)
    fx(c, 0, blush=0.3, glint=0.0, shine=0.0)
    mood(c, 0, mode=LOW, swish=0.3, puff_=0.0)
    return c


def hang_snap_drop():
    c = Clip("hang_snap_drop", 30, False, 1, "S Q",
             "Its grip slips (snap): one paw, then the other, a scrabble at the edge, a gulp, and it drops, "
             "spreading out, legs reaching for the floor")
    rest_face(c)
    plant_both(c, 0, w=0.0)
    hang_pose(c, 0)
    arm(c, "R", 2, raise_=40.0, fwd=10.0, hand=-20.0, i="snap")
    arm_to(c, "L", 4, (0.06, -0.04, 0.80), root=shoulder(0.0, 0.07, 0.04), curl=10.0, body=dict(z=HANG_Z))
    arm(c, "L", 6, raise_=60.0, fwd=10.0, i="snap")
    body(c, 6, z=HANG_Z)
    body(c, 18, z=0.04, i="in")
    body(c, 30, z=0.0)
    for side in ("L", "R"):
        arm_to(c, side, 14, (0.38, -0.12, 0.44), root=shoulder(0.0, 0.05, -0.01), curl=-20.0)
        arm_to(c, side, 30, (0.36, -0.12, 0.40), root=shoulder(0.0, 0.05, -0.01), curl=-20.0)
    legs(c, 0, kick=6.0)
    legs(c, 10, out=20.0, kick=-6.0, foot_up=10.0)
    legs(c, 30, out=8.0, foot_up=20.0)
    squash(c, 0, 1.0)
    squash(c, 8, 1.08)
    tail_mood(c, 0, "down")
    tail_mood(c, 8, "puffed", i="snap")
    puff(c, 0, 0.0)
    puff(c, 8, 1.0, i="snap")
    ears(c, 0, "back", k=0.6)
    ears(c, 8, "flat")
    lids(c, 0, up=0.15, brow=-8.0, i="const")
    lids(c, 2, shape=WIDE, up=0.0, brow=8.0, i="const")
    mouth(c, 2, shape=O, open_=0.3, i="const")
    mouth(c, 7, shape=WOBBLY, open_=0.2, i="const")
    mouth(c, 12, shape=O, open_=0.6, i="const")
    gaze(c, 2, 0.0, 0.6, pupil=0.7)
    gaze(c, 12, 0.0, -0.5)
    mood(c, 8, mode=PUFFED, puff_=1.0, i="const")
    c.event("snap", 1)
    follow(c, tail_gain=1.0, ear_gain=1.0, limb_gain=0.4)
    return c


def chase_hoop_jump():
    c = Clip("chase_hoop_jump", 36, False, 1, "L S Q M",
             "A crouch with a quick butt wiggle, a springing leap, stretched long through the hoop at the top with "
             "its paws reaching, a soft landing; a smug flick of the tail")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    crouch_pose(c, 5, depth=0.6, lean=12.0, head_down=-16.0, paws=False, tail_="level")
    osc(c, "cog", "rot", 1, 4.0, 2, f0=1, f1=6, layer="wiggle")
    c.k("cog", 0, rot=(0, 0, 0), layer="wiggle")
    c.k("cog", 7, rot=(0, 0, 0), layer="wiggle")
    squash_track(c, [(0, 1.0, "ease"), (5, 0.9, "ease"), (8, 1.12, "snap"), (14, 1.1, "ease"), (19, 1.0, "in"),
                     (21, 0.88, "out"), (26, 1.03, "ease"), (32, 1.0, "ease")])
    jump(c, 7, 14, 21, 0.30)
    body(c, 8, lean=-8.0, z=0.0, y=0.0, i="snap")
    body(c, 14, lean=-2.0)
    body(c, 21, lean=14.0, z=-0.04)
    body(c, 27, lean=-2.0, z=0.0)
    body(c, 36, lean=0.0)
    plant_both(c, 8, w=1.0)
    plant_both(c, 10, w=0.0)
    plant_both(c, 20, w=0.0)
    plant_both(c, 21, w=1.0)
    legs(c, 8)
    legs(c, 11, kick=-20.0, foot_up=-40.0)
    legs(c, 18, kick=10.0, foot_up=10.0)
    legs(c, 21, kick=0.0, foot_up=0.0)
    arms_up(c, 9, z=0.54, x=0.38)
    arms_up(c, 14, z=0.56, x=0.37)
    arms(c, 20, raise_=20.0, fwd=30.0)
    arms(c, 24, raise_=-6.0, fwd=10.0)
    hands_on_hips(c, 31)
    head(c, 9, down=-18.0)
    head(c, 21, down=6.0)
    head(c, 30, down=-6.0, tilt=6.0)
    tail_mood(c, 9, "level", i="snap")
    tail_mood(c, 20, "puffed")
    tail_mood(c, 26, "happy")
    tail_mood(c, 34, "proud")
    ears(c, 4, "perk")
    ears(c, 9, "back")
    ears(c, 22, "up")
    keen(c, 2, 0.0, 0.5)
    lids(c, 21, up=0.3, low=0.1, i="const")
    smug(c, 28, side_glance=0.3)
    mouth(c, 12, shape=OPEN_SMILE, open_=0.5, width=0.4, i="const")
    mouth(c, 22, shape=SMILE, width=0.5, i="const")
    fx(c, 30, glint=0.6)
    fx(c, 36, glint=0.0)
    mood(c, 30, mode=PROUD, swish=0.6)
    c.event("dust_puff", 21)
    follow(c, tail_gain=1.1, ear_gain=1.0, limb_gain=0.3)
    return c


def eat_berry():
    c = Clip("eat_berry", 84, False, 1, "L S M",
             "Hooks a berry off the dish with a paw, bats it up, catches it in its mouth with a snap, three "
             "smug chews with puffed cheeks, a gulp, a glint of pride, a tiny burp it pretends was not it")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    B = dict(lean=10.0, tilt=8.0, turn=10.0)
    body(c, 10, **B)
    body(c, 18, lean=2.0, tilt=2.0, turn=4.0)
    body(c, 22, lean=-6.0, tilt=-2.0, turn=0.0, i="snap")
    body(c, 28, lean=2.0, tilt=0.0)
    body(c, 34, lean=0.0)
    arm(c, "L", 0)
    arm_to(c, "L", 12, (0.30, -0.26, 0.10), root=shoulder(0.05, -0.02, 0.0), curl=-40.0, body=B)
    arm_to(c, "L", 16, (0.29, -0.26, 0.12), root=shoulder(0.05, -0.02, 0.0), curl=20.0, body=B)
    arm_to(c, "L", 21, (0.18, -0.34, 0.42), root=shoulder(0.08, 0.02, 0.02), curl=-10.0)
    arm(c, "L", 24, raise_=70.0, fwd=20.0, hand=30.0, i="snap")
    arm(c, "L", 32, raise_=0.0)
    arm(c, "R", 0)
    arm(c, "R", 20, raise_=8.0, hand=6.0)
    arm(c, "R", 32, raise_=0.0)
    head(c, 8, down=14.0, turn=10.0)
    head(c, 18, down=4.0, turn=4.0)
    head(c, 23, down=-24.0, turn=0.0, i="snap")
    head(c, 28, down=4.0, i="snap")
    head(c, 34, down=-6.0, tilt=6.0)
    gaze(c, 6, 0.5, -0.6, i="snap")
    gaze(c, 18, 0.25, -0.1)
    gaze(c, 23, 0.0, 0.7, i="snap")
    gaze(c, 28, 0.0, 0.0)
    keen(c, 6, 0.5, -0.6)
    mouth(c, 20, shape=O, open_=0.7, i="const")
    mouth(c, 27, shape=FLAT, open_=0.0, width=-0.1, i="const")
    lids(c, 28, up=0.0, shape=HAPPY, brow=0.0, i="const")
    for k, f in enumerate((32, 40, 48)):
        mouth(c, f, shape=CHEW, open_=0.35, i="const")
        mouth(c, f + 4, shape=FLAT, open_=0.0, width=0.2, i="const")
        head(c, f + 1, down=4.0, layer="chew", i="snap")
        head(c, f + 4, down=0.0, layer="chew")
        c.k("cheek_L", f + 1, scale=(1.2, 1.2, 1.2), layer="chew", i="snap")
        c.k("cheek_L", f + 5, scale=(1.0, 1.0, 1.0), layer="chew")
        c.k("cheek_R", f + 1, scale=(1.2, 1.2, 1.2), layer="chew", i="snap")
        c.k("cheek_R", f + 5, scale=(1.0, 1.0, 1.0), layer="chew")
    head(c, 0, down=0.0, tilt=0.0, turn=0.0, layer="chew")
    c.k("cheek_L", 0, scale=(1, 1, 1), layer="chew")
    c.k("cheek_R", 0, scale=(1, 1, 1), layer="chew")
    lids(c, 54, shape=OPEN, up=0.1, i="const")
    mouth(c, 54, shape=POUT, open_=0.0, i="const")
    body(c, 54, z=0.0, layer="gulp")
    body(c, 57, z=-0.008, layer="gulp")
    body(c, 63, z=0.006, layer="gulp")
    body(c, 70, z=0.0, layer="gulp")
    body(c, 0, z=0.0, layer="gulp")
    squash_track(c, [(0, 1.0, "ease"), (57, 0.96, "ease"), (63, 1.04, "ease"), (70, 1.0, "ease"),
                     (73, 1.03, "snap"), (77, 1.0, "ease")])
    fx(c, 60, glint=0.0)
    fx(c, 62, glint=0.8, i="snap")
    fx(c, 70, glint=0.1)
    hands_on_hips(c, 62)
    tail_mood(c, 62, "proud")
    smug(c, 62)
    # the burp: a jolt, eyes wide, then a look away as if someone else did it
    mouth(c, 72, shape=O, open_=0.5, i="const")
    lids(c, 72, shape=WIDE, up=0.0, i="const")
    ears(c, 72, "up")
    ears(c, 73, "perk", i="snap")
    ears(c, 80, "smug")
    gaze(c, 72, 0.0, 0.0)
    gaze(c, 76, -0.7, 0.3, i="snap")
    lids(c, 76, shape=OPEN, up=0.4, low=0.1, brow=-6.0, i="const")
    mouth(c, 76, shape=SMILE, open_=0.0, width=0.3, i="const")
    fx(c, 76, blush=0.6)
    fx(c, 84, blush=0.3)
    mood(c, 62, mode=PROUD, swish=0.5)
    follow(c, tail_gain=0.8, ear_gain=0.8, limb_gain=0.3)
    return c


def play_marble():
    c = Clip("play_marble", 120, False, 2, "L S M",
             "The marble: stalks it, wiggles, bats it (bat), it rolls round behind; it pops up and balances on its "
             "head (on_loop), eyes crossed up at it, arms out; it drops (drop), a pounce that misses, and it "
             "chases off after it (chase)")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    B = crouch_pose(c, 6, depth=0.7, lean=16.0, head_down=-18.0, paws=False, tail_="level")
    osc(c, "cog", "rot", 1, 4.0, 2, f0=6, f1=11, layer="wiggle")
    c.k("cog", 0, rot=(0, 0, 0), layer="wiggle")
    c.k("cog", 12, rot=(0, 0, 0), layer="wiggle")
    arm_to(c, "L", 6, (0.20, -0.30, 0.20), root=shoulder(0.06, 0.0, 0.0), curl=-20.0, body=B)
    arm_to(c, "L", 13, (0.33, -0.30, 0.08), root=shoulder(0.07, -0.02, 0.0), curl=-50.0, body=B, i="snap")
    arm(c, "L", 22, raise_=10.0)
    arm(c, "R", 0)
    body(c, 16, lean=0.0, z=0.0, y=0.0)
    head(c, 16, down=0.0)
    look(c, 18, -0.6, 0.0, turn=-20.0)
    look(c, 30, 0.6, 0.2, turn=20.0)
    look(c, 42, 0.0, 0.9, turn=0.0)
    # balancing the marble on its head: eyes crossed up, arms out, a wobble
    head(c, 46, down=-10.0, layer="look")
    for f, t in ((50, -6.0), (56, 6.0), (62, -8.0), (68, 7.0), (74, -4.0)):
        body(c, f, tilt=t, i="smooth")
        head(c, f + 1, tilt=-t * 1.2, i="smooth")
    arms(c, 48, raise_=70.0, hand=20.0)
    osc(c, "arm_L_01", "rot", 1, -10.0, 12, f0=50, f1=74, layer="bal")
    osc(c, "arm_R_01", "rot", 1, -10.0, 12, f0=50, f1=74, layer="bal", phase=1.0)
    c.k("arm_L_01", 0, rot=(0, 0, 0), layer="bal")
    c.k("arm_R_01", 0, rot=(0, 0, 0), layer="bal")
    gaze(c, 48, 0.0, 1.0)
    lids(c, 48, up=0.0, low=0.2, brow=6.0)
    mouth(c, 48, shape=O, open_=0.2, i="const")
    tail_mood(c, 50, "question")
    tail_swish(c, 50, 76, amp=14.0, period=12)
    # it drops: a pounce at it that comes up empty
    body(c, 76, tilt=0.0)
    head(c, 77, tilt=0.0, down=14.0, i="snap")
    gaze(c, 77, 0.3, -0.8, i="snap")
    lids(c, 77, shape=WIDE, up=0.0, i="const")
    mouth(c, 77, shape=O, open_=0.5, i="const")
    arms(c, 78, raise_=0.0)
    B2 = crouch_pose(c, 84, depth=0.8, lean=20.0, head_down=-10.0, paws=False, tail_="level")
    jump(c, 88, 93, 98, 0.12)
    body(c, 93, lean=10.0, tilt=20.0, x=0.06, z=0.0, y=0.0)
    for side in ("L", "R"):
        arm_to(c, side, 93, (0.30, -0.24, 0.40), root=shoulder(0.04, 0.03, 0.0), curl=-20.0)
    paws_down(c, 98, dict(lean=18.0, z=-0.06), spread=0.16)
    body(c, 98, lean=18.0, tilt=0.0, z=-0.06, x=0.0, i="out")
    plant_both(c, 90, w=1.0)
    plant_both(c, 92, w=0.0)
    plant_both(c, 96, w=0.0)
    plant_both(c, 97, w=1.0)
    head(c, 100, down=10.0, turn=10.0)
    keen(c, 84, 0.3, -0.5)
    lids(c, 100, up=0.3, low=0.0, shape=OPEN, i="const")
    mouth(c, 100, shape=POUT, open_=0.0, i="const")
    gaze(c, 102, 0.8, -0.2, i="snap")
    # off after it
    body(c, 106, lean=6.0, tilt=12.0, z=0.0, x=0.03)
    body(c, 120, lean=4.0, tilt=10.0, x=0.03)
    arms(c, 106, raise_=20.0, fwd=20.0)
    arms(c, 120, raise_=10.0, fwd=20.0)
    head(c, 106, down=-4.0, turn=16.0)
    tail_mood(c, 106, "swish")
    ears(c, 104, "perk")
    smug(c, 108, side_glance=0.8)
    lids(c, 108, up=0.0, low=0.1, shape=OPEN, brow=-6.0)
    mouth(c, 108, shape=OPEN_SMILE, open_=0.4, width=0.5, i="const")
    mood(c, 6, mode=LASH, swish=0.6)
    mood(c, 48, mode=SWISH, swish=0.4)
    mood(c, 104, mode=SWISH, swish=0.8)
    follow(c, tail_gain=0.9, ear_gain=0.9, limb_gain=0.3)
    return c


def suds_hiccup():
    c = Clip("suds_hiccup", 48, False, 1, "S Q",
             "Two hiccups that jolt it off its feet, ears popping up, its tail bristling each time; it glares at "
             "its own tummy, then a little foam drops from its mouth and it wipes it off with a paw, unbothered")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    for f in (7, 18):
        squash(c, f - 1, 1.0)
        squash(c, f, 1.10, i="snap")
        squash(c, f + 3, 0.96)
        squash(c, f + 7, 1.0)
        hop(c, f - 1, 0.0)
        hop(c, f + 1, 0.035, i="out")
        hop(c, f + 5, 0.0, i="in")
        puff(c, f - 1, 0.0)
        puff(c, f, 0.8, i="snap")
        puff(c, f + 6, 0.0)
        ears(c, f - 1, "up")
        ears(c, f, "perk", i="snap", k=1.6)
        ears(c, f + 5, "up")
        lids(c, f, shape=WIDE, up=0.0, i="const")
        lids(c, f + 4, shape=OPEN, up=0.3, i="const")
        mouth(c, f, shape=O, open_=0.4, i="const")
        mouth(c, f + 4, shape=FLAT, open_=0.0, i="const")
    plant_both(c, 0, w=1.0)
    head(c, 26, down=26.0)
    head(c, 32, down=26.0)
    head(c, 38, down=0.0)
    gaze(c, 26, 0.0, -0.8)
    lids(c, 26, up=0.35, low=0.1, brow=-12.0, i="const")
    arm_to(c, "L", 34, (0.10, -0.33, 0.45), root=shoulder(0.08, 0.03, 0.03), curl=40.0)
    arm_to(c, "L", 38, (-0.02, -0.33, 0.45), root=shoulder(0.09, 0.03, 0.07), curl=40.0)
    arm(c, "L", 44, raise_=0.0)
    arm(c, "L", 0)
    mouth(c, 33, shape=O, open_=0.2, i="const")
    mouth(c, 38, shape=SMILE, open_=0.0, width=0.3, i="const")
    smug(c, 42, side_glance=-0.4)
    tail_mood(c, 7, "puffed", i="snap")
    tail_mood(c, 14, "rest")
    tail_mood(c, 18, "puffed", i="snap")
    tail_mood(c, 26, "rest")
    tail_mood(c, 42, "happy")
    mood(c, 8, mode=PUFFED, i="const")
    mood(c, 26, mode=RELAXED, i="const")
    follow(c, tail_gain=1.0, ear_gain=1.0, limb_gain=0.5)
    return c


def think_loop():
    c = Clip("think_loop", 90, True, 1, "S B M",
             "Thinking it over like a detective: a paw on its chin, the eyes up and to the side, the tail tip "
             "tapping, one ear then the other turning")
    stand(c)
    body(c, 0, tilt=-3.0, lean=-2.0)
    head(c, 0, tilt=-8.0, down=-6.0)
    head(c, 45, tilt=-10.0, down=-8.0, i="smooth")
    arm_to(c, "R", 0, (0.0, -0.31, 0.43), root=shoulder(0.08, 0.04, 0.05), curl=50.0, bend=-10.0)
    arm_to(c, "L", 0, (0.14, -0.27, 0.26), root=shoulder(0.06, 0.0, 0.03), curl=30.0)
    tail_mood(c, 0, "question")
    for f in (0, 15, 30, 45, 60, 75):
        c.k("tail_05", f, rot=(0, 0, 0), layer="tap", i="smooth")
        c.k("tail_05", f + 4, rot=(-14, 0, 6), layer="tap", i="smooth")
    ear(c, "L", 0, twist=0.0)
    ear(c, "L", 20, twist=20.0, out=4.0)
    ear(c, "L", 40, twist=0.0)
    ear(c, "R", 50, twist=0.0)
    ear(c, "R", 64, twist=-20.0, out=4.0)
    ear(c, "R", 84, twist=0.0)
    gaze(c, 0, -0.5, 0.6)
    gaze(c, 40, -0.6, 0.55, i="smooth")
    gaze(c, 60, -0.4, 0.65, i="smooth")
    lids(c, 0, up=0.25, low=0.15, shape=OPEN, brow=-6.0)
    blink(c, 66, base=0.25)
    mouth(c, 0, shape=POUT, open_=0.0, width=0.0)
    mouth(c, 45, shape=FLAT, open_=0.0, width=-0.2, i="smooth")
    fx(c, 0, blush=0.2, glint=0.0, shine=0.0)
    mood(c, 0, mode=SWISH, swish=0.2, puff_=0.0)
    follow(c, tail_gain=0.5, ear_gain=0.5, limb_gain=0.0)
    return c


def proud_bubble():
    c = Clip("proud_bubble", 54, False, 1, "S Q M",
             "Done! A hop up into its victory pose: one paw punched high, the other on its hip, chest out, chin up, "
             "eyes shut in pride, the tail shooting straight up and curling over; two pumps of the fist, a glint "
             "sweeping its fur, a sparkle; a satisfied nod")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    squash_track(c, [(0, 1.0, "ease"), (4, 0.92, "ease"), (8, 1.1, "snap"), (14, 0.94, "out"), (18, 1.05, "ease"),
                     (24, 1.0, "ease"), (29, 1.04, "snap"), (32, 1.0, "ease"), (37, 1.04, "snap"), (40, 1.0, "ease")])
    jump(c, 6, 9, 13, 0.08)
    plant_both(c, 6, w=1.0)
    plant_both(c, 8, w=0.0)
    plant_both(c, 12, w=0.0)
    plant_both(c, 13, w=1.0)
    body(c, 4, z=-0.01)
    body(c, 14, lean=-7.0, tilt=-5.0, z=0.0)
    body(c, 46, lean=-6.0, tilt=-4.0)
    body(c, 54, lean=-3.0, tilt=0.0)
    # the fist punched up, not out: the shoulder slid up the body as far as it goes and the little arm at full
    # stretch, steep beside the head, so it reads as a raised fist and not a wave sideways
    up = (0.35, -0.14, 0.70)
    low = (0.33, -0.15, 0.62)
    kw = dict(root=shoulder(0.02, 0.16, -0.03), curl=70.0, bend=10.0, clamp=True)
    arm(c, "L", 4, raise_=-10.0)
    arm_to(c, "L", 9, up, i="snap", **kw)
    for f in (26, 34):
        arm_to(c, "L", f, low, **kw)
        arm_to(c, "L", f + 3, up, i="out", **kw)
    arm_to(c, "L", 44, up, **kw)
    arm(c, "L", 52, raise_=0.0)
    arm(c, "R", 4, raise_=-10.0)
    arm_to(c, "R", 12, (0.292, -0.110, 0.238), root=shoulder(0.0, 0.0, 0.0), bend=30.0, curl=-40.0)
    arm_to(c, "R", 46, (0.292, -0.110, 0.238), root=shoulder(0.0, 0.0, 0.0), bend=30.0, curl=-40.0)
    arm(c, "R", 54, raise_=0.0)
    head(c, 12, down=-11.0, tilt=8.0)
    head(c, 44, down=-10.0, tilt=8.0)
    head(c, 47, down=6.0, tilt=0.0, i="snap")
    head(c, 52, down=-8.0)
    tail_mood(c, 8, "puffed", i="snap")
    tail_mood(c, 20, "proud")
    tail_mood(c, 54, "proud")
    osc(c, "tail_05", "rot", 0, 12.0, 8, f0=20, f1=44, layer="tip")
    c.k("tail_05", 0, rot=(0, 0, 0), layer="tip")
    ears(c, 9, "perk", i="snap")
    ears(c, 20, "smug")
    lids(c, 12, up=0.0, shape=HAPPY, brow=-4.0, i="const")
    lids(c, 46, shape=OPEN, up=0.3, low=0.1, i="const")
    mouth(c, 8, shape=OPEN_SMILE, open_=0.6, width=0.6, i="const")
    mouth(c, 20, shape=SMILE, open_=0.0, width=0.9, i="const")
    fx(c, 0, glint=0.0)
    fx(c, 20, glint=1.0, i="linear")
    fx(c, 34, glint=1.99, i="linear")
    fx(c, 35, glint=0.3, i="const")
    fx(c, 54, glint=0.0, blush=0.3)
    mood(c, 9, mode=PROUD, swish=0.3)
    c.event("sparkle", 31)
    follow(c, tail_gain=0.9, ear_gain=0.8, limb_gain=0.0)
    return c


def sad_droop():
    c = Clip("sad_droop", 45, False, 1, "S B M",
             "Its pride takes a knock: the ears droop out flat, the tail sinks to the floor, the head hangs, a sigh "
             "that shrinks it; wet eyes, a pout (holds its last frame)", hold_last=True)
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    body(c, 10, lean=4.0, z=-0.01)
    body(c, 24, lean=8.0, z=-0.02)
    body(c, 44, lean=7.0, z=-0.02)
    squash_track(c, [(0, 1.0, "ease"), (8, 1.03, "ease"), (22, 0.95, "ease"), (44, 0.96, "ease")])
    head(c, 12, down=12.0, tilt=-4.0)
    head(c, 30, down=20.0, tilt=-6.0)
    head(c, 44, down=18.0, tilt=-6.0)
    arms(c, 14, raise_=-8.0, fwd=6.0, hand=-10.0)
    arms(c, 44, raise_=-10.0, fwd=10.0, hand=-14.0)
    ears(c, 10, "droop", k=0.6)
    ears(c, 30, "droop")
    ears(c, 44, "droop")
    tail_mood(c, 14, "low")
    tail_mood(c, 44, "low")
    lids(c, 12, up=0.35, low=0.1, brow=10.0)
    lids(c, 44, up=0.4, low=0.12, brow=12.0)
    gaze(c, 12, 0.0, -0.4, wet=0.0)
    gaze(c, 30, 0.0, -0.3, wet=0.9)
    gaze(c, 44, 0.0, -0.3, wet=1.0)
    mouth(c, 10, shape=POUT, open_=0.0, width=-0.2, i="const")
    mouth(c, 30, shape=SMILE, open_=0.0, width=-0.8, i="const")
    whiskers(c, 20, up=-10.0)
    whiskers(c, 44, up=-10.0)
    mood(c, 14, mode=LOW, swish=0.0)
    follow(c, tail_gain=0.6, ear_gain=0.6, limb_gain=0.3)
    return c


def nudge_knock():
    c = Clip("nudge_knock", 30, False, 1, "L S R",
             "Taps on the glass at you: leans in, two quick taps of its paw (knock), a look that says well?")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    body(c, 6, lean=10.0)
    body(c, 24, lean=6.0)
    body(c, 30, lean=0.0)
    head(c, 8, down=-6.0, tilt=10.0)
    head(c, 30, down=0.0, tilt=0.0)
    arm(c, "L", 0)
    for f in (15, 19):
        arm_to(c, "L", f - 3, (0.15, -0.36, 0.45), root=shoulder(0.10, 0.04, 0.03), curl=-60.0, bend=-20.0)
        arm_to(c, "L", f, (0.15, -0.40, 0.44), root=shoulder(0.10, 0.04, 0.03), curl=-70.0, bend=-20.0, i="snap")
    arm_to(c, "L", 23, (0.16, -0.36, 0.45), root=shoulder(0.10, 0.04, 0.03), curl=-60.0, bend=-20.0)
    arm(c, "L", 30)
    tail_mood(c, 10, "swish")
    tail_mood(c, 30, "rest")
    ears(c, 8, "perk")
    ears(c, 30, "up")
    lids(c, 8, up=0.25, brow=-8.0)
    lids(c, 30, up=0.1, brow=-2.0)
    mouth(c, 8, shape=FLAT, width=-0.1, i="const")
    mouth(c, 24, shape=SMILE, width=0.3, i="const")
    gaze(c, 6, 0.0, 0.1)
    mood(c, 10, mode=SWISH, swish=0.6)
    follow(c, tail_gain=0.8, ear_gain=0.8, limb_gain=0.2)
    return c


def surprised_pop():
    c = Clip("surprised_pop", 24, False, 1, "S Q M",
             "A cat's startle: straight up off the floor (jump) with its back arched, tail and fur bristling, ears "
             "flat, eyes huge; down again (land), and a quick 'that did not happen' smile")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    squash_track(c, [(0, 1.0, "ease"), (2, 0.9, "snap"), (4, 1.12, "snap"), (10, 1.06, "ease"), (12, 0.9, "out"),
                     (16, 1.03, "ease"), (20, 1.0, "ease")])
    jump(c, 3, 7, 12, 0.13)
    plant_both(c, 3, w=1.0)
    plant_both(c, 5, w=0.0)
    plant_both(c, 11, w=0.0)
    legs(c, 3)
    plant_both(c, 12, w=1.0)
    body(c, 3, lean=-10.0, i="snap")
    body(c, 10, lean=-4.0)
    body(c, 14, lean=4.0)
    body(c, 22, lean=0.0)
    legs(c, 4, out=14.0, foot_up=-30.0, i="snap")
    legs(c, 11, out=0.0, foot_up=0.0)
    arms(c, 3, raise_=95.0, fwd=10.0, hand=20.0, i="snap")
    arms(c, 12, raise_=20.0)
    arms(c, 20, raise_=0.0)
    puff(c, 0, 0.0)
    puff(c, 3, 1.0, i="snap")
    puff(c, 18, 0.0)
    tail_mood(c, 3, "puffed", i="snap")
    tail_mood(c, 16, "happy")
    ears(c, 2, "flat", i="snap")
    ears(c, 14, "up")
    lids(c, 2, shape=WIDE, up=0.0, i="const")
    lids(c, 15, shape=OPEN, up=0.3, low=0.1, brow=-6.0, i="const")
    mouth(c, 2, shape=O, open_=0.8, i="const")
    mouth(c, 15, shape=SMILE, open_=0.0, width=0.4, i="const")
    gaze(c, 2, 0.0, 0.0, pupil=0.6, i="snap")
    gaze(c, 15, -0.5, 0.1, pupil=1.0)
    whiskers(c, 2, up=20.0, fwd=10.0, i="snap")
    whiskers(c, 14, up=0.0, fwd=0.0)
    mood(c, 2, mode=PUFFED, puff_=1.0, i="const")
    mood(c, 16, mode=RELAXED, puff_=0.0, i="const")
    follow(c, tail_gain=1.0, ear_gain=1.0, limb_gain=0.4)
    return c


def quiet_call_loop():
    c = Clip("quiet_call_loop", 120, True, 2, "L B",
             "On a call: sitting still and good, the tail wrapped round its feet, slow blinks; only its tail tip "
             "and an ear move")
    sit(c, 0, lean=-3.0)
    for side in ("L", "R"):
        arm_to(c, side, 0, (0.15, -0.27, 0.16), root=shoulder(0.04, -0.01, 0.0), curl=-20.0, bend=-20.0)
    tail_mood(c, 0, "wrap")
    osc(c, "tail_05", "rot", 2, 7.0, 60, layer="tip")
    ear_flick(c, "L", 70, amp=12.0)
    ear(c, "L", 0, layer="flick")
    lids(c, 0, up=0.3, low=0.08, shape=OPEN, brow=0.0)
    blink(c, 30, base=0.3, dur=10)
    blink(c, 96, base=0.3, dur=10)
    gaze(c, 0, 0.0, -0.1)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.1)
    fx(c, 0, blush=0.2, glint=0.0, shine=0.0)
    mood(c, 0, mode=WRAPPED, swish=0.1, puff_=0.0)
    return c


def focus_loop():
    c = Clip("focus_loop", 180, True, 1, "B",
             "Focus: sitting tucked like a loaf of bread, paws in, tail round its feet, eyes half shut; a breath "
             "now and then, one ear flick")
    sit(c, 0, lean=2.0)
    for side in ("L", "R"):
        arm_to(c, side, 0, (0.10, -0.27, 0.15), root=shoulder(0.05, -0.02, 0.02), curl=40.0, bend=-20.0)
    tail_mood(c, 0, "wrap")
    for f0 in (0, 90):
        squash(c, f0, 1.0, i="smooth")
        squash(c, f0 + 40, 1.018, i="smooth")
    ear_flick(c, "R", 120, amp=12.0)
    ear(c, "R", 0, layer="flick")
    ears(c, 0, "smug", k=0.6)
    lids(c, 0, up=0.5, low=0.1, shape=OPEN, brow=0.0)
    blink(c, 60, base=0.5, dur=12)
    gaze(c, 0, 0.0, -0.2)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.0)
    fx(c, 0, blush=0.15, glint=0.0, shine=0.0)
    mood(c, 0, mode=WRAPPED, swish=0.0, puff_=0.0)
    return c


def recolor_wash():
    c = Clip("recolor_wash", 48, False, 2, "S M",
             "A new coat: a pop, the colour sweeping over it, then a big wet-cat shake from its ears to its tail "
             "(shake), the fur fluffed up, and a pleased look down at itself")
    stand(c)
    rest_face(c)
    tail_mood(c, 0, "rest")
    squash_track(c, [(0, 1.0, "ease"), (12, 0.94, "ease"), (14, 1.06, "snap"), (18, 1.0, "ease"),
                     (36, 1.04, "ease"), (44, 1.0, "ease")])
    lids(c, 12, shape=CLOSED, up=1.0, i="const")
    lids(c, 20, shape=CLOSED, up=1.0, i="const")
    osc(c, "cog", "rot", 2, 14.0, 4, f0=22, f1=36, env=decay(22, 16), layer="shake")
    osc(c, "crown", "rot", 2, 20.0, 4, f0=21, f1=35, env=decay(21, 16), layer="shake")
    for b in ("cog", "crown"):
        c.k(b, 0, rot=(0, 0, 0), layer="shake")
    for f, mood_ in ((22, "swish"), (26, "puffed"), (30, "swish"), (36, "happy")):
        tail_mood(c, f, mood_, i="smooth")
    ears(c, 20, "flat", k=0.4)
    ears(c, 36, "up")
    puff(c, 0, 0.0)
    puff(c, 30, 0.6)
    puff(c, 44, 0.0)
    lids(c, 36, shape=OPEN, up=0.2, i="const")
    head(c, 38, down=18.0)
    head(c, 48, down=0.0)
    gaze(c, 38, 0.2, -0.7)
    gaze(c, 46, 0.0, 0.0)
    mouth(c, 12, shape=O, open_=0.3, i="const")
    mouth(c, 22, shape=FLAT, open_=0.0, i="const")
    mouth(c, 38, shape=SMILE, width=0.6, i="const")
    fx(c, 14, glint=1.0, i="linear")
    fx(c, 24, glint=1.99, i="linear")
    fx(c, 25, glint=0.0, i="const")
    fx(c, 40, blush=0.5)
    fx(c, 48, blush=0.2)
    mood(c, 22, mode=PUFFED, puff_=0.6, i="const")
    mood(c, 36, mode=RELAXED, puff_=0.0, i="const")
    follow(c, tail_gain=1.2, ear_gain=1.4, limb_gain=0.6)
    return c


CORE = [idle_breathe, idle_lookaround, walk_waddle, roll_loop, dizzy, sleep_enter, sleep_loop, sleepy_yawn,
        pet_loop, grabbed_kick, grabbed_dangle, fall_tumble, land_bounce, cling_wall_loop, wall_hop_down,
        hang_top_loop, hang_snap_drop, chase_hoop_jump, eat_berry, play_marble, suds_hiccup, think_loop,
        proud_bubble, sad_droop, nudge_knock, surprised_pop, dance_loop, quiet_call_loop, focus_loop,
        recolor_wash]
