"""Caillou's dance: `dance_loop`, sixteen beats at 120 bpm (four bars, 15 frames a beat), the engine's heavy spin
on the last bar (src/motion/body.rs, `STONE_SPIN`: it leans back from beat 13, turns from beat 14 to 15.5 in the
screen's plane, eased in and out, and settles on frame 240 = frame 0).

A stone dances because it cannot help it, and it is a little embarrassed to be seen. It never leaves the ground
with both feet: it stomps, heavy, from foot to foot, tipped well over the foot that lands, the other one lifted out
to its side under the raised edge of its shell and its arm thrown up on that side, a seesaw; the crystals flare on
each stomp and ring after it. It gets into it, tips further each beat, both arms up on the last two, overdoes it on
beat 8 and nearly topples, windmilling, catches itself with a clumsy double stomp (the first foot down early),
freezes half a beat, glances at you, blushes, tries a small stomp, then rocks its whole shell like a pair of
maracas; the last bar it plants its feet, charges its crystals, and takes its heavy turn with its arms out like a
tightrope walker, landing with a thud and a puff of dust.

Every stomp is on the beat (the foot down, the thud, the crystals' flash); the arms come 3 frames after, the
crystals ring 2 frames after. Beats are counted from 0 here (beat b on frame 15 b), as the engine counts them.
"""

import caillou_spec as S
from caillou_clips import (CALM, FLASH, FLICKER, TWINKLE, Clip, arm, body, crystal_follow, flail, fx, gaze,
                           geode, limb_follow, lids, mouth, osc, rattle, reach, thud)

BEAT = 15
N = 16 * BEAT
# STONE_SPIN: leaning back from beat 13, the turn from beat 14 to 15.5, round and settled by 16
WINDUP = 13 * BEAT
TURN = 14 * BEAT
ROUND = int(15.5 * BEAT)

# eye shapes and mouth shapes (caillou_spec CTRL)
OPEN, HAPPY, CLOSED, DIZZY, WIDE, SPARKLE = range(6)
SMILE, O, WOBBLY, OPEN_SMILE, YAWN, CHEW, FLAT, POUT = range(8)

# where each foot lands (out from its rest, meters): a little wide, the same spot every time, so it never skates
LAND_OUT = 0.015


def _b(n):
    return int(round(n * BEAT))


def _side(s):
    """The foot (and arm) on side s: +1 its left (screen right, +X), -1 its right."""
    return "L" if s > 0 else "R"


def _foot(c, s, f, out=0.0, up=0.0, toe=0.0, roll=0.0, i="ease"):
    """The foot on side s planted `out` meters out from where it lands and `up` off the floor (world), its toe
    turned up `toe` degrees and its sole rolled `roll` degrees outward."""
    side = _side(s)
    c.plant(side, f, w=1.0, off=(s * (LAND_OUT + out), 0.0, up), i=i)
    c.k("foot_" + side, f, rot=(-toe, -s * roll, 0.0), i=i)


def _down(c, s, f, i="in"):
    _foot(c, s, f, i=i)


def _lift(c, s, f, h, out, i="out"):
    """The foot on side s up and out to its side: under the raised edge of the tipped shell, where it shows."""
    _foot(c, s, f, out=out, up=h, toe=12.0, roll=8.0, i=i)


def _raise(c, s, f0, f1, h, out):
    """The foot on side s leaves the floor at f0 (straight up first, so it never scrapes or skates) and is up and
    out at f1."""
    _down(c, s, f0, i="out")
    _foot(c, s, f0 + 2, out=0.0, up=0.022, i="ease")
    _lift(c, s, f1, h, out, i="in")


def _arm_up(c, s, f, raise_=118.0, ls=1.4, hand=-14.0, i="ease"):
    """Thrown up beside its crystals, the root climbed up its flank (as its ta-da's)."""
    up = 0.095 * min(1.0, max(0.0, (raise_ - 40.0) / 78.0))
    arm(c, _side(s), f, raise_=raise_, hand=hand, slide=(-0.012 * up / 0.095, 0.0, up), ls=ls, hls=1.0, i=i)


def _arm_down(c, s, f, raise_=-18.0, hand=10.0, i="ease"):
    arm(c, _side(s), f, raise_=raise_, hand=hand, slide=(0.0, 0.0, 0.0), ls=1.0, hls=1.0, i=i)


