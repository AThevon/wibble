"""Sprig's personality: its own acts for the antics the others act their way (counting its leaves, a dance in a
breeze, a ladybug only it sees, a soak in the sun, a proud little bloom), its play with the pointer (a leaf high
five, a hop up to its sun), a remark said its way and a meeting soon read off its leaves as off a clock's hands.
Each act is its antic slot's length, so the behaviour's timing holds (docs/sprig.md, "Its antics")."""

import math

from mathutils import Matrix

import sprig_spec as S
from sprig_clips import (CLOSED, FLAT, HAPPY, LIGHT_ACROSS, LIGHT_UP, O, OPEN, OPEN_SMILE, SMILE, SPARKLE, WIDE,
                         _euler, arm, arm_to, arms_up, blink, bloom, bloom_pop, body, bud, bud_closed, clasp,
                         fingers, follow, fx, gaze, hand_to_mouth, head, joy, jump, leaf, leaf_flap, leaf_matrix,
                         leaf_pose, leaf_shiver, legs, lids, look, mouth, nod, osc, own_clip, plant_both,
                         relaxed_arms, shoulder, shoulder_at, squash_track, stem, step_up, sunny, tiptoe)
from sprig_clips_core import idle_start


# ================================================================ helpers
def wind(c, f, dx, i="ease", layer="wind"):
    """A breeze from its side: the stem, the bud and the leaves pushed over toward screen right by dx (-1..1, -
    toward screen left), as the light's lean turns them but on a layer of its own (the light stays the engine's)."""
    for b, a in LIGHT_ACROSS.items():
        rot = (0.0, a * 1.3 * dx, 0.0)
        if b in LIGHT_UP:
            nm = b.split("_")[1]
            m = Matrix.Rotation(math.radians(a * 1.3 * dx), 3, "Y") @ leaf_matrix(nm)
            rot = _euler(c, (b, layer), m)
        c.k(b, f, rot=rot, i=i, layer=layer)


# a mitten counting on its nubs: none up, one, two, three (the thumb tucked)
COUNT = [
    {"thumb": (55.0, 0.0), "index": (85.0, 0.0), "middle": (88.0, 0.0), "pinky": (85.0, 0.0)},
    {"thumb": (55.0, 0.0), "index": (-6.0, 8.0), "middle": (88.0, 0.0), "pinky": (85.0, 0.0)},
    {"thumb": (55.0, 0.0), "index": (-6.0, 12.0), "middle": (-6.0, 0.0), "pinky": (85.0, 0.0)},
    {"thumb": (55.0, 0.0), "index": (-6.0, 14.0), "middle": (-6.0, 0.0), "pinky": (-6.0, -14.0)},
]
# the counting mitten held up by its face on screen right, palm to you, nubs up
SHOW = dict(root=shoulder_at(18.0, 0.37), pole=(0.9, 0.3, -0.4), hand=(0.1, -0.2, 1.0), thumb=(-1.0, -0.3, 0.0),
            clamp=True)
SHOW_AT = (0.34, -0.13, 0.50)


def show_count(c, f, n, i="ease", pump=True):
    arm_to(c, "L", f, SHOW_AT, i=i, **SHOW)
    fingers(c, "L", f, COUNT[n], i=i)
    if n and pump:
        c.k("hand_L", f - 1, loc=(0, 0, 0), i="smooth", layer="pump")
        c.k("hand_L", f + 2, loc=(0.0, 0.0, 0.016), i="out", layer="pump")
        c.k("hand_L", f + 6, loc=(0, 0, 0), i="smooth", layer="pump")


