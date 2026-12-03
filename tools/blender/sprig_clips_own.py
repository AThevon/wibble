"""The clips only Sprig has: turning to the light, basking, blooming, drooping and perking up, its morning
stretch, its pollen sneeze, shaking its leaves out, waving a leaf, hugging its rim when held, a parachute fall
and a plop landing, folding its leaves tighter asleep; and the slots the engine already plays where an asset has
them (fall_brace, wake_up; its watch_glance is in sprig_clips_play)."""

import math

from sprig_clips import (bloom_grow, CLOSED, FLAT, HAPPY, O, OPEN, OPEN_SMILE, POUT, SMILE, SPARKLE, WIDE, WOBBLY, YAWN,
                         arm, arm_to, arms_up, asleep_face, blink, bloom, bloom_pop, body, bud, bud_closed, fingers,
                         follow, front, fx, gaze, hand_to_cheek, hands, hands_on_rim, head, hop, joy, jump,
                         lean_light, leaf, leaf_flap, leaf_pose, leaf_shiver, leg, legs, lids, look, mouth, nod, osc,
                         own_clip, plant_both, relaxed_arms, rest_face, shoulder, shoulder_at, squash, squash_track,
                         stand, stem, step_up, sunny, tiptoe, tucked_arms, wave_hand, worried)
from sprig_clips_core import held_pose, idle_start, sit, sleep_pose


# ================================================================ the slots the engine already plays
def fall_brace():
    c = own_clip("fall_brace", 8, False, 1, "S",
                 "The floor rushing up: the legs reaching down, the arms out, the leaves flung up, eyes squeezed "
                 "(holds its last frame)", hold_last=True)
    rest_face(c)
    plant_both(c, 0, w=0.0)
    legs(c, 0)
    legs(c, 6, kick=-6.0, out=10.0, lift=-0.01, foot_up=10.0)
    arms_up(c, 0, k=0.0)
    for side in ("L", "R"):
        arm(c, side, 6, raise_=32.0, fwd=18.0, elbow=34.0, wrist=14.0, i="out")    # out and down, ready to land
        fingers(c, side, 6, "spread")
    leaf_pose(c, 0, "rest")
    leaf_pose(c, 6, "fan", k=0.8, i="out")
    lean_light(c, 4, 0.0, 0.0, held=1.0)
    squash(c, 6, 1.04, i="out")
    lids(c, 4, up=1.0, shape=CLOSED, tilt=8.0)
    mouth(c, 4, shape=WOBBLY, open_=0.3, width=-0.2)
    follow(c, plant=0.5, leaves_=0.4, limbs=0.0)
    return c


def wake_up():
    c = own_clip("wake_up", 84, False, 1, "S B F",
                 "Waking from its sleep (sleep_loop's pose, sitting, the leaves folded): its eyes flutter open, a big "
                 "yawn; its leaves unfold one after the other and stretch wide like a plant greeting the morning, "
                 "the bud lifting; it gets up onto its feet with a little hop and a happy squeak, ready")
    rest_face(c)
    sleep_pose(c, 0)
    asleep_face(c, 0)
    lids(c, 10, up=1.0, shape=CLOSED)
    lids(c, 13, up=0.5, low=0.1, shape=OPEN)
    lids(c, 15, up=1.0, shape=CLOSED)
    lids(c, 19, up=0.35, low=0.1, shape=OPEN)
    mouth(c, 20, shape=YAWN, open_=0.85, i="out")
    lids(c, 21, up=1.0, shape=CLOSED, tilt=-4.0)
    mouth(c, 34, shape=SMILE, open_=0.0, width=0.5)
    lids(c, 34, up=0.15, low=0.05, shape=OPEN, tilt=0.0)
    head(c, 20, down=-10.0)
    # the leaves unfold one after the other, stretching wide
    leaf(c, "R", 20, 58, -4, -6)
    leaf(c, "R", 31, -12, 12, 20, i="out")
    leaf(c, "L", 28, 58, -4, -6)
    leaf(c, "L", 39, 2, 12, 16, i="out")
    leaf(c, "B", 35, 34, 0, 0)
    leaf(c, "B", 45, -4, 0, 0, i="out")
    stem(c, 30, lean=-6.0)
    bud(c, 30, nod=-10.0)
    lean_light(c, 22, 0.0, 0.0, held=0.0)
    for side in ("L", "R"):
        # up from its front, elbows bent, as it yawns: never swept out level
        arm(c, side, 13, raise_=34.0, fwd=50.0, elbow=100.0, wrist=-14.0)
        arm(c, side, 22, raise_=150.0, fwd=10.0, elbow=24.0, wrist=0.0)
        arm(c, side, 30, raise_=146.0, fwd=14.0, elbow=34.0, wrist=0.0)
        # down by its front, elbows bent, to push itself up: never swept out level
        arm(c, side, 40, raise_=40.0, fwd=46.0, elbow=92.0, wrist=10.0)
        fingers(c, side, 22, "spread")
        fingers(c, side, 40, "relaxed")
    # up onto its feet with a hop
    sit(c, 40)
    body(c, 48, z=-0.03, lean=6.0, tilt=0.0)
    plant_both(c, 40, w=0.0)
    plant_both(c, 50, w=1.0, off=(0, 0, 0))
    legs(c, 46)
    body(c, 52, z=0.0, lean=-2.0)
    jump(c, 52, 56, 60, 0.04)
    plant_both(c, 52, w=1.0)
    plant_both(c, 53, w=0.0)
    plant_both(c, 59, w=0.0)
    plant_both(c, 60, w=1.0, off=(0, 0, 0))
    body(c, 62, lean=0.0)
    squash_track(c, [(0, 1.0, "ease"), (50, 0.96, "ease"), (53, 1.05, "out"), (60, 0.95, "out"), (66, 1.0, "ease")])
    relaxed_arms(c, 54)
    head(c, 50, down=0.0)
    leaf_pose(c, 50, {"L": (0, 8, 10), "R": (-6, 8, 14), "B": (0, 0, 0)})     # still open from the stretch
    leaf_pose(c, 56, "perky", k=0.5, i="out")
    leaf_pose(c, 70, "rest")
    stem(c, 50)
    bud(c, 52, nod=0.0)
    joy(c, 52)
    sunny(c, 72)
    fx(c, 52, blush=0.35)
    fx(c, 80, blush=0.12)
    c.event("squeak", 52)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.4)
    return c


