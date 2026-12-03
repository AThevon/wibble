"""Sprig's dance: `dance_loop`, sixteen beats at 120 bpm (four bars, 15 frames a beat), the engine's spin on the
last beat (src/motion/body.rs, `dance_turns`, `GUST_SPIN`: turned back from beat 14.3, the whole turn in the
screen's plane, clockwise, eased in and out from beat 14.7, round by 15.9, settled on frame 240 = frame 0).

A plant in a breeze, gentle and attentive. The music goes through it as wind goes through a plant: the pot rocks on
the beat and the movement travels up and arrives late, the stem, then the leaves, then the bud's nod. It sways from
foot to foot, the mitten on the side it rocks to floating up like a dancer's, the leaf on the high side flung up and
the low one folding, a little hop and a giggle at the end of each bar; then it dances for you: still on its spot,
its head tipping side to side, its leaves rippling round it one after the other, it leans to you with a mitten held
out ("you too?"); the last bar the breeze rises into a gust, it holds its rim tight, leaves folded, eyes shut, and
the gust takes it round.

Every hit is on the beat (the pot at the end of its rock, a little bounce down); the stem whips 4 frames after it,
the leaves 3 to 5 after, the bud 6 after. Beats are counted from 0 here (beat b on frame 15 b), as the engine counts
them.
"""

import sprig_spec as S
from sprig_clips import (CLOSED, HAPPY, O, OPEN, OPEN_SMILE, SMILE, SPARKLE, Clip, arm, arm_to, body, bud, clasp,
                         fingers, follow, fx, gaze, hands_on_rim, head, jump, leaf, leaf_flap, leaf_pose,
                         leaf_shiver, lids, mouth, shoulder_at, squash_track, stem)

BEAT = 15
N = 16 * BEAT
# the spin (the engine's GUST_SPIN): turned back from 214.5, the turn from 220.5, round by 238.5
GRIP = 214           # it sits down into its pot and grabs its rim
TURN = 225


def _b(n):
    return int(round(n * BEAT))


def _sd(s):
    """The side s: +1 its left (screen right, +X), -1 its right."""
    return "L" if s > 0 else "R"


# ------------------------------------------------------------------ arms (authored for the left side, body frame)
def _dancer(c, s, f, i="smooth", up=0.0):
    """The mitten on side s floated up and out at its rim's height (`up` meters higher), the wrist trailing: a
    dancer's arm."""
    arm_to(c, _sd(s), f, (0.37 - 0.3 * up, -0.07, 0.49 + up), root=shoulder_at(2.0, 0.415 + 0.5 * up),
           pole=(0.8, 0.3, -0.5),
           hand=(0.55, -0.2, 0.8), thumb=(-1.0, -0.2, 0.2), i=i, clamp=True, fingers_="open")


def _low(c, s, f, i="smooth"):
    """The other mitten low and a little out, soft."""
    arm(c, _sd(s), f, raise_=24.0, fwd=8.0, elbow=26.0, wrist=-14.0, i=i)
    fingers(c, _sd(s), f, "open", i=i)


def _offer(c, f, i="ease"):
    """Its left mitten held out to you, palm up, a little up: "you too?"."""
    arm_to(c, "L", f, (0.35, -0.17, 0.42), root=shoulder_at(20.0, 0.39), pole=(0.6, 0.2, -0.8),
           hand=(0.6, -0.5, 0.45), thumb=(0.2, -0.3, 1.0), i=i, clamp=True, fingers_="open")


# ------------------------------------------------------------------ the sway
def _sway_leaves(c, f, s, k=1.0, layer="sway"):
    """The wave reaching the leaves after the pot's rock to side s on frame f: the leaf on the high side (the side
    away from s) flung up and turned to you, the low one folding; the back one swung over after them."""
    hi, lo = _sd(-s), _sd(s)
    leaf(c, hi, f + 3, lift=44.0 * k, roll=16.0 * k, swing=-6.0 * k, i="smooth", layer=layer)
    leaf(c, lo, f + 4, lift=-13.0 * k, roll=-18.0 * k, swing=6.0 * k, i="smooth", layer=layer)
    leaf(c, "B", f + 5, lift=6.0 * k, swing=20.0 * s * k, i="smooth", layer=layer)


def _sway_rest(c, f, layer="sway"):
    for nm in S.LEAF_NAMES:
        leaf(c, nm, f, 0.0, 0.0, 0.0, i="smooth", layer=layer)


def _bob(c, f, z, i="smooth"):
    """The pot's bounce: down on the beat, up between."""
    c.k("cog", f, loc=(0.0, 0.0, z), i=i, layer="bob")