def _stomp(c, f, s, tilt, x=0.045, lift=0.07, out=0.10, arms=True, flare=1.0, ring=True, next_in=True,
           settle=True, squash=0.98, both=False):
    """A stomp of the foot on side s on frame f: the shell lands tipped `tilt` degrees over it, a thud, the
    crystals flare; the other foot lifts out to its side (the next stomp's) while the weight stays over this one,
    tipping a little further, then the shell swings across, slow to start, stopping dead on the next beat."""
    body(c, f, tilt=s * tilt, x=s * x, turn=s * 8.0, lean=3.0, z=-0.02, i="out")
    if settle:
        body(c, f + 6, tilt=s * (tilt + 3.0), x=s * (x + 0.006), turn=s * 6.0, lean=1.0, z=0.004, i="ease")
        body(c, f + 10, tilt=s * (tilt + 2.0), x=s * x, turn=s * 4.0, lean=0.0, z=0.006, i="in")
    # a lighter thud than a square one: squashed tipped over, the shell would shear its planted foot along
    thud(c, f, squash, i="out")
    thud(c, f + 5, 1.0)
    # the feet: this one down on the beat; the other lifts out and stays up until it stomps in its turn
    _down(c, s, f, i="ease")
    if next_in:
        _raise(c, -s, f + 2, f + 8, lift, out)
        _lift(c, -s, f + 11, lift * 0.9, out * 0.9, i="in")
    # the arms seesaw in the screen's plane, 3 frames behind: down on the stomping side, up on the lifted side
    if both:
        # carried away: both arms thrown up, a little woo
        _arm_up(c, s, f + 3, raise_=112.0, i="out")
        _arm_up(c, -s, f + 3, i="out")
        _arm_up(c, s, f + 11, raise_=100.0, ls=1.35, i="in")
        _arm_up(c, -s, f + 11, raise_=108.0, ls=1.35, i="in")
    elif arms:
        _arm_down(c, s, f + 3, i="out")
        _arm_up(c, -s, f + 3, i="out")
        _arm_down(c, s, f + 11, raise_=-10.0, i="in")
        _arm_up(c, -s, f + 11, raise_=108.0, ls=1.35, i="in")
    # the crystals flare on the beat and ring 2 frames after; the light breathes down between
    fx(c, f, light=0.95 * flare, i="snap")
    fx(c, f + 9, light=0.28)
    geode(c, f, bristle=0.75 * flare, i="snap")
    geode(c, f + 9, bristle=0.2)
    if ring:
        rattle(c, f + 2, 8, amp=3.0 * flare, period=3)