# ================================================================ the light
BASK = dict(dx=0.6, dy=0.8)
# basking leaves: the two side ones opened out wide and level, their faces turned up to the light; the back one up
# behind them, open
BASK_LEAVES = {"L": (2, 6, 30), "R": (-38, 4, 26), "B": (-6, 0, 10)}


def bask_body(c, f, i="ease", k=1.0, sway=0.0):
    """Basking: the pot tipped back to face the light (up and toward screen right), its face up, the leaves spread
    open toward it, the mittens resting easy on its belly's sides."""
    body(c, f, lean=-1.5 * k, tilt=3.0 * k + 2.0 * sway, i=i)
    head(c, f, down=-4.0 * k, tilt=1.0 * k - sway, turn=6.0 * k, i=i)
    leaf_pose(c, f, BASK_LEAVES, k=k, i=i)
    lean_light(c, f, BASK["dx"] * (1.0 + 0.15 * sway), BASK["dy"], k=k, held=0.0, i=i)


def bask_loop():
    c = own_clip("bask_loop", 120, True, 1, "S B F",
                 "Basking in the light (the pointer resting near it, up toward screen right): its eyes closed and a "
                 "blissful smile, the pot tipped back to face it, its leaves spread wide and open toward it, the bud "
                 "and the stem leaning over, the sunlit glow on; a slow sway, a long contented breath")
    stand(c)
    for f, s in ((0, 0.0), (30, 1.0), (60, 0.0), (90, -1.0), (120, 0.0)):
        bask_body(c, f, i="smooth", sway=s)
    for side in ("L", "R"):
        arm(c, side, 0, raise_=4.0, fwd=14.0, elbow=40.0, wrist=10.0)
        arm(c, side, 120, raise_=4.0, fwd=14.0, elbow=40.0, wrist=10.0)
    hands(c, 0, "relaxed")
    squash_track(c, [(0, 1.0, "smooth"), (50, 1.018, "smooth"), (90, 0.998, "smooth"), (120, 1.0, "smooth")])
    for f, b in ((0, 0.0), (50, 1.0), (90, -0.3), (120, 0.0)):
        leaf_pose(c, f, {"L": (5 * b, 2 * b, 4 * b), "R": (5 * b, 2 * b, 4 * b), "B": (3 * b, 0, 0)}, i="smooth",
                  layer="breath")
    bask_face(c, 0)
    mouth(c, 50, shape=SMILE, open_=0.0, width=0.9, i="smooth")
    mouth(c, 120, shape=SMILE, open_=0.0, width=0.75)
    fx(c, 0, blush=0.35, glow=0.8, wet=0.0)
    fx(c, 50, blush=0.42, glow=1.0, i="smooth")
    fx(c, 120, blush=0.35, glow=0.8)
    gaze(c, 0, 0.3, 0.6, pupil=1.0)
    follow(c, plant=0.6, leaves_=0.5, limbs=0.0)
    return c


def bask_face(c, f, i="ease"):
    mouth(c, f, shape=SMILE, open_=0.0, width=0.75, i=i)
    lids(c, f, up=1.0, low=0.0, shape=CLOSED, tilt=0.0, i=i)