def _sway(c, f, s, sq, tilt=14.0, last=False):
    """A rock of the pot over its foot on side s, landing on frame f with a little bounce; the wave goes up after
    it. `last`: something else follows on the next beat (a hop, the gust), so it does not settle."""
    k = tilt / 14.0
    body(c, f, tilt=s * tilt, x=s * 0.046 * k, turn=s * 8.0, lean=0.0, i="smooth")
    head(c, f + 2, tilt=-s * 3.0, i="smooth")
    stem(c, f + 4, tilt=s * 16.0 * k, i="smooth")
    bud(c, f + 6, nod=14.0, tilt=s * 20.0 * k, i="smooth")
    sq.append((f, 0.95, "out"))
    _bob(c, f, 0.0)
    if not last:
        bud(c, f + 12, nod=-2.0, tilt=s * 4.0, i="smooth")
        sq.append((f + 7, 1.03, "smooth"))
        _bob(c, f + 7, 0.014)
    _sway_leaves(c, f, s, k=k)
    _dancer(c, s, f + 2)
    _low(c, -s, f + 2)
    # the foot on the high side lifts as the pot rocks off it, down again between beats
    c.plant(_sd(-s), f, w=1.0, off=(-s * 0.02, -0.006, 0.042 * k), i="smooth")
    c.plant(_sd(s), f, w=1.0, off=(0.0, 0.0, 0.0), i="smooth")
    c.plant(_sd(-s), f + 8, w=1.0, off=(0.0, 0.0, 0.0), i="smooth")
    fx(c, f, glow=0.42, i="out")
    fx(c, f + 9, glow=0.12)


def _hop(c, f, sq):
    """A little hop landing on frame f: off at f - 7, the leaves flung up, both mittens up, a giggle; the leaves
    flutter down after the landing."""
    body(c, f - 9, tilt=0.0, x=0.0, turn=0.0, lean=0.0, i="smooth")
    body(c, f, tilt=0.0, x=0.0, turn=0.0, lean=2.0, i="smooth")
    head(c, f - 7, tilt=0.0, i="smooth")
    stem(c, f - 6, tilt=0.0, i="smooth")
    bud(c, f - 4, nod=-8.0, tilt=0.0, i="smooth")
    bud(c, f + 3, nod=14.0, tilt=0.0, i="smooth")
    bud(c, f + 8, nod=-4.0, tilt=0.0, i="smooth")
    jump(c, f - 7, f - 3, f, 0.06)
    c.plant("L", f - 8, w=1.0, off=(0.0, 0.0, 0.0))
    c.plant("R", f - 8, w=1.0, off=(0.0, 0.0, 0.0))
    for sd in ("L", "R"):
        c.plant(sd, f - 7, w=0.0)
        c.plant(sd, f - 1, w=0.0)
        c.plant(sd, f, w=1.0, off=(0.0, 0.0, 0.0))
    sq += [(f - 9, 0.95, "in"), (f - 7, 1.05, "out"), (f - 3, 1.01, "ease"), (f, 0.94, "out"), (f + 5, 1.02, "ease"),
           (f + 9, 1.0, "ease")]
    _sway_rest(c, f - 3)
    leaf_flap(c, f - 7, amp=1.25)
    leaf_shiver(c, f + 1, f + 12, amp=9.0)
    _dancer(c, 1.0, f - 3, i="out", up=0.03)
    _dancer(c, -1.0, f - 3, i="out", up=0.03)
    lids(c, f - 5, up=0.95, low=0.0, shape=HAPPY, i="snap")
    mouth(c, f - 5, shape=OPEN_SMILE, open_=0.55, width=0.6, i="snap")
    fx(c, f - 4, glow=0.5, blush=0.5, i="out")
    fx(c, f + 8, glow=0.12, blush=0.35)