# ================================================================ its antics
def leaf_count():
    c = own_clip("leaf_count", 90, False, 2, "S B",
                 "Counting its leaves (Balance's other act): a mitten held up to count on its nubs, it looks at its "
                 "right-hand leaf, which bobs as if to say here (one), at the other (two), then up for the back one, "
                 "which it cannot find: a puzzled look one way and the other, until it pops up tall behind its bud "
                 "(three); a proud nod, its three nubs shown to you")
    idle_start(c)
    c.k("hand_L", 0, loc=(0, 0, 0), layer="pump")
    show_count(c, 8, 0)
    # one: the leaf on screen right
    look(c, 6, 0.65, 0.6, turn=10.0, tilt=4.0)
    head(c, 6, down=-6.0)
    leaf(c, "L", 10, 0, 0, 0, layer="here")
    leaf(c, "L", 13, lift=30.0, roll=26.0, i="out", layer="here")
    leaf(c, "L", 16, lift=4.0, roll=10.0, layer="here")
    leaf(c, "L", 19, lift=24.0, roll=22.0, i="out", layer="here")
    leaf(c, "L", 24, lift=0.0, layer="here")
    show_count(c, 15, 1, i="out")
    nod(c, 16, amp=6.0, dur=7)
    # two: the one on screen left
    look(c, 24, -0.65, 0.6, turn=-10.0, tilt=-4.0)
    leaf(c, "R", 0, 0, 0, 0, layer="here")
    leaf(c, "R", 27, 0, 0, 0, layer="here")
    leaf(c, "R", 30, lift=30.0, roll=26.0, i="out", layer="here")
    leaf(c, "R", 33, lift=4.0, roll=10.0, layer="here")
    leaf(c, "R", 36, lift=24.0, roll=22.0, i="out", layer="here")
    leaf(c, "R", 41, lift=0.0, layer="here")
    show_count(c, 31, 2, i="out")
    nod(c, 33, amp=6.0, dur=7)
    # three? the back one, hidden behind its bud: a look up, one way and the other
    look(c, 42, 0.0, 0.95, turn=0.0, tilt=0.0)
    head(c, 42, down=-12.0)
    lids(c, 44, up=0.25, low=0.15, tilt=-5.0)
    mouth(c, 44, shape=FLAT, width=-0.15)
    bud(c, 0, turn=0.0, tilt=0.0)
    bud(c, 44, turn=0.0, tilt=0.0)
    look(c, 48, 0.4, 0.9, turn=7.0, tilt=5.0, lag=2)
    bud(c, 50, tilt=10.0, turn=14.0)
    look(c, 54, -0.4, 0.9, turn=-7.0, tilt=-5.0, lag=2)
    bud(c, 56, tilt=-10.0, turn=-14.0)
    bud(c, 61, tilt=0.0, turn=0.0)
    # there it is: the back leaf pops up tall over the bud's shoulder
    leaf(c, "B", 0, 0, 0, 0, layer="here")
    leaf(c, "B", 56, -4.0, 0, 0, layer="here")
    leaf(c, "B", 59, lift=-10.0, swing=34.0, i="out", layer="here")
    leaf(c, "B", 63, lift=-6.0, swing=-22.0, layer="here")
    leaf(c, "B", 67, lift=-8.0, swing=26.0, layer="here")
    leaf(c, "B", 74, lift=0.0, swing=0.0, layer="here")
    look(c, 60, 0.15, 0.75, turn=3.0, tilt=0.0, lag=2)
    lids(c, 60, up=0.0, low=0.0, shape=WIDE, tilt=0.0)
    mouth(c, 60, shape=O, open_=0.35)
    show_count(c, 62, 3, i="out")
    # a proud nod, the three nubs shown to you
    look(c, 68, 0.0, 0.0, turn=0.0, tilt=0.0, lag=2)
    head(c, 68, down=0.0)
    joy(c, 68)
    nod(c, 70, amp=9.0, dur=9)
    leaf_flap(c, 70, amp=0.5)
    show_count(c, 76, 3, pump=False)
    relaxed_arms(c, 86)
    lids(c, 82, up=0.08, shape=OPEN)
    mouth(c, 84, shape=SMILE, width=0.6)
    fx(c, 64, blush=0.4)
    fx(c, 88, blush=0.12)
    squash_track(c, [(0, 1.0, "ease"), (60, 1.0, "ease"), (63, 1.03, "out"), (68, 1.0, "ease")])
    follow(c, plant=1.0, leaves_=0.8, limbs=0.3)
    return c