def lean_to_light():
    c = own_clip("lean_to_light", 48, False, 1, "L S F",
                 "The light (the pointer) comes near, up toward screen right: its eyes find it, a delighted little "
                 "gasp, and it turns to it, the bud and the stem leaning over and the leaves turning their faces "
                 "toward it, opening; it ends tipped to it, ready to bask (holds its last frame)", hold_last=True)
    idle_start(c)
    gaze(c, 2, 0.6, 0.6, i="out")
    lids(c, 4, up=0.0, low=0.0, shape=WIDE)
    mouth(c, 4, shape=O, open_=0.3)
    gaze(c, 4, pupil=1.15)
    head(c, 8, down=-6.0, turn=8.0)
    leaf_pose(c, 6, "rest")
    leaf_pose(c, 10, "perky", k=1.0, i="out")
    lean_light(c, 6, 0.0, 0.0, held=0.0)
    lean_light(c, 22, 1.05, 0.55, held=0.0, i="out")
    lean_light(c, 30, 0.95, 0.6, held=0.0)
    lean_light(c, 46, BASK["dx"], BASK["dy"], held=0.0)
    body(c, 14, lean=-2.0, tilt=4.0, i="out")
    bask_body(c, 46)
    mouth(c, 16, shape=OPEN_SMILE, open_=0.35)
    lids(c, 16, up=0.0, low=0.15, shape=HAPPY)
    lids(c, 30, up=0.55, low=0.2, shape=HAPPY)
    lids(c, 42, up=1.0, low=0.0, shape=CLOSED)
    bask_face(c, 46)
    gaze(c, 46, 0.3, 0.6, pupil=1.0)
    fx(c, 20, blush=0.3, glow=0.4)
    fx(c, 46, blush=0.35, glow=0.8)
    for side in ("L", "R"):
        arm(c, side, 12, raise_=24.0, fwd=10.0, elbow=30.0, wrist=4.0)
        arm(c, side, 46, raise_=4.0, fwd=14.0, elbow=40.0, wrist=10.0)
    squash_track(c, [(0, 1.0, "ease"), (6, 1.03, "out"), (14, 1.0, "ease")])
    follow(c, plant=1.1, leaves_=1.1, limbs=0.3)
    return c