def dance_loop():
    from sprig_clips_play import wind
    c = Clip("dance_loop", N, True, 1, "S Q F M",
             "A plant in a breeze: it rocks its pot from foot to foot on the beat, the wave travelling up after it, "
             "the stem whipping, the leaf on the high side flung up and the low one folding, the bud nodding, the "
             "mitten it rocks toward floating up like a dancer's; a little hop and a giggle each bar; then it dances "
             "for you, its head tipping side to side and its leaves rippling round it, and leans in with a mitten "
             "held out; the breeze rises into a gust, it grabs its rim, leaves folded, eyes shut, and is spun round, "
             "landing dizzy and delighted with a puff of pollen")
    c.event("beat", 0)
    c.event("pollen", 3)
    c.k("root", 0, loc=(0, 0, 0))
    wind(c, 0, 0.0)
    sq = []

    # ---------------------------------------------------------------- frame 0: the landing out of the spin
    # it lands rocked over its left foot, still holding its rim, the leaves folded; they spring up and shiver, the
    # mittens let go, a dizzy happy blink
    body(c, 0, tilt=8.0, x=0.024, turn=5.0, lean=1.0, i="smooth")
    body(c, 5, tilt=14.0, x=0.046, turn=8.0, lean=0.0, i="smooth")
    head(c, 0, tilt=-2.0, down=0.0, turn=0.0, i="smooth")
    stem(c, 0, tilt=-10.0, i="smooth")
    stem(c, 5, tilt=16.0, i="smooth")
    bud(c, 0, nod=-6.0, tilt=-18.0, i="smooth")
    bud(c, 7, nod=14.0, tilt=20.0, i="smooth")
    bud(c, 12, nod=-2.0, tilt=4.0, i="smooth")
    leaf_pose(c, 0, "hug", k=0.8, i="out", layer="turn")
    leaf_pose(c, 5, "rest", i="ease", layer="turn")
    _sway_rest(c, 0)
    _sway_leaves(c, 2, 1.0)
    leaf_shiver(c, 4, 16, amp=10.0)
    hands_on_rim(c, 0, i="ease")
    _dancer(c, 1.0, 12, i="ease")
    _low(c, -1.0, 12, i="ease")
    c.plant("L", 0, w=1.0, off=(0.0, 0.0, 0.0), i="smooth")
    c.plant("R", 0, w=1.0, off=(-0.008, -0.003, 0.022), i="smooth")
    c.plant("R", 8, w=1.0, off=(0.0, 0.0, 0.0), i="smooth")
    sq += [(0, 0.94, "out"), (7, 1.03, "smooth")]
    _bob(c, 0, 0.0)
    _bob(c, 7, 0.014)
    lids(c, 0, up=1.0, low=0.0, shape=CLOSED, i="const")
    lids(c, 4, up=0.95, low=0.0, shape=HAPPY, i="const")
    mouth(c, 0, shape=OPEN_SMILE, open_=0.4, width=0.6, i="const")
    mouth(c, 10, shape=SMILE, open_=0.0, width=0.75, i="ease")
    gaze(c, 0, 0.0, 0.0, pupil=1.0, wet=0.0, i="const")
    fx(c, 0, blush=0.35, glow=0.45, wet=0.0, i="out")
    fx(c, 9, glow=0.12)

    # ---------------------------------------------------------------- bars 1 and 2: the sway, a hop at each end
    for b, s in ((1, -1.0), (2, 1.0), (4, -1.0), (5, 1.0), (6, -1.0)):
        _sway(c, _b(b), s, sq, last=b in (2, 6))
    for b in (3, 7):
        _hop(c, _b(b), sq)
    # after each hop the arms go back to the sway's; the leaves back to it
    _low(c, 1.0, _b(3) + 9, i="ease")
    _low(c, -1.0, _b(3) + 9, i="ease")
    # bar 1 eyes shut, smiling in the breeze; bar 2 eyes open on you
    lids(c, _b(3) + 9, up=0.95, low=0.0, shape=HAPPY, i="const")
    mouth(c, _b(3) + 9, shape=SMILE, open_=0.0, width=0.75)
    lids(c, _b(4) - 3, up=0.06, low=0.0, shape=OPEN, i="ease")
    mouth(c, _b(4), shape=SMILE, open_=0.0, width=0.6)
    for b, s in ((4, -1.0), (5, 1.0), (6, -1.0)):
        gaze(c, _b(b) + 2, 0.12 * s, 0.05, pupil=1.1, i="smooth")
    gaze(c, _b(7) - 6, 0.0, 0.1, pupil=1.1, i="smooth")
    lids(c, _b(7) - 9, up=0.06, low=0.0, shape=OPEN, i="ease")
    lids(c, _b(7) + 9, up=0.06, low=0.0, shape=OPEN, i="ease")
    mouth(c, _b(7) + 9, shape=SMILE, open_=0.0, width=0.65)

    # ---------------------------------------------------------------- bar 3: for you
    f8, f9, f10, f11 = _b(8), _b(9), _b(10), _b(11)
    # still on its spot, bouncing on both feet, the mittens together under its smile, it turns its face to one side
    # then the other on the beat, its head cocked that way, the leaf on that side raised like a hand and turned to
    # you, the bud turning after it
    _sway_rest(c, _b(7) + 4)
    _sway_rest(c, _b(12) - 4)
    for sd in ("L", "R"):
        c.plant(sd, f8, w=1.0, off=(0.0, 0.0, 0.0))
        c.plant(sd, _b(12) - 4, w=1.0, off=(0.0, 0.0, 0.0))
    for nm in S.LEAF_NAMES:
        leaf(c, nm, f8 - 6, 0.0, 0.0, 0.0, i="smooth", layer="wave")
        leaf(c, nm, f10 - 1, 0.0, 0.0, 0.0, i="smooth", layer="wave")
    bud(c, f8 - 6, nod=0.0, tilt=0.0, turn=0.0, i="smooth", layer="wave")
    bud(c, f10 - 1, nod=0.0, tilt=0.0, turn=0.0, i="smooth", layer="wave")
    for f, s in ((f8, 1.0), (f9, -1.0)):
        body(c, f, tilt=s * 5.0, x=s * 0.012, turn=s * 18.0, lean=2.0, i="smooth")
        head(c, f + 2, tilt=s * 12.0, down=-3.0, i="smooth")
        _bob(c, f, 0.0)
        _bob(c, f + 7, 0.016)
        sq += [(f, 0.95, "out"), (f + 7, 1.035, "smooth")]
        leaf(c, _sd(s), f + 3, lift=50.0, roll=28.0, swing=-10.0, i="smooth", layer="wave")
        leaf(c, _sd(-s), f + 4, lift=-8.0, roll=-14.0, swing=4.0, i="smooth", layer="wave")
        leaf(c, "B", f + 5, lift=8.0, swing=18.0 * s, i="smooth", layer="wave")
        bud(c, f + 6, nod=8.0, tilt=0.0, turn=22.0 * s, i="smooth", layer="wave")
        stem(c, f + 4, tilt=s * 8.0, i="smooth")
        bud(c, f + 6, nod=4.0, tilt=s * 10.0, i="smooth")
        fx(c, f, glow=0.35, i="out")
        fx(c, f + 9, glow=0.15)
    _bob(c, f10, 0.0)
    clasp(c, f8 - 6, z=0.215, i="ease")
    clasp(c, f10 - 4, z=0.215, i="ease")
    lids(c, f8 - 4, up=0.0, low=0.05, shape=OPEN, i="ease")
    gaze(c, f8, 0.0, 0.05, pupil=1.18, i="ease")
    mouth(c, f8, shape=SMILE, open_=0.0, width=0.7, i="ease")
    fx(c, f8, blush=0.45)
    # beat 10: it leans in to you, its head cocked deep, its bud bowing over, its eyes sparkling, a mitten held out:
    # "you too?"; the leaves held open wide, faces to you, its glow up
    body(c, f10, tilt=-6.0, x=-0.012, turn=-10.0, lean=6.0, i="out")
    body(c, f10 + 10, tilt=-6.0, x=-0.012, turn=-9.0, lean=5.0, i="ease")
    head(c, f10, tilt=-14.0, down=4.0, i="out")
    head(c, f10 + 10, tilt=-13.0, down=3.0, i="ease")
    stem(c, f10 + 3, lean=8.0, tilt=-10.0, i="out")
    bud(c, f10 + 5, nod=20.0, tilt=-26.0, i="out")
    bud(c, f10 + 12, nod=18.0, tilt=-22.0, i="ease")
    sq += [(f10, 0.95, "out"), (f10 + 7, 1.02, "smooth")]
    leaf_pose(c, f10 - 2, "rest", layer="turn")
    leaf_pose(c, f10 + 4, "fan", k=1.0, i="out", layer="turn")
    leaf_pose(c, f11, "fan", k=0.85, i="ease", layer="turn")
    leaf_pose(c, f11 + 9, "rest", i="ease", layer="turn")
    _offer(c, f10 + 2, i="out")
    _offer(c, f10 + 11, i="ease")
    arm(c, "R", f10 + 2, raise_=16.0, fwd=14.0, elbow=40.0, wrist=6.0, i="ease")
    fingers(c, "R", f10 + 2, "relaxed")
    lids(c, f10 + 1, up=0.0, low=0.0, shape=SPARKLE, i="snap")
    gaze(c, f10 + 1, 0.0, 0.12, pupil=1.25, i="ease")
    mouth(c, f10 + 2, shape=OPEN_SMILE, open_=0.25, width=0.4, i="ease")
    fx(c, f10, glow=0.55, blush=0.55, i="out")
    # beat 11: straightens up, a happy shrug of the leaves, the mittens parting
    body(c, f11, tilt=0.0, x=0.0, turn=0.0, lean=1.0, i="out")
    head(c, f11 + 2, tilt=0.0, down=0.0, i="smooth")
    stem(c, f11 + 4, lean=0.0, tilt=0.0, i="smooth")
    bud(c, f11 + 6, nod=-6.0, tilt=0.0, i="smooth")
    bud(c, f11 + 12, nod=4.0, tilt=0.0, i="smooth")
    sq += [(f11, 0.95, "out"), (f11 + 6, 1.04, "out"), (f11 + 11, 1.0, "ease")]
    leaf_flap(c, f11 + 1, amp=0.7, layer="flap")
    for sd in ("L", "R"):
        arm(c, sd, f11 + 4, raise_=34.0, fwd=10.0, elbow=30.0, wrist=-10.0, i="out")
        fingers(c, sd, f11 + 4, "spread")
    lids(c, f11 + 1, up=0.95, low=0.0, shape=HAPPY, i="snap")
    mouth(c, f11 + 1, shape=OPEN_SMILE, open_=0.45, width=0.6, i="snap")
    fx(c, f11 + 6, glow=0.15, blush=0.4)

    # ---------------------------------------------------------------- bar 4: the gust
    # the sway again, wider, the breeze rising: the leaves stream further each beat
    for b, s, tilt in ((12, 1.0, 16.0), (13, -1.0, 16.0), (14, 1.0, 12.0)):
        _sway(c, _b(b), s, sq, tilt=tilt, last=b == 14)
    wind(c, _b(12) - 6, 0.0, i="smooth")
    wind(c, _b(12) + 4, 0.35, i="smooth")
    wind(c, _b(13) + 4, -0.55, i="smooth")
    wind(c, _b(14) + 4, 0.7, i="smooth")
    lids(c, _b(12), up=0.0, low=0.0, shape=OPEN, i="ease")
    mouth(c, _b(12), shape=OPEN_SMILE, open_=0.35, width=0.6, i="ease")
    gaze(c, _b(12), 0.0, 0.15, pupil=1.15, i="ease")
    # the gust: it sits down into its pot, both mittens grab its rim, the leaves fold in, eyes squeezed shut, a
    # brave little smile; turned round, the stem, the bud and the leaves pressed back against the turn
    body(c, GRIP, tilt=3.0, x=0.008, turn=0.0, lean=-2.0, i="smooth")
    body(c, GRIP + 6, tilt=0.0, x=0.0, turn=0.0, lean=-3.0, i="ease")
    body(c, N - 6, tilt=0.0, x=0.0, turn=0.0, lean=-2.0, i="smooth")
    head(c, GRIP + 4, tilt=0.0, down=0.0, i="smooth")
    head(c, N - 6, tilt=0.0, down=0.0, i="smooth")
    stem(c, GRIP + 6, tilt=0.0, i="smooth")
    bud(c, GRIP + 6, nod=-4.0, tilt=0.0, i="smooth")
    bud(c, GRIP + 14, nod=-8.0, tilt=-8.0, i="smooth")
    stem(c, N - 6, tilt=-8.0, i="smooth")
    for sd in ("L", "R"):
        c.plant(sd, GRIP + 2, w=1.0, off=(0.0, 0.0, 0.0), i="smooth")
        c.plant(sd, N - 4, w=1.0, off=(0.0, 0.0, 0.0), i="smooth")
    sq += [(GRIP + 1, 1.0, "ease"), (GRIP + 6, 0.935, "out"), (TURN, 0.94, "ease"), (N - 5, 0.95, "ease")]
    hands_on_rim(c, GRIP + 4, i="out")
    hands_on_rim(c, N - 3, i="ease")
    _sway_rest(c, GRIP + 8)
    leaf_pose(c, GRIP - 2, "rest", layer="turn")
    leaf_pose(c, GRIP + 6, "hug", i="out", layer="turn")
    leaf_pose(c, N - 4, "hug", k=0.85, i="ease", layer="turn")
    wind(c, GRIP + 6, 0.2, i="smooth")
    wind(c, TURN - 2, 0.0, i="smooth")
    wind(c, TURN + 4, -0.75, i="smooth")
    wind(c, N - 6, -0.5, i="smooth")
    wind(c, N - 1, 0.0, i="smooth")
    lids(c, GRIP + 2, up=1.0, low=0.0, shape=CLOSED, i="snap")
    mouth(c, GRIP + 2, shape=SMILE, open_=0.0, width=0.2, i="ease")
    mouth(c, TURN + 2, shape=O, open_=0.3, width=-0.2, i="ease")
    fx(c, GRIP + 4, glow=0.2, blush=0.5)
    gaze(c, GRIP + 2, 0.0, 0.0, pupil=1.0)

    squash_track(c, sorted(sq))
    follow(c, plant=0.9, leaves_=0.7, limbs=0.3)
    return c