def breeze_sway():
    c = own_clip("breeze_sway", 120, False, 2, "S F",
                 "A little dance in a breeze (Hum's other act): a breath of wind comes from screen left, streaming its "
                 "leaves and bud over, and it sways with it, eyes closed, smiling; the breeze swings back and forth "
                 "and it dances with it from foot to foot, its pot rocking, its leaves rippling one after the other, "
                 "the mittens out soft like a dancer's; a gust, a little hop and a giggle; the breeze dies down, its "
                 "leaves flutter back and it opens its eyes, delighted")
    idle_start(c)
    wind(c, 0, 0.0)
    # the breeze: over, back, over, back (beats 24 frames), a gust, gone
    beats = [(12, 0.7), (34, -0.6), (56, 0.75), (78, -0.7), (90, 1.05), (100, -0.2), (112, 0.0)]
    for f, w in beats:
        wind(c, f, w, i="smooth")
    for f, w in beats[:4]:
        a = 1.0 if w > 0 else -1.0
        body(c, f + 2, tilt=6.5 * a, turn=5.0 * a, i="smooth")
        head(c, f + 2, tilt=-2.5 * a, i="smooth")
        step_up(c, "R" if a > 0 else "L", f - 6, f + 6, h=0.014)
        for side, sg in (("L", 1.0), ("R", -1.0)):
            arm(c, side, f + 4, raise_=26.0 + 10.0 * a * sg, fwd=16.0, elbow=44.0, wrist=-14.0 * a * sg,
                i="smooth")
            fingers(c, side, f + 4, "open", i="smooth")
    # the leaves ripple through, one after the other, with each swing
    for k, (nm, lag) in enumerate((("R", 0), ("B", 3), ("L", 6))):
        leaf(c, nm, 0, 0, 0, 0, layer="ripple")
        for f in range(14, 88, 11):
            a = 1.0 if ((f - 14) // 11) % 2 == 0 else -1.0
            leaf(c, nm, f + lag, lift=9.0 * a, roll=8.0 * a, i="smooth", layer="ripple")
        leaf(c, nm, 96 + lag, 0, 0, 0, i="smooth", layer="ripple")
    # the gust: a little hop and a giggle
    body(c, 86, tilt=-2.0, turn=0.0)
    squash_track(c, [(0, 1.0, "ease"), (84, 1.0, "ease"), (88, 0.95, "ease"), (90, 1.05, "out"), (97, 0.97, "ease"),
                     (102, 1.0, "ease")])
    jump(c, 89, 93, 97, 0.035)
    plant_both(c, 88, w=1.0)
    plant_both(c, 89, w=0.0)
    plant_both(c, 96, w=0.0)
    plant_both(c, 97, w=1.0, off=(0, 0, 0))
    for side in ("L", "R"):
        arm(c, side, 91, raise_=34.0, fwd=30.0, elbow=56.0, wrist=-10.0, i="out")
        fingers(c, side, 91, "spread")
    leaf_shiver(c, 90, 108, amp=8.0, period=4)
    body(c, 104, tilt=0.0, turn=0.0)
    head(c, 104, tilt=0.0)
    relaxed_arms(c, 108)
    # eyes closed, smiling, a hum; a giggle at the gust; open, delighted
    lids(c, 8, up=1.0, shape=HAPPY)
    mouth(c, 8, shape=SMILE, width=0.8)
    for f in range(20, 80, 22):
        mouth(c, f, shape=O, open_=0.08, width=-0.2, i="smooth")
        mouth(c, f + 10, shape=SMILE, open_=0.0, width=0.8, i="smooth")
    mouth(c, 90, shape=OPEN_SMILE, open_=0.45, width=0.7)
    lids(c, 90, up=0.95, shape=HAPPY)
    lids(c, 110, up=0.08, shape=OPEN)
    mouth(c, 110, shape=SMILE, width=0.65)
    fx(c, 30, blush=0.3)
    fx(c, 92, blush=0.45)
    fx(c, 118, blush=0.12)
    follow(c, plant=0.9, leaves_=0.9, limbs=0.3)
    return c


def ladybug_peek():
    c = own_clip("ladybug_peek", 84, False, 2, "S B F",
                 "A ladybug only it sees (PeekAround's other act): something lands on its leaf on screen right, its "
                 "eyes snap to it; it brings the leaf in close to its face, lifts it and watches the bug walk down "
                 "the leaf and up its stem, its eyes crossing as it climbs to its bud, which bows to look; a giggle, "
                 "it tickles; the bug flies off up and away to screen left, its eyes and bud after it, and it waves "
                 "it goodbye with its other leaf")
    idle_start(c)
    # it lands: a twitch of the leaf, the eyes snap to its tip
    leaf(c, "L", 0, 0, 0, 0, layer="bug")
    leaf(c, "L", 4, lift=-4.0, layer="bug")
    leaf(c, "L", 6, lift=2.0, i="out", layer="bug")
    leaf(c, "L", 9, lift=0.0, layer="bug")
    gaze(c, 4, 0.75, 0.65, i="out")
    lids(c, 5, up=0.0, low=0.0, shape=WIDE)
    mouth(c, 5, shape=O, open_=0.2, width=-0.2)
    head(c, 8, turn=12.0, tilt=6.0, down=-4.0)
    # the leaf brought in close to its face, turned to look at it
    leaf(c, "L", 12, 0, 0, 0)
    leaf(c, "L", 22, lift=16.0, swing=52.0, roll=40.0, i="smooth")
    leaf(c, "L", 44, lift=18.0, swing=50.0, roll=38.0)
    leaf(c, "L", 54, 0, 0, 0)
    look(c, 22, 0.45, 0.45, turn=8.0, tilt=4.0, lag=2)
    gaze(c, 34, 0.15, 0.55, i="smooth")
    gaze(c, 22, pupil=1.15)
    clasp(c, 18, z=0.20)
    clasp(c, 46, z=0.20)
    # up its stem to the bud: the eyes cross upward, the bud bows to look
    gaze(c, 42, 0.0, 0.95, i="smooth")
    head(c, 40, turn=2.0, tilt=0.0, down=-12.0)
    bud(c, 0, nod=0.0, turn=0.0, tilt=0.0)
    bud(c, 38, nod=0.0)
    bud(c, 46, nod=42.0, tilt=-4.0, i="smooth")
    bud(c, 54, nod=40.0, tilt=-4.0)
    stem(c, 0, lean=0.0)
    stem(c, 38, lean=0.0)
    stem(c, 46, lean=12.0, i="smooth")
    stem(c, 54, lean=10.0)
    lids(c, 40, up=0.25, low=0.25, shape=OPEN, tilt=-3.0)
    mouth(c, 42, shape=OPEN_SMILE, open_=0.3, width=0.5)
    # it tickles: a giggle
    osc(c, "cog", "rot", 1, 1.5, 4, f0=46, f1=56, layer="giggle")
    lids(c, 48, up=0.9, shape=HAPPY, tilt=0.0)
    fx(c, 48, blush=0.5)
    # the bug flies off up and away to screen left: eyes and bud after it, a wave of the other leaf
    gaze(c, 58, -0.4, 1.0, i="out")
    gaze(c, 66, -0.85, 0.8, i="smooth")
    lids(c, 57, up=0.0, low=0.0, shape=WIDE, tilt=0.0)
    mouth(c, 57, shape=O, open_=0.3)
    head(c, 58, turn=-10.0, tilt=-5.0, down=-10.0)
    bud(c, 58, nod=-14.0, tilt=-12.0, turn=-16.0)
    stem(c, 60, lean=-4.0, tilt=-8.0)
    stem(c, 72, lean=0.0, tilt=0.0)
    leaf(c, "R", 0, 0, 0, 0, layer="bye")
    leaf(c, "R", 58, 0, 0, 0, layer="bye")
    for k, f in enumerate(range(62, 76, 4)):
        a = 1.0 if k % 2 == 0 else -1.0
        leaf(c, "R", f, lift=14.0 + 16.0 * a, swing=6.0, roll=38.0, i="smooth", layer="bye")
    leaf(c, "R", 80, 0, 0, 0, layer="bye")
    relaxed_arms(c, 56)
    joy(c, 64, open_=0.3)
    look(c, 76, 0.0, 0.0, turn=0.0, tilt=0.0, lag=2)
    head(c, 78, down=0.0)
    bud(c, 78, nod=0.0, tilt=0.0, turn=0.0)
    sunny(c, 80, smile=0.7)
    fx(c, 82, blush=0.12)
    follow(c, plant=1.0, leaves_=0.7, limbs=0.3)
    return c


def sun_soak():
    c = own_clip("sun_soak", 54, False, 2, "L S B F",
                 "Soaking up the sun (SlowBlink's other act, the pointer near: its sun): a long breath in, up a little "
                 "on its toes, its leaves opening wide with their faces up and its bud lifting; its eyes close slowly "
                 "in bliss and it glows, warm; a contented sigh and its eyes open slowly, fond")
    idle_start(c)
    tiptoe(c, 0, 0.0)
    tiptoe(c, 18, 10.0, i="smooth")
    tiptoe(c, 38, 10.0)
    tiptoe(c, 48, 0.0)
    squash_track(c, [(0, 1.0, "ease"), (18, 1.035, "smooth"), (36, 1.03, "smooth"), (46, 0.985, "ease"),
                     (52, 1.0, "ease")])
    leaf_pose(c, 6, "rest")
    leaf_pose(c, 20, {"L": (4, 8, 28), "R": (-6, 8, 26), "B": (-6, 0, 10)}, i="smooth")
    leaf_pose(c, 38, {"L": (6, 8, 30), "R": (-8, 8, 28), "B": (-6, 0, 10)})
    leaf_pose(c, 50, "rest")
    stem(c, 18, lean=-4.0)
    stem(c, 46)
    bud(c, 18, nod=-12.0)
    bud(c, 46, nod=0.0)
    head(c, 16, down=-8.0)
    head(c, 46, down=0.0)
    for side in ("L", "R"):
        arm(c, side, 18, raise_=20.0, fwd=10.0, elbow=30.0, wrist=6.0, i="smooth")
        fingers(c, side, 18, "open")
    relaxed_arms(c, 48)
    mouth(c, 10, shape=O, open_=0.12, width=-0.2)
    lids(c, 12, up=0.3, shape=OPEN)
    lids(c, 24, up=1.0, shape=CLOSED, i="smooth")
    mouth(c, 24, shape=SMILE, width=0.85)
    lids(c, 36, up=1.0, shape=CLOSED)
    mouth(c, 38, shape=O, open_=0.1, width=-0.1)
    lids(c, 44, up=0.7, shape=HAPPY, i="smooth")
    lids(c, 51, up=0.08, shape=OPEN)
    mouth(c, 48, shape=SMILE, width=0.75)
    fx(c, 10, blush=0.12, glow=0.0)
    fx(c, 26, blush=0.35, glow=0.9, i="smooth")
    fx(c, 40, blush=0.35, glow=0.85)
    fx(c, 53, blush=0.15, glow=0.0)
    follow(c, plant=0.8, leaves_=0.6, limbs=0.3)
    return c


def bloom_show():
    c = own_clip("bloom_show", 78, False, 2, "S B",
                 "A proud little bloom, just because (Trip's other act): it screws its eyes shut and squeezes, "
                 "blushing, its bud trembling, and pop: the flower opens with a little burst (bloom_pop); it peeks "
                 "up at it, delighted, then shows it off to you, turning it one way and the other like a new hat, "
                 "beaming; a shy giggle and it closes it again, a pleased nod")
    idle_start(c)
    bud_closed(c, 0)
    # the squeeze
    squash_track(c, [(0, 1.0, "ease"), (14, 0.955, "ease"), (24, 0.95, "ease"), (27, 1.05, "out"), (34, 1.0, "ease"),
                     (70, 1.0, "ease")])
    lids(c, 10, up=1.0, shape=CLOSED, tilt=-6.0)
    mouth(c, 10, shape=FLAT, open_=0.0, width=-0.35)
    for side in ("L", "R"):
        arm(c, side, 12, raise_=2.0, fwd=6.0, elbow=60.0, wrist=16.0)
        fingers(c, side, 12, "fist")
    for f in range(12, 24, 2):
        bud(c, f, tilt=3.5 * (1 if (f // 2) % 2 else -1), i="smooth", layer="tremble")
    bud(c, 0, tilt=0.0, layer="tremble")
    bud(c, 25, tilt=0.0, layer="tremble")
    fx(c, 8, blush=0.12)
    fx(c, 22, blush=0.65)
    # pop
    bloom_pop(c, 26, 58, 68)
    stem(c, 24, lean=2.0)
    stem(c, 28, lean=-7.0, i="out")
    stem(c, 36, lean=0.0)
    leaf_pose(c, 22, "droop", k=0.15)
    leaf_pose(c, 28, "perky", k=1.0, i="out")
    leaf_pose(c, 38, "rest")
    lids(c, 28, up=0.0, low=0.0, shape=WIDE, tilt=0.0)
    gaze(c, 28, 0.0, 0.95, pupil=1.2)
    mouth(c, 28, shape=O, open_=0.35)
    head(c, 30, down=-10.0)
    relaxed_arms(c, 32)
    # shown off: turned one way and the other, beaming
    gaze(c, 38, 0.0, 0.1, pupil=1.0)
    head(c, 38, down=0.0)
    joy(c, 38, open_=0.4)
    for f, a in ((42, 1.0), (50, -1.0), (57, 0.0)):
        body(c, f, turn=13.0 * a, tilt=4.0 * a, i="smooth")
        bud(c, f, turn=20.0 * a, tilt=6.0 * a, i="smooth")
    for side in ("L", "R"):
        arm_to(c, side, 42, (0.30, -0.10, 0.27), root=shoulder(0.0, 0.0, 0.0), pole=(0.6, 0.4, 0.4), hand=(-0.55, 0.1, -0.6),
               thumb=(0.0, -1.0, 0.1), fingers_="relaxed")
        arm_to(c, side, 56, (0.30, -0.10, 0.27), root=shoulder(0.0, 0.0, 0.0), pole=(0.6, 0.4, 0.4), hand=(-0.55, 0.1, -0.6),
               thumb=(0.0, -1.0, 0.1), fingers_="relaxed")
    # a shy giggle as it closes; a pleased nod
    hand_to_mouth(c, "R", 62)
    relaxed_arms(c, 72)
    lids(c, 60, up=0.95, shape=HAPPY)
    mouth(c, 60, shape=OPEN_SMILE, open_=0.25, width=0.5)
    nod(c, 68, amp=7.0, dur=8)
    sunny(c, 74, smile=0.7)
    fx(c, 40, blush=0.5)
    fx(c, 64, blush=0.55)
    fx(c, 76, blush=0.15)
    c.event("pollen", 28)
    follow(c, plant=1.0, leaves_=1.0, limbs=0.3)
    return c


# ================================================================ the app's moments
def remark_leaf():
    c = own_clip("remark_leaf", 36, False, 1, "S B",
                 "A remark said, the Sprig way: it glances up at its bubble, its bud tipping up to it and the leaf on "
                 "that side pointing at it; an earnest nod at you, the leaf coming down with a little bounce")
    idle_start(c)
    gaze(c, 3, 0.3, 0.85, i="out")
    head(c, 6, down=-9.0, tilt=4.0, turn=4.0)
    bud(c, 6, nod=-14.0, tilt=6.0)
    leaf(c, "L", 4, 0, 0, 0)
    leaf(c, "L", 9, lift=30.0, swing=6.0, roll=32.0, i="out")
    leaf(c, "L", 12, lift=22.0, swing=6.0, roll=30.0)
    leaf(c, "L", 15, lift=30.0, swing=6.0, roll=32.0, i="out")
    leaf(c, "L", 18, lift=28.0, swing=6.0, roll=30.0)
    leaf(c, "L", 24, lift=-6.0, roll=0.0)
    leaf(c, "L", 30, 0, 0, 0)
    lids(c, 4, up=0.0, low=0.0, shape=OPEN)
    mouth(c, 6, shape=SMILE, width=0.6)
    gaze(c, 15, 0.0, 0.05)
    head(c, 15, down=-2.0, tilt=0.0, turn=0.0)
    bud(c, 16, nod=0.0, tilt=0.0)
    nod(c, 17, amp=9.0, dur=9)
    bud(c, 18, nod=0.0, layer="nodbud")
    bud(c, 0, nod=0.0, layer="nodbud")
    bud(c, 21, nod=12.0, i="out", layer="nodbud")
    bud(c, 28, nod=0.0, layer="nodbud")
    mouth(c, 18, shape=SMILE, width=0.8)
    lids(c, 18, up=0.6, shape=HAPPY)
    lids(c, 30, up=0.08, shape=OPEN)
    head(c, 32, down=0.0)
    follow(c, plant=1.0, leaves_=0.8, limbs=0.2)
    return c


def watch_glance():
    c = own_clip("watch_glance", 45, False, 1, "S B",
                 "A meeting soon, read off its leaves as off a clock's hands: the leaf on screen right stands up at "
                 "twelve, the other drops to nine and ticks up, tick, tick, tick, its eyes on it, the bud ticking "
                 "with it; nearly time: a little gasp, a mitten to its mouth, the leaves springing; a look at you and "
                 "an earnest nod")
    idle_start(c)
    # the hands: L up at twelve, R down to nine, then three ticks round toward eleven
    leaf(c, "L", 3, 0, 0, 0)
    leaf(c, "L", 8, lift=46.0, roll=40.0, i="out")
    leaf(c, "L", 24, lift=46.0, roll=40.0)
    leaf(c, "R", 3, 0, 0, 0)
    leaf(c, "R", 8, lift=-10.0, roll=30.0, i="out")
    for f, lift in ((12, -10.0), (13, 4.0), (16, 4.0), (17, 18.0), (20, 18.0), (21, 32.0), (24, 32.0)):
        leaf(c, "R", f, lift=lift, roll=30.0, i="snap" if f in (13, 17, 21) else "ease")
    for f, a in ((13, 1.0), (17, -1.0), (21, 1.0), (25, 0.0)):
        bud(c, f, tilt=6.0 * a, i="snap")
    bud(c, 0, tilt=0.0)
    bud(c, 12, tilt=0.0)
    gaze(c, 5, -0.55, 0.5, i="out")
    head(c, 6, turn=-6.0, tilt=-3.0, down=-4.0)
    lids(c, 6, up=0.15, low=0.1, shape=OPEN)
    mouth(c, 6, shape=FLAT, width=0.0)
    for f in (13, 17, 21):
        gaze(c, f, -0.5 + 0.08 * (f - 13) / 4.0, 0.62 + 0.05 * (f - 13) / 4.0, i="snap")
    # nearly time: a gasp, a mitten to its mouth, the leaves springing
    lids(c, 25, up=0.0, low=0.0, shape=WIDE)
    gaze(c, 25, 0.0, 0.15, pupil=1.15)
    mouth(c, 25, shape=O, open_=0.4)
    head(c, 25, turn=0.0, tilt=0.0, down=-6.0, i="out")
    squash_track(c, [(0, 1.0, "ease"), (24, 1.0, "ease"), (26, 1.045, "out"), (31, 0.99, "ease"), (36, 1.0, "ease")])
    leaf_pose(c, 25, "perky", k=1.1, i="out")
    leaf_pose(c, 38, "rest")
    relaxed_arms(c, 23)
    hand_to_mouth(c, "R", 27)
    relaxed_arms(c, 39)
    # a look at you and an earnest nod
    gaze(c, 33, 0.0, 0.05, pupil=1.0)
    head(c, 33, down=0.0)
    nod(c, 34, amp=8.0, dur=8)
    lids(c, 34, up=0.08, shape=OPEN)
    mouth(c, 36, shape=SMILE, width=0.35)
    follow(c, plant=1.0, leaves_=0.6, limbs=0.3)
    return c


# ================================================================ its play with the pointer
def leaf_high_five():
    c = own_clip("leaf_high_five", 40, False, 1, "L S F",
                 "A leaf high five (the pointer resting by its leaf on its facing's side, screen right): a wind-up, "
                 "the leaf dipping, then swung up flat against the pointer (high_five), a bounce of its pot and a "
                 "delighted squeak; the leaf springs back quivering")
    idle_start(c)
    lids(c, 2, up=0.0, low=0.0, shape=SPARKLE)
    mouth(c, 2, shape=OPEN_SMILE, open_=0.3, width=0.5)
    gaze(c, 2, 0.7, 0.5, i="out")
    body(c, 4, turn=6.0, tilt=-2.0)
    leaf(c, "L", 4, 0, 0, 0)
    leaf(c, "L", 13, lift=42.0, swing=4.0, roll=30.0)
    leaf(c, "L", 19, lift=6.0, swing=-6.0, roll=40.0, i="snap")
    leaf(c, "L", 24, lift=9.0, swing=-4.0, roll=36.0)
    leaf(c, "L", 34, 0, 0, 0)
    body(c, 13, tilt=-4.0, turn=8.0)
    body(c, 19, tilt=5.0, turn=4.0, i="snap")
    body(c, 30, tilt=0.0, turn=0.0)
    squash_track(c, [(0, 1.0, "ease"), (13, 0.965, "ease"), (19, 1.045, "out"), (24, 0.985, "ease"), (30, 1.0, "ease")])
    tiptoe(c, 0, 0.0)
    tiptoe(c, 19, 12.0, i="out")
    tiptoe(c, 28, 0.0)
    osc(c, "leaf_L_02", "rot", 1, 7.0, 4, f0=21, f1=33, layer="quiver", env=lambda f: max(0.0, (33 - f) / 12.0))
    lids(c, 19, up=0.9, shape=HAPPY)
    mouth(c, 19, shape=OPEN_SMILE, open_=0.55, width=0.6)
    arm(c, "R", 19, raise_=34.0, fwd=10.0, elbow=40.0, wrist=0.0, i="out")
    fingers(c, "R", 19, "spread")
    relaxed_arms(c, 32)
    sunny(c, 36, smile=0.7)
    fx(c, 19, blush=0.45)
    fx(c, 38, blush=0.15)
    c.event("high_five", 19)
    c.event("squeak", 20)
    follow(c, plant=1.0, leaves_=0.6, limbs=0.3)
    return c


def sun_hop():
    c = own_clip("sun_hop", 36, False, 1, "S Q",
                 "Its sun right over its bud (the pointer resting there): it looks up, crouches and hops up to it, "
                 "its leaves and bud reaching up tall together, its mittens up; it lands with a bob, beaming")
    idle_start(c)
    gaze(c, 2, 0.0, 0.95, i="out")
    lids(c, 3, up=0.0, low=0.0, shape=SPARKLE)
    mouth(c, 3, shape=O, open_=0.25)
    head(c, 4, down=-10.0)
    squash_track(c, [(0, 1.0, "ease"), (7, 0.93, "ease"), (9, 1.07, "snap"), (17, 1.02, "ease"), (20, 0.94, "out"),
                     (25, 1.02, "ease"), (30, 1.0, "ease")])
    jump(c, 9, 14, 20, 0.12)
    plant_both(c, 8, w=1.0)
    plant_both(c, 10, w=0.0)
    plant_both(c, 19, w=0.0)
    plant_both(c, 20, w=1.0, off=(0, 0, 0))
    legs(c, 10)
    legs(c, 14, kick=-6.0, out=4.0, foot_up=-28.0)
    legs(c, 19)
    leaf_pose(c, 6, "droop", k=0.2)
    leaf_pose(c, 11, {"L": (24, -2, 12), "R": (24, -2, 12), "B": (14, 0, 0)}, i="out")
    leaf_pose(c, 20, "droop", k=0.15)
    leaf_pose(c, 25, "perky", k=0.7)
    leaf_pose(c, 32, "rest")
    stem(c, 6, lean=2.0)
    stem(c, 11, lean=-6.0, i="out")
    stem(c, 20, lean=0.0)
    bud(c, 6, nod=0.0)
    bud(c, 11, nod=-22.0, i="out")
    bud(c, 22, nod=0.0)
    for side in ("L", "R"):
        arm(c, side, 8, raise_=24.0, fwd=40.0, elbow=60.0, wrist=6.0)
        arm(c, side, 13, raise_=132.0, fwd=18.0, elbow=30.0, wrist=-6.0, i="out")
        arm(c, side, 18, raise_=60.0, fwd=36.0, elbow=56.0, wrist=4.0)
        fingers(c, side, 13, "spread")
    relaxed_arms(c, 26)
    joy(c, 12, open_=0.5)
    head(c, 22, down=0.0)
    gaze(c, 22, 0.0, 0.4)
    sunny(c, 32, smile=0.7)
    fx(c, 12, blush=0.4, glow=0.4)
    fx(c, 34, blush=0.12, glow=0.0)
    c.event("jump", 9)
    c.event("land", 20)
    follow(c, plant=1.1, leaves_=0.7, limbs=0.4)
    return c


PLAY = [leaf_count, breeze_sway, ladybug_peek, sun_soak, bloom_show, remark_leaf, watch_glance, leaf_high_five,
        sun_hop]