# ================================================================ blooming
def bloom_clip():
    c = own_clip("bloom", 150, False, 1, "S Q B",
                 "A task done (a timer, an agent): its bud swells and trembles, it rises proudly onto its toes and "
                 "the bud pops open into a flower with a little burst of petals and pollen (bloom_pop); it holds it "
                 "up proudly, beaming, its leaves spread wide and its mittens on its sides, a slow proud sway; then "
                 "the petals close back into a bud and it settles, content")
    idle_start(c)
    # the swell: a tremble of the bud, a breath in
    bud_closed(c, 0)
    for f in range(8, 30, 3):
        bud(c, f, tilt=4.0 * (1 if (f // 3) % 2 else -1), i="smooth", layer="tremble")
    bud(c, 0, tilt=0.0, layer="tremble")
    bud(c, 32, tilt=0.0, layer="tremble")
    squash_track(c, [(0, 1.0, "ease"), (24, 0.96, "ease"), (34, 1.06, "out"), (44, 1.02, "ease"),
                     (120, 1.02, "ease"), (138, 1.0, "ease")])
    tiptoe(c, 0, 0.0)
    tiptoe(c, 34, 14.0, i="out")
    tiptoe(c, 116, 14.0)
    tiptoe(c, 130, 0.0)
    lids(c, 20, up=0.6, low=0.2, shape=OPEN)
    mouth(c, 20, shape=O, open_=0.2, width=-0.2)
    gaze(c, 18, 0.0, 0.8)
    # the pop
    bloom_pop(c, 34, 112, 136, i_close="ease", grow=False)
    bloom_grow(c, 34, 112, 136, swell_from=6)
    stem(c, 30, lean=0.0)
    stem(c, 36, lean=-10.0, i="out")
    stem(c, 46, lean=-5.0)
    stem(c, 112, lean=-5.0)
    stem(c, 136, lean=0.0)
    head(c, 30, down=4.0)
    head(c, 36, down=-12.0, i="out")
    leaf_pose(c, 24, "rest")
    leaf_pose(c, 36, "spread", k=1.3, i="out")
    leaf_pose(c, 112, "spread", k=1.1)
    leaf_pose(c, 136, "rest")
    for side in ("L", "R"):
        arm(c, side, 36, raise_=40.0, fwd=6.0, elbow=30.0, wrist=0.0, i="out")
        fingers(c, side, 36, "spread")
    # proud: mittens on its sides, a slow sway
    for side in ("L", "R"):
        arm_to(c, side, 50, (0.30, -0.10, 0.27), root=shoulder(0.0, 0.0, 0.0), pole=(0.6, 0.4, 0.4),
               hand=(-0.55, 0.1, -0.6), thumb=(0.0, -1.0, 0.1), fingers_="relaxed")
        arm_to(c, side, 110, (0.30, -0.10, 0.27), root=shoulder(0.0, 0.0, 0.0), pole=(0.6, 0.4, 0.4),
               hand=(-0.55, 0.1, -0.6), thumb=(0.0, -1.0, 0.1), fingers_="relaxed")
    relaxed_arms(c, 128)
    for f, a in ((50, 1.0), (70, -1.0), (90, 1.0), (110, 0.0)):
        body(c, f, tilt=3.0 * a, turn=4.0 * a, i="smooth")
        head(c, f, down=-8.0, tilt=-2.0 * a, i="smooth")
    body(c, 128, tilt=0.0, turn=0.0)
    head(c, 128, down=0.0, tilt=0.0)
    joy(c, 36, open_=0.55)
    mouth(c, 56, shape=SMILE, open_=0.0, width=0.95)
    lids(c, 56, up=0.9, shape=HAPPY)
    lids(c, 100, up=0.9, shape=HAPPY)
    lids(c, 110, up=0.08, shape=OPEN)
    gaze(c, 110, 0.0, 0.1)
    lids(c, 130, up=0.0, shape=OPEN)
    mouth(c, 132, shape=SMILE, width=0.7)
    fx(c, 34, blush=0.15, glow=0.0)
    fx(c, 38, blush=0.6, glow=0.6, i="out")
    fx(c, 112, blush=0.45, glow=0.3)
    fx(c, 140, blush=0.15, glow=0.0)
    c.event("pollen", 37)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.3)
    return c


# ================================================================ droop and perk up
def droop_pose(c, f, i="ease"):
    """Wilting: the leaves hanging, the bud bowed, the pot slumped a little, tired half lids."""
    leaf_pose(c, f, "droop", k=1.0, i=i)
    stem(c, f, lean=16.0, tilt=8.0, i=i)
    bud(c, f, nod=40.0, tilt=12.0, i=i)
    head(c, f, down=8.0, tilt=3.0, i=i)
    body(c, f, lean=3.0, i=i)
    squash(c, f, 0.97, i=i)
    for side in ("L", "R"):
        arm(c, side, f, raise_=2.0, fwd=-2.0, elbow=8.0, wrist=6.0, i=i)
        fingers(c, side, f, "relaxed", i=i)
    lids(c, f, up=0.45, low=0.1, shape=OPEN, tilt=6.0, i=i)
    mouth(c, f, shape=FLAT, open_=0.0, width=-0.25, i=i)
    gaze(c, f, 0.0, -0.4, i=i)
    lean_light(c, f, 0.0, 0.0, held=1.0, i=i)


def droop():
    c = own_clip("droop", 60, False, 1, "S B",
                 "Ignored too long, or late at night: a long sigh and it wilts, its leaves sinking one after the "
                 "other until they hang, the bud bowing on its stem, the pot slumping; tired half lids (holds its "
                 "last frame, until something perks it up)", hold_last=True)
    idle_start(c)
    mouth(c, 6, shape=O, open_=0.25, width=-0.2)
    head(c, 10, down=-4.0)
    squash_track(c, [(0, 1.0, "ease"), (10, 1.02, "ease")])
    leaf(c, "L", 12, 0, 0, 0)
    leaf(c, "R", 18, 0, 0, 0)
    leaf(c, "B", 22, 0, 0, 0)
    leaf_pose(c, 6, "rest", layer="main")
    stem(c, 16)
    bud(c, 20)
    droop_pose(c, 50)
    leaf(c, "L", 40, -18, 8, -46)
    lean_light(c, 10, 0.0, 0.0, held=0.0)
    follow(c, plant=0.9, leaves_=0.9, limbs=0.3)
    return c


def perk_up():
    c = own_clip("perk_up", 45, False, 1, "S Q B",
                 "Out of its droop (the pointer near, a pat, water): its eyes pop open, it springs up, the leaves "
                 "shooting up past where they belong and bouncing back, the bud springing on its stem, a little hop "
                 "and a bright smile")
    rest_face(c)
    stand(c)
    droop_pose(c, 0)
    lids(c, 4, up=0.0, low=0.0, shape=WIDE)
    gaze(c, 4, 0.0, 0.2, pupil=1.2)
    mouth(c, 4, shape=O, open_=0.35)
    leaf_pose(c, 6, "droop", k=1.0)
    leaf_pose(c, 12, "fan", k=0.9, i="out")
    leaf_pose(c, 19, "droop", k=0.15)
    leaf_pose(c, 25, "perky", k=1.1)
    leaf_pose(c, 34, "rest")
    stem(c, 6, lean=16.0, tilt=8.0)
    stem(c, 12, lean=-8.0, tilt=-3.0, i="out")
    stem(c, 22, lean=2.0)
    stem(c, 30)
    bud(c, 6, nod=40.0, tilt=12.0)
    bud(c, 12, nod=-16.0, tilt=-4.0, i="out")
    bud(c, 22, nod=4.0)
    bud(c, 30, nod=0.0, tilt=0.0)
    head(c, 8, down=-6.0, tilt=0.0, i="out")
    head(c, 24, down=0.0)
    body(c, 8, lean=-2.0, i="out")
    body(c, 20, lean=0.0)
    squash_track(c, [(0, 0.97, "ease"), (8, 1.06, "out"), (14, 0.97, "ease"), (20, 1.02, "ease"), (26, 1.0, "ease")])
    jump(c, 9, 12, 16, 0.035)
    plant_both(c, 8, w=1.0)
    plant_both(c, 10, w=0.0)
    plant_both(c, 15, w=0.0)
    plant_both(c, 16, w=1.0, off=(0, 0, 0))
    for side in ("L", "R"):
        arm(c, side, 10, raise_=50.0, fwd=8.0, elbow=20.0, wrist=0.0, i="out")
    relaxed_arms(c, 24)
    joy(c, 12)
    sunny(c, 36)
    fx(c, 12, blush=0.4)
    fx(c, 40, blush=0.12)
    lean_light(c, 8, 0.0, 0.0, held=0.0)
    follow(c, plant=1.2, leaves_=1.3, limbs=0.4)
    return c


# ================================================================ its own antics
def stretch_blade(c, nm, f0, f1, f2, f3, k=1.0):
    """A leaf's blade stretched out long from f1 to f2 (on its grow layer), back to its size by f3."""
    b = "leaf_%s_02" % nm
    if not any(t[0] == b and t[1] == "grow" for t in c.tracks):
        c.k(b, 0, lscale=(1.0, 1.0, 1.0), layer="grow")
    c.k(b, f0, lscale=(1.0, 1.0, 1.0), layer="grow")
    c.k(b, f1, lscale=(1.0, 1.0 + 0.16 * k, 1.0), i="out", layer="grow")
    c.k(b, f2, lscale=(1.0, 1.0 + 0.14 * k, 1.0), layer="grow")
    c.k(b, f3, lscale=(1.0, 1.0, 1.0), layer="grow")


def morning_stretch():
    c = own_clip("morning_stretch", 75, False, 2, "S B F",
                 "A morning stretch, a plant's: the pot leaning away, one leaf stretches out wide and long, its face "
                 "to you, and trembles, then the other the same, then the back one up tall, the bud reaching up on "
                 "its stem; a yawn, both mittens up from its front, elbows soft, and it settles with a happy shiver "
                 "of its leaves")
    idle_start(c)
    # the leaf on screen right, out wide and trembling, the pot leaning away from it
    leaf(c, "L", 4, 0, 0, 0)
    leaf(c, "L", 14, 6, 4, 34, i="out")
    leaf(c, "L", 26, 4, 6, 36)
    leaf(c, "L", 34, 2, 2, 14)
    stretch_blade(c, "L", 4, 14, 26, 34)
    osc(c, "leaf_L_02", "rot", 1, 4.0, 4, f0=14, f1=26, layer="tremble")
    body(c, 14, tilt=-5.0, turn=-4.0)
    head(c, 14, tilt=4.0)
    gaze(c, 10, 0.6, 0.3)
    # then the one on screen left
    leaf(c, "R", 18, 0, 0, 0)
    leaf(c, "R", 28, 6, 4, 34, i="out")
    leaf(c, "R", 38, 4, 6, 36)
    stretch_blade(c, "R", 18, 28, 38, 41)
    osc(c, "leaf_R_02", "rot", 1, 4.0, 4, f0=28, f1=40, layer="tremble")
    body(c, 28, tilt=5.0, turn=4.0)
    head(c, 28, tilt=-4.0)
    gaze(c, 24, -0.6, 0.3)
    # then the back one up tall, the bud reaching up, the mittens up from its front
    leaf(c, "B", 32, 0, 0, 0)
    leaf(c, "B", 44, 26, 0, 0, i="out")
    # the peak: all three out wide and flat at once, the back one up tall, held a beat, then back
    leaf(c, "L", 46, 8, 0, 38, i="out")
    leaf(c, "R", 46, 8, 0, 38, i="out")
    leaf(c, "L", 52, 6, 2, 36)
    leaf(c, "R", 52, 6, 2, 36)
    leaf(c, "B", 52, 24, 0, 0)
    leaf_pose(c, 62, "rest")
    for nm in ("L", "R", "B"):
        stretch_blade(c, nm, 42, 46, 52, 60, k=1.0 if nm != "B" else 0.8)
    stem(c, 34, lean=0.0)
    stem(c, 46, lean=-7.0)
    stem(c, 56)
    bud(c, 34, nod=0.0)
    bud(c, 46, nod=-16.0)
    bud(c, 56, nod=0.0)
    body(c, 42, tilt=0.0, turn=0.0, lean=-3.0)
    body(c, 56, tilt=0.0, turn=0.0, lean=0.0)
    head(c, 42, tilt=0.0, down=-10.0)
    head(c, 58, down=0.0)
    gaze(c, 40, 0.0, 0.5)
    gaze(c, 58, 0.0, 0.0)
    for side in ("L", "R"):
        arm(c, side, 36, raise_=30.0, fwd=46.0, elbow=70.0, wrist=10.0)
        arm(c, side, 46, raise_=118.0, fwd=14.0, elbow=30.0, wrist=-6.0, i="out")
        arm(c, side, 51, raise_=114.0, fwd=14.0, elbow=34.0, wrist=-6.0)
        arm(c, side, 56, raise_=40.0, fwd=36.0, elbow=60.0, wrist=8.0)
        fingers(c, side, 36, "relaxed")
        fingers(c, side, 46, "spread")
    relaxed_arms(c, 62)
    tiptoe(c, 0, 0.0)
    tiptoe(c, 36, 0.0)
    tiptoe(c, 46, 14.0)
    tiptoe(c, 54, 0.0)
    squash_track(c, [(0, 1.0, "ease"), (36, 1.0, "ease"), (46, 1.05, "ease"), (54, 0.98, "ease"), (60, 1.0, "ease")])
    lids(c, 12, up=0.6, low=0.1, shape=OPEN)
    lids(c, 40, up=1.0, shape=CLOSED)
    mouth(c, 16, shape=FLAT, width=-0.2)
    mouth(c, 40, shape=YAWN, open_=0.7)
    mouth(c, 54, shape=SMILE, width=0.6)
    lids(c, 56, up=0.9, shape=HAPPY)
    lids(c, 70, up=0.08, shape=OPEN)
    leaf_shiver(c, 58, 70, amp=7.0)
    c.event("stretch", 16)
    follow(c, plant=1.0, leaves_=0.9, limbs=0.3)
    return c


def pollen_sneeze():
    c = own_clip("pollen_sneeze", 66, False, 2, "S B",
                 "Its bud tickles: it twitches, its eyes cross up at it, the bud half opens, ah... ah... CHOO: a "
                 "cloud of pollen puffs out of its bud (pollen) and the stem recoils; a sniff, a mitten rubbing under "
                 "its eyes, a giggle")
    idle_start(c)
    for f in range(6, 22, 3):
        bud(c, f, tilt=5.0 * (1 if (f // 3) % 2 else -1), i="smooth", layer="tickle")
    bud(c, 0, tilt=0.0, layer="tickle")
    bud(c, 24, tilt=0.0, layer="tickle")
    gaze(c, 4, 0.0, 0.9, pupil=0.9)
    lids(c, 10, up=0.4, low=0.3, tilt=-6.0)
    lids(c, 24, up=0.6, low=0.4, tilt=-6.0)
    head(c, 10, down=-6.0)
    head(c, 22, down=-12.0)
    mouth(c, 10, shape=O, open_=0.25)
    mouth(c, 22, shape=O, open_=0.45)
    bud_closed(c, 0)
    bloom(c, 16, 0.0, pollen=0.0)
    bloom(c, 24, 0.35, pollen=0.3)
    bloom(c, 27, 0.55, i="snap", pollen=1.0)
    bloom(c, 34, 0.2, pollen=0.4)
    bloom(c, 44, 0.0, pollen=0.0)
    squash_track(c, [(0, 1.0, "ease"), (22, 1.04, "ease"), (26, 0.93, "snap"), (32, 1.02, "ease"),
                     (40, 1.0, "ease")])
    head(c, 26, down=14.0, i="snap")
    body(c, 26, lean=6.0, i="snap")
    stem(c, 24, lean=-6.0)
    stem(c, 27, lean=18.0, i="snap")
    stem(c, 36, lean=-5.0)
    stem(c, 44)
    lids(c, 25, up=1.0, shape=CLOSED, tilt=6.0)
    mouth(c, 26, shape=OPEN_SMILE, open_=0.8)
    leaf_pose(c, 20, "perky", k=0.5)
    leaf_pose(c, 27, "fan", k=0.6, i="out")
    leaf_pose(c, 40, "rest")
    head(c, 36, down=0.0)
    body(c, 36, lean=0.0)
    lids(c, 36, up=0.3, low=0.1, shape=OPEN)
    hand_to_cheek(c, "R", 40)
    for f, a in ((44, 1.0), (47, -1.0), (50, 1.0), (53, 0.0)):
        c.k("hand_R", f, rot=(0.0, 0.0, 14.0 * a), i="smooth", layer="rub")
    c.k("hand_R", 0, rot=(0, 0, 0), layer="rub")
    relaxed_arms(c, 60)
    mouth(c, 46, shape=OPEN_SMILE, open_=0.25, width=0.6)
    lids(c, 46, up=0.9, shape=HAPPY)
    lids(c, 62, up=0.08, shape=OPEN)
    mouth(c, 62, shape=SMILE, width=0.5)
    fx(c, 30, blush=0.5)
    fx(c, 64, blush=0.15)
    c.event("pollen", 27)
    c.event("sneeze", 26)
    follow(c, plant=1.3, leaves_=1.2, limbs=0.4)
    return c


def leaf_shake():
    c = own_clip("leaf_shake", 36, False, 2, "S B F",
                 "Shakes its leaves out, as a dog shakes itself: a twist of the pot one way and the other, the leaves "
                 "flapping hard and the bud whipping, eyes squeezed; it settles with its leaves fluffed up (dry: its "
                 "drops are the watering's)")
    idle_start(c)
    squash_track(c, [(0, 1.0, "ease"), (4, 0.97, "ease"), (8, 1.03, "ease"), (24, 1.0, "ease")])
    for k, f in enumerate(range(6, 26, 3)):
        a = (1 if k % 2 == 0 else -1) * (1.0 - (f - 6) / 26.0)
        body(c, f, turn=14.0 * a, tilt=3.0 * a, i="smooth")
        head(c, f, turn=6.0 * a, i="smooth")
    body(c, 4, turn=0.0, tilt=0.0)
    body(c, 28, turn=0.0, tilt=0.0)
    head(c, 4, turn=0.0)
    head(c, 28, turn=0.0)
    leaf_shiver(c, 6, 28, amp=14.0, period=3)
    leaf_pose(c, 4, "rest")
    leaf_pose(c, 28, "perky", k=1.0)
    leaf_pose(c, 34, "rest")
    lids(c, 5, up=1.0, shape=CLOSED, tilt=4.0)
    mouth(c, 5, shape=FLAT, width=0.3)
    lids(c, 28, up=0.9, shape=HAPPY)
    mouth(c, 28, shape=OPEN_SMILE, open_=0.3)
    sunny(c, 34)
    follow(c, plant=1.2, leaves_=0.8, limbs=0.4)
    return c


def leaf_wave():
    c = own_clip("leaf_wave", 60, False, 2, "L S B F",
                 "A wave at the pointer with a whole leaf: it turns to it, beaming, and its near leaf swings out to "
                 "the side, its face to you, and wags big from side to side like a hand, the pot leaning away under "
                 "it and the bud nodding along; the leaf settles back")
    idle_start(c)
    look(c, 2, 0.55, 0.2, turn=12.0, tilt=3.0)
    body(c, 8, turn=5.0, tilt=-4.0)
    leaf(c, "L", 4, 0, 0, 0)
    leaf(c, "L", 11, 6.0, 4.0, 34.0, i="out")
    for k, f in enumerate(range(15, 45, 6)):
        a = 1.0 if k % 2 == 0 else -1.0
        leaf(c, "L", f, lift=22.0 + 18.0 * a, swing=6.0, roll=30.0 + 8.0 * a, i="smooth")
    leaf(c, "L", 47, 12.0, 4.0, 30.0)
    leaf(c, "L", 55, 0, 0, 0)
    bud(c, 12, nod=0.0)
    for f, a in ((18, 1.0), (30, -1.0), (42, 1.0), (50, 0.0)):
        bud(c, f, tilt=8.0 * a, nod=-4.0 * abs(a), i="smooth")
    joy(c, 10, open_=0.3)
    sunny(c, 50)
    look(c, 50, 0.0, 0.0, turn=0.0, tilt=0.0)
    body(c, 54, turn=0.0, tilt=0.0)
    fx(c, 12, blush=0.35)
    fx(c, 54, blush=0.12)
    follow(c, plant=1.0, leaves_=0.6, limbs=0.3)
    return c


# ================================================================ held, falling, landing, asleep
def hug_rim():
    c = own_clip("hug_rim", 60, True, 1, "P S",
                 "Held up: it hugs its pot's rim tight with both mittens, its leaves folded in close over its soil and "
                 "trembling, eyes squeezed shut, the legs tucked up; now and then it dares a peek down and squeezes "
                 "shut again")
    plant_both(c, 0, w=0.0)
    hands_on_rim(c, 0)
    hands_on_rim(c, 60)
    leaf_pose(c, 0, "hug", k=1.15)
    leaf_pose(c, 60, "hug", k=1.15)
    leaf_shiver(c, 4, 26, amp=3.0, period=4)
    leaf_shiver(c, 36, 56, amp=3.0, period=4, layer="shiver2")
    legs(c, 0, kick=36.0, lift=0.02, foot_up=-30.0)
    legs(c, 60, kick=36.0, lift=0.02, foot_up=-30.0)
    bud(c, 0, nod=16.0)
    bud(c, 60, nod=16.0)
    stem(c, 0, lean=6.0)
    stem(c, 60, lean=6.0)
    lean_light(c, 0, 0.0, 0.0, held=1.0)
    head(c, 0, down=4.0)
    head(c, 60, down=4.0)
    lids(c, 0, up=1.0, shape=CLOSED, tilt=10.0)
    lids(c, 28, up=1.0, shape=CLOSED, tilt=10.0)
    lids(c, 31, up=0.3, low=0.2, shape=OPEN, tilt=10.0)
    lids(c, 40, up=0.3, low=0.2, shape=OPEN, tilt=10.0)
    lids(c, 43, up=1.0, shape=CLOSED, tilt=10.0)
    lids(c, 60, up=1.0, shape=CLOSED, tilt=10.0)
    gaze(c, 0, 0.0, -0.6, pupil=0.8)
    mouth(c, 0, shape=WOBBLY, open_=0.12, width=-0.3)
    fx(c, 0, blush=0.4, glow=0.0, wet=0.0)
    squash_track(c, [(0, 0.985, "smooth"), (30, 0.975, "smooth"), (60, 0.985, "smooth")])
    follow(c, plant=0.5, leaves_=0.5, limbs=0.0)
    return c


def parachute_fall():
    c = own_clip("parachute_fall", 30, True, 1, "S Q M",
                 "A long fall, brave: its leaves held up and open over it like a parachute, the pot hanging under "
                 "them and swaying gently, the mittens up holding on, the legs dangling, a determined little face")
    plant_both(c, 0, w=0.0)
    for f, a in ((0, 1.0), (15, -1.0), (30, 1.0)):
        body(c, f, tilt=5.0 * a, i="smooth")
        head(c, f, tilt=-2.0 * a, down=-6.0, i="smooth")
        leaf_pose(c, f, {"L": (-4 - 5 * a, -12, -34), "R": (-4 + 5 * a, -12, -34), "B": (6, 4 * a, 0)},
                  i="smooth")
        legs(c, f, kick=4.0 * a, out=4.0, foot_up=-24.0, i="smooth")
    stem(c, 0, lean=-6.0)
    stem(c, 30, lean=-6.0)
    bud(c, 0, nod=-8.0)
    bud(c, 30, nod=-8.0)
    for f in (0, 30):
        for side in ("L", "R"):
            arm(c, side, f, raise_=150.0, fwd=8.0, elbow=40.0, wrist=0.0)
            fingers(c, side, f, "grip")
    lean_light(c, 0, 0.0, 0.0, held=1.0)
    squash_track(c, [(0, 1.02, "smooth"), (15, 1.025, "smooth"), (30, 1.02, "smooth")])
    lids(c, 0, up=0.1, low=0.15, shape=OPEN, tilt=-3.0)
    mouth(c, 0, shape=FLAT, open_=0.0, width=0.2)
    gaze(c, 0, 0.0, -0.4, pupil=1.0)
    fx(c, 0, blush=0.25, glow=0.0, wet=0.0)
    follow(c, plant=0.5, leaves_=0.3, limbs=0.0)
    return c


def plop_land():
    c = own_clip("plop_land", 48, False, 1, "S Q R F",
                 "A hard landing on its feet: plop, a deep squash of its clay, a few crumbs of soil fly (crumbs), the "
                 "leaves slapping down and springing up; eyes squeezed then popping open, a wobble; it checks its "
                 "soil, pats its rim and smiles, relieved")
    idle_start(c)
    squash_track(c, [(0, 0.93, "out"), (6, 1.05, "out"), (12, 0.98, "ease"), (18, 1.01, "ease"), (24, 1.0, "ease")])
    body(c, 0, z=-0.006, lean=4.0)
    body(c, 6, z=0.0, lean=-2.0)
    for f, a in ((10, 1.0), (14, -1.0), (18, 0.6), (22, 0.0)):
        body(c, f, tilt=4.0 * a, lean=0.0, i="smooth")
    leaf_pose(c, 0, "droop", k=1.0)
    leaf_pose(c, 6, "fan", k=0.7, i="out")
    leaf_pose(c, 12, "droop", k=0.25)
    leaf_pose(c, 18, "rest")
    stem(c, 0, lean=14.0)
    stem(c, 7, lean=-6.0)
    stem(c, 14)
    bud(c, 0, nod=20.0)
    bud(c, 8, nod=-10.0)
    bud(c, 16, nod=0.0)
    for side in ("L", "R"):
        arm(c, side, 0, raise_=46.0, fwd=16.0, elbow=36.0, wrist=14.0)
        fingers(c, side, 0, "spread")
    relaxed_arms(c, 12)
    lids(c, 0, up=1.0, shape=CLOSED, tilt=8.0)
    lids(c, 8, up=0.0, shape=WIDE, tilt=0.0)
    mouth(c, 0, shape=O, open_=0.55)
    mouth(c, 10, shape=WOBBLY, open_=0.15)
    # it checks its soil, pats its rim
    head(c, 22, down=0.0)
    head(c, 28, down=16.0)
    gaze(c, 24, 0.0, 0.0)
    gaze(c, 28, 0.0, -0.8)
    hands_on_rim(c, 30, side="L")
    for f, z in ((33, 0.0), (35, 0.012), (37, 0.0), (39, 0.012), (41, 0.0)):
        c.k("hand_L", f, loc=(0.0, 0.0, z), i="smooth", layer="pat")
    c.k("hand_L", 0, loc=(0, 0, 0), layer="pat")
    head(c, 38, down=0.0)
    gaze(c, 38, 0.0, 0.1)
    relaxed_arms(c, 46)
    lids(c, 40, up=0.9, shape=HAPPY)
    mouth(c, 40, shape=SMILE, width=0.7)
    fx(c, 40, blush=0.3)
    c.event("impact", 0)
    c.event("dust_puff", 0)
    c.event("crumbs", 0)
    c.event("pat", 35)
    follow(c, plant=1.2, leaves_=1.3, limbs=0.4)
    return c


def sleep_fold():
    c = own_clip("sleep_fold", 90, False, 2, "B M",
                 "Asleep, it stirs (starts and ends in sleep_loop's pose): a deep slow breath lifts its folded leaves, "
                 "they fold in tighter and settle, the bud nodding lower, a little mumble and a wriggle of its seat")
    rest_face(c)
    sleep_pose(c, 0)
    asleep_face(c, 0)
    sleep_pose(c, 30, breath=1.6, i="smooth")
    leaf_pose(c, 46, {"L": (70, -6, -10), "R": (70, -6, -10), "B": (42, 0, 0)}, i="smooth")
    bud(c, 46, nod=36.0, tilt=10.0)
    sleep_pose(c, 90)
    body(c, 52, tilt=3.0, i="smooth", layer="wriggle")
    body(c, 58, tilt=-3.0, i="smooth", layer="wriggle")
    body(c, 64, tilt=0.0, i="smooth", layer="wriggle")
    body(c, 0, tilt=0.0, layer="wriggle")
    mouth(c, 54, shape=WOBBLY, open_=0.1, width=-0.2)
    mouth(c, 62, shape=O, open_=0.08, width=-0.2)
    mouth(c, 70, shape=SMILE, open_=0.0, width=0.3)
    mouth(c, 86, shape=O, open_=0.06, width=-0.3)
    squash_track(c, [(0, 0.99, "smooth"), (30, 1.025, "smooth"), (60, 0.99, "smooth")])
    c.event("snore", 74)
    follow(c, plant=0.5, leaves_=0.5, limbs=0.0)
    return c


OWN = [fall_brace, wake_up, bask_loop, lean_to_light, bloom_clip, droop, perk_up, morning_stretch,
       pollen_sneeze, leaf_shake, leaf_wave, hug_rim, parachute_fall, plop_land, sleep_fold]