def dance_loop():
    c = Clip("dance_loop", N, True, 1, "S Q F M",
             "A stone that cannot help dancing: it stomps from foot to foot, tipped over the foot that lands, the "
             "other lifted out to its side and that arm thrown up, the crystals flaring on each stomp; it gets into "
             "it, both arms up, nearly topples, windmills, catches itself with a clumsy double stomp, glances at you "
             "and blushes, then rocks its whole shell like a pair of maracas, its crystals jingling; it charges them "
             "and takes its heavy turn arms out like a tightrope walker, landing with a thud and a puff of dust")
    c.event("beat", 0)
    c.event("dust_puff", _b(8))
    c.event("dust_puff_2", ROUND)
    c.event("sparkle", ROUND + 1)
    c.k("root", 0, loc=(0, 0, 0.0))
    geode(c, 0, flicker=0.0, mode=TWINKLE, i="const")
    fx(c, 0, blush=0.4, inner=0.0)

    # ---------------------------------------------------------------- bars 1 and 2: the stomp, growing
    groove = [(0, -1, 19.0), (1, 1, 19.0), (2, -1, 20.0), (3, 1, 20.0),
              (4, -1, 21.0), (5, 1, 23.0), (6, -1, 25.0)]
    for b, s, tilt in groove:
        _stomp(c, _b(b), s, tilt, x=0.055 + 0.002 * (tilt - 19.0), lift=0.07 + 0.003 * (tilt - 19.0),
               out=0.12 + 0.004 * (tilt - 19.0), both=b in (5, 6))
    # bar 1: eyes shut, a shy smile; bar 2: eyes open, watching its feet, a bigger smile
    lids(c, 0, up=0.0, low=0.0, shape=HAPPY, brow=2.0, i="const")
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.35, i="const")
    gaze(c, 0, 0.0, -0.2, pupil=1.0, wet=0.0, i="const")
    lids(c, _b(4) - 2, up=0.08, low=0.1, shape=OPEN, brow=3.0, i="const")
    mouth(c, _b(4), shape=OPEN_SMILE, open_=0.35, width=0.3, i="const")
    for b, s, _ in groove[4:]:
        gaze(c, _b(b), 0.35 * s, -0.55, pupil=1.0, i="snap")
    fx(c, _b(4), blush=0.5)

    # ---------------------------------------------------------------- beat 7: too far
    f7 = _b(7)
    s = 1.0
    _stomp(c, f7, s, 26.0, x=0.068, arms=False, next_in=False, settle=False)
    # the stomp lands but the shell keeps going, over its left foot, the right one swinging up
    body(c, f7 + 4, tilt=33.0, x=0.08, turn=6.0, lean=-2.0, z=-0.012, i="ease")
    body(c, f7 + 8, tilt=38.0, x=0.088, turn=4.0, lean=-4.0, z=-0.016, i="ease")
    body(c, f7 + 10, tilt=36.0, x=0.085, turn=3.0, lean=-3.0, z=-0.016, i="in")
    _raise(c, -s, f7 + 1, f7 + 6, 0.10, 0.14)
    _lift(c, -s, f7 + 9, 0.11, 0.15, i="in")
    # both arms shoot out and windmill (the flail layer over a pose out to the sides)
    arm(c, "L", f7 + 2, raise_=55.0, hand=-10.0, slide=(0.0, 0.0, 0.0), ls=1.25, i="snap")
    arm(c, "R", f7 + 2, raise_=55.0, hand=-10.0, slide=(0.0, 0.0, 0.0), ls=1.25, i="snap")
    arm(c, "L", f7 + 11, raise_=50.0, hand=-10.0, slide=(0.0, 0.0, 0.0), ls=1.2, i="ease")
    arm(c, "R", f7 + 11, raise_=50.0, hand=-10.0, slide=(0.0, 0.0, 0.0), ls=1.2, i="ease")
    flail(c, f7 + 2, f7 + 14, period=6.0, amp=26.0, base=0.0, ramp=1)
    lids(c, f7 + 2, up=0.0, low=0.0, shape=WIDE, brow=8.0, i="const")
    gaze(c, f7 + 2, -0.1, 0.25, pupil=0.7, i="snap")
    mouth(c, f7 + 2, shape=O, open_=0.6, width=0.0, i="const")
    geode(c, f7 + 3, bristle=0.9, flicker=0.8, mode=FLICKER, i="snap")
    rattle(c, f7 + 3, 12, amp=4.0, period=3, layer="rattle_b")

    # ---------------------------------------------------------------- bar 3: caught, embarrassed, then the shimmy
    f8 = _b(8)
    # the right foot slams down early (f8 - 3), the shell rights itself, the left one stamps on the beat
    _down(c, -s, f8 - 3, i="ease")
    body(c, f8 - 3, tilt=6.0, x=0.012, turn=0.0, lean=2.0, z=-0.01, i="out")
    thud(c, f8 - 3, 0.98, i="out")
    thud(c, f8 - 1, 1.0, i="in")
    _down(c, s, f8 - 3, i="out")
    _foot(c, s, f8 - 1, up=0.03, toe=8.0, i="in")
    _down(c, s, f8, i="ease")
    body(c, f8, tilt=0.0, x=0.0, turn=0.0, lean=3.0, z=-0.014, i="out")
    thud(c, f8, 0.97, i="out")
    thud(c, f8 + 5, 1.0)
    fx(c, f8, light=1.0, blush=0.75, i="snap")
    fx(c, f8 + 10, light=0.3)
    geode(c, f8, bristle=0.8, flicker=0.0, mode=FLASH, i="snap")
    geode(c, f8 + 4, mode=TWINKLE, i="const")
    geode(c, f8 + 10, bristle=0.1)
    rattle(c, f8 + 2, 8, amp=3.0, period=3)
    # frozen half a beat: its eyes slide to you, a sheepish smile, mittens held together in front of it
    body(c, f8 + 7, tilt=0.0, x=0.0, turn=0.0, lean=5.0, z=-0.01, i="ease")
    lids(c, f8, up=0.0, low=0.0, shape=WIDE, brow=6.0, i="const")
    gaze(c, f8, 0.2, -0.3, pupil=1.0, i="snap")
    gaze(c, f8 + 6, 0.0, 0.05, pupil=1.15)
    lids(c, f8 + 4, up=0.12, low=0.15, shape=OPEN, brow=7.0, i="const")
    mouth(c, f8, shape=WOBBLY, open_=0.1, width=0.2, i="const")
    mouth(c, f8 + 8, shape=SMILE, open_=0.0, width=0.1, i="const")
    for sd in ("L", "R"):
        reach(c, sd, f8 + 4, 0.05, 0.27, out=0.05, bend=-20.0, i="out")
        reach(c, sd, f8 + 8, 0.05, 0.27, out=0.05, bend=-20.0)
    # beat 9: a small stomp, testing, the mittens parting for balance
    _stomp(c, _b(9), -1.0, 10.0, x=0.028, lift=0.045, out=0.06, arms=False, flare=0.7)
    _raise(c, -1.0, _b(8) + 7, _b(8) + 12, 0.045, 0.06)
    for sd in ("L", "R"):
        arm(c, sd, _b(9), raise_=35.0, hand=-6.0, slide=(0.0, 0.0, 0.0), ls=1.1, hls=1.0, i="out")
    gaze(c, _b(9), -0.2, -0.45, i="snap")
    lids(c, _b(9) + 4, up=0.0, low=0.0, shape=HAPPY, brow=3.0, i="const")
    mouth(c, _b(9) + 4, shape=OPEN_SMILE, open_=0.3, width=0.35, i="const")
    _arm_down(c, 1.0, _b(9) + 7, raise_=20.0, i="ease")
    _arm_down(c, -1.0, _b(9) + 7, raise_=20.0, i="ease")
    # beats 10 and 11: reassured, it lets go: square on both feet, both mittens up, it shakes its shell side to
    # side on every half beat like a pair of maracas, its crystals jingling and flashing with it
    f10, f11 = _b(10), _b(11)
    _down(c, 1.0, f10, i="ease")
    _down(c, -1.0, f10, i="ease")
    _raise(c, 1.0, f11 + 9, f11 + 12, 0.05, 0.07)
    # the whole stone rocks from side to side on every half beat, down on the beat, the crystals jingling after
    # it (a shake a half beat long: it still reads drawn at 15 frames a second, a fast tempo included)
    for k in range(4):
        f = f10 + 7.5 * k
        r = 1.0 if k % 2 == 0 else -1.0
        body(c, f, tilt=13.0 * r, x=0.03 * r, turn=5.0 * r, lean=2.0, z=-0.018 if k % 2 == 0 else -0.006, i="out")
    body(c, f11 + 13, tilt=-6.0, x=-0.012, turn=-3.0, lean=0.0, z=0.004, i="in")
    for f in (f10, f11):
        thud(c, f, 0.98, i="out")
        thud(c, f + 4, 1.0)
    sh0 = f10 + 2
    for k, b in enumerate(S.CRYSTAL_BONES):
        osc(c, b, "rot", k % 2, 9.0 if k % 2 == 0 else -7.0, 7.5, f0=sh0 + 1, f1=sh0 + 1 + 7.5 * 3.0,
            layer="shimmy")
        c.k(b, 0, rot=(0, 0, 0), layer="shimmy")
    for sd in ("L", "R"):
        arm(c, sd, f10 + 3, raise_=118.0, hand=-14.0, slide=(-0.012, 0.0, 0.095), ls=1.4, hls=1.0, i="out")
        arm(c, sd, f11 + 6, raise_=114.0, hand=-14.0, slide=(-0.012, 0.0, 0.09), ls=1.38, hls=1.0, i="ease")
        osc(c, "hand_" + sd, "rot", 1, 16.0, 7.5, f0=sh0, f1=sh0 + 7.5 * 3.0, layer="wag")
        c.k("hand_" + sd, 0, rot=(0, 0, 0), layer="wag")
    _arm_down(c, 1.0, f11 + 13, raise_=-6.0, i="ease")
    _arm_up(c, -1.0, f11 + 13, raise_=90.0, i="ease")
    # the light pulses with every shake
    for k in range(8):
        fx(c, f10 + 3.75 * k, light=0.95 if k % 2 == 0 else 0.45, i="ease")
    fx(c, f11 + 12, light=0.35)
    geode(c, f10, bristle=0.85, i="snap")
    geode(c, f11 + 12, bristle=0.25)
    lids(c, f10, up=0.0, low=0.0, shape=HAPPY, brow=0.0, i="const")
    mouth(c, f10, shape=OPEN_SMILE, open_=0.55, width=0.5, i="const")
    c.event("sparkle_2", f10 + 4)

    # ---------------------------------------------------------------- bar 4: the big turn
    f12 = _b(12)
    _stomp(c, f12, 1.0, 17.0, x=0.045, lift=0.05, out=0.07)
    # it plants both feet wide, square, arms drawn in; the crystals charge
    _down(c, -1.0, WINDUP, i="ease")
    body(c, f12 + 11, tilt=4.0, x=0.01, turn=2.0, lean=0.0, z=-0.004, i="in")
    body(c, WINDUP, tilt=0.0, x=0.0, turn=0.0, lean=-2.0, z=-0.02, i="out")
    body(c, WINDUP + 6, tilt=0.0, x=0.0, turn=0.0, lean=-5.0, z=-0.025, i="ease")
    thud(c, WINDUP, 0.975, i="out")
    thud(c, WINDUP + 4, 1.0)
    for sd in ("L", "R"):
        arm(c, sd, WINDUP + 4, raise_=-14.0, hand=12.0, slide=(0.0, 0.0, 0.0), ls=0.95, i="ease")
    lids(c, f12 + 8, up=0.1, low=0.12, shape=OPEN, brow=-9.0, i="const")
    gaze(c, f12 + 8, 0.0, 0.0, pupil=0.9)
    mouth(c, f12 + 8, shape=POUT, open_=0.0, width=-0.3, i="const")
    fx(c, f12 + 9, light=0.3)
    fx(c, TURN, light=0.98, blush=0.5, i="in")
    geode(c, f12 + 9, bristle=0.1)
    geode(c, TURN, bristle=1.0, i="in")
    # the turn: arms out wide, a tightrope walker, eyes wide, impressed with itself
    for sd in ("L", "R"):
        arm(c, sd, TURN - 2, raise_=48.0, hand=-8.0, slide=(0.0, 0.0, 0.0), ls=1.15, i="out")
        arm(c, sd, ROUND - 2, raise_=44.0, hand=-6.0, slide=(0.0, 0.0, 0.0), ls=1.15, i="ease")
        arm(c, sd, ROUND + 5, raise_=0.0, hand=4.0, slide=(0.0, 0.0, 0.0), ls=1.0, i="ease")
    body(c, TURN, tilt=0.0, x=0.0, turn=0.0, lean=-2.0, z=-0.01, i="ease")
    lids(c, TURN - 2, up=0.0, low=0.0, shape=WIDE, brow=4.0, i="const")
    mouth(c, TURN - 2, shape=O, open_=0.5, width=0.0, i="const")
    gaze(c, TURN, 0.0, 0.15, pupil=0.8)
    geode(c, TURN, mode=FLICKER, flicker=0.3, i="const")
    # settled: a thud, the crystals flash and ring, a relieved smile; the right foot lifts for beat 0
    body(c, ROUND, tilt=0.0, x=0.0, turn=0.0, lean=2.0, z=-0.016, i="out")
    thud(c, ROUND, 0.97, i="out")
    thud(c, ROUND + 4, 1.0)
    fx(c, ROUND, light=1.0, blush=0.6, i="snap")
    fx(c, ROUND + 6, light=0.4)
    geode(c, ROUND, bristle=0.9, flicker=0.0, mode=FLASH, i="snap")
    geode(c, ROUND + 3, mode=TWINKLE, i="const")
    geode(c, ROUND + 6, bristle=0.3)
    rattle(c, ROUND + 1, 6, amp=3.0, period=3, layer="rattle_b")
    lids(c, ROUND, up=0.0, low=0.0, shape=HAPPY, brow=2.0, i="const")
    mouth(c, ROUND, shape=OPEN_SMILE, open_=0.4, width=0.4, i="const")
    body(c, N - 4, tilt=-4.0, x=-0.012, turn=-2.0, lean=2.0, z=-0.008, i="in")
    _raise(c, -1.0, ROUND + 1, N - 3, 0.035, 0.04)
    limb_follow(c, 0.5)
    crystal_follow(c, 1.0)
    return c
