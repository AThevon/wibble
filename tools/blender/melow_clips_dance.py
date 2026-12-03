"""Melow's dance: `dance_loop`, sixteen beats at 120 bpm (four bars, 15 frames a beat), the engine's spin on the
last bar (src/motion/body.rs, `dance_turns`, `LAZY_SPIN`: turned back from beat 13.5, the whole turn in the screen's
plane from beat 14, slow to get going and slow to stop, round by beat 15.75, settled on frame 240 = frame 0).

Lazy, laconic, never indifferent. The others dance on every beat; the melow dances on one beat in two (half time),
unhurried: a step out to one side and the hips with it, the top rolling back the other way, the other foot touching
in beside it, and a snap of the fingers on the backbeat, the brows going up with it, its lips pursed; the head keeps
the pulse with a nod on every beat. Nothing ever snaps into place but its fingers. Once a phrase it glides, both feet
sliding, leaning back, and stops to check over its glasses that you are watching, a brow up; a nod to you, the glasses
pushed back up (a ting). Then it laces its hands behind its head, leans back into them, crosses its ankles and lets
the music turn it round, as in a hammock.

Every hit is on the beat (the step's dip, the touch, the snap); the crown rolls after the hips 4 frames late, the
arms after the body, the stem and the leaf after everything. Beats are counted from 0 here (beat b on frame 15 b),
as the engine counts them.
"""

from mathutils import Vector

import melow_spec as S
from melow_clips import (CLOSED, HAPPY, O, OPEN, SMILE, Clip, _frame, arm, arm_to, body, bridge_point, brows,
                         fingers, fingertip, follow, fx, gaze, glasses, hand_by_head, hand_on_hip, head, lens, leg,
                         lids, meant_behind, mouth, osc, shoulder, shoulder_at, snap_fingers, squash_track)

BEAT = 15
N = 16 * BEAT
W = 0.04            # how far a step goes out to its side (meters, off the foot's rest)
# the spin (the engine's LAZY_SPIN): turned back from 202.5, the turn from 210, round by 236
LACE = 194           # its hands laced behind its head
TURN = 210
ROUND = 236


def _b(n):
    return int(round(n * BEAT))


def _sd(s):
    """The side s: +1 its left (screen right, +X), -1 its right."""
    return "L" if s > 0 else "R"


# ------------------------------------------------------------------ arms (authored for the left side, body frame)
def _low(c, s, f, i="smooth", out=0.0):
    """The arm on side s hanging loose and a little out, the elbow soft; `out` swings it further out."""
    sd = _sd(s)
    arm(c, sd, f, raise_=16.0 + out, fwd=4.0, elbow=26.0, wrist=12.0, i=i)
    fingers(c, sd, f, "relaxed", i=i)


SNAP_AT = (0.42, -0.12, 0.565)


def _snap(c, s, f, name):
    """A snap with the hand on side s out by its shoulder, the elbow dropped, landing on frame f (ready 2 frames
    before): the note floats up from it."""
    snap_fingers(c, _sd(s), f - 2, at=SNAP_AT)
    c.event(name, f)


def _nod(c, f, amp=7.0):
    """A crisp little nod landing on the beat f (down by f, back up over 8 frames)."""
    head(c, f - 4, down=0.0, i="smooth", layer="nod")
    head(c, f, down=amp, i="out", layer="nod")
    head(c, f + 8, down=0.0, i="ease", layer="nod")


def _hammock(c, f, i="ease"):
    """Both hands laced behind the top of its head, the shoulders slid up its sides and the elbows out wide and
    up past its outline like a hammock's ends: the pose reads from the front, where hands behind a round head
    alone would not."""
    for sd in ("L", "R"):
        meant_behind(c, sd, f)
        arm_to(c, sd, f, (0.17, 0.14, 0.70), root=shoulder_at(-10.0, 0.60), pole=(1.0, 0.0, 0.6),
               hand=(-0.6, 0.5, 0.2), thumb=(0.0, -0.3, 1.0), i=i, clamp=True, fingers_="hold")


# the outer top corner of its left lens, off the bridge (the glasses at rest)
_RIM_X, _RIM_Z = 0.19, S.GL_Z + 0.5 * S.LENS_H
RIM = (_RIM_X, S.glasses_back_y(_RIM_X, _RIM_Z) - S.RIM_FRONT[0] - 0.014 - S.BRIDGE[1], _RIM_Z - S.BRIDGE[2])


def _push_rim(c, f, down, head_rot=(0.0, 0.0, 0.0), i="ease", approach=None):
    """The index fingertip on the outer top corner of its left lens, the hand out beside the frame, off the
    lenses (the glasses `down` as glasses() keys them, the crown as head() does): the finger that slides them
    down its nose and pushes them back up. `approach` (x out, y toward the viewer, z down, meters) holds it that
    far off, on its way in."""
    tip = Vector(bridge_point(down, head_rot, off=RIM))
    if approach is not None:
        tip += Vector((approach[0], -approach[1], -approach[2]))
    hd = Vector((-0.75, 0.25, 0.65)).normalized()     # the fingers turned back to the frame: the palm before it
    thumb = Vector((0.0, -1.0, -0.1)).normalized()
    palm = tip - _frame(hd, thumb) @ fingertip(None, "index")
    arm_to(c, "L", f, tuple(palm), root=shoulder_at(25.0, 0.52), pole=(0.8, 0.0, -0.6), hand=tuple(hd),
           thumb=tuple(thumb), i=i, clamp=True, fingers_="point")


def _bob(c, f, dz=-0.03):
    """The pulse while it glides, looks and laces up: the melon dips on the beat f and lifts after it."""
    body(c, f, z=dz, i="out", layer="bob")
    body(c, f + 7, z=0.004, i="smooth", layer="bob")


# ------------------------------------------------------------------ the feet: a step-touch at half time
# a shoe stepped out to its side rolls on its inner edge as the leg slants out: its target raised so that edge
# stays on the floor
STEP_Z = 0.011
TOUCH = (0.03, -0.012, 0.032)   # a toe touched in beside the other foot (its x toward the other side)


def _foot_cycle(c, s, f, lo=0, hi=N):
    """The foot on side s steps out on frame f and carries the weight two beats; it lifts, touches in beside the
    other foot on its toe on the next beat but one, and lifts again to step out on f + 60. Only the keys from
    frame lo to hi."""
    sd = _sd(s)
    for df, off, rot, i in ((0, (s * W, 0.0, STEP_Z), 0.0, "ease"), (32, (s * W, 0.0, STEP_Z), 0.0, "smooth"),
                            (39, (-s * 0.01, -0.006, 0.028), 8.0, "smooth"),
                            (45, (-s * TOUCH[0], TOUCH[1], TOUCH[2]), 18.0, "ease"),
                            (49, (-s * TOUCH[0], TOUCH[1], TOUCH[2]), 18.0, "smooth"),
                            (54, (s * 0.01, -0.006, 0.03), -6.0, "smooth")):
        if lo <= f + df <= hi:
            c.plant(sd, f + df, w=1.0, off=off, i=i)
            c.k("foot_" + sd, f + df, rot=(rot, 0.0, 0.0), i=i)


# ------------------------------------------------------------------ the groove
def _step(c, f, s, sq, snap=True, name="finger_snap", wave=False, after=True):
    """A step out to side s on frame f, the hips out over it, the top rolled back the other way, a dip; the touch
    on the next beat (f + 15), a snap with the other hand out by its shoulder (`wave`: rolled up into it from a slow
    wave out to its side)."""
    # (landing out of the turn on frame 0 it is not over quite as far yet)
    k = 0.4 if f == 0 else 1.0
    body(c, f, tilt=12.0 * s * k, x=0.058 * s * k, turn=8.0 * s * k, lean=-4.0, i="smooth")
    body(c, f + 15, tilt=9.0 * s, x=0.055 * s, turn=8.0 * s, lean=-4.0, i="smooth")
    # the crown leans on after the body, into the step, 4 frames late
    head(c, f + 4, tilt=6.0 * s, turn=-5.0 * s, down=1.0, i="smooth")
    head(c, f + 19, tilt=4.0 * s, turn=-3.0 * s, down=0.0, i="smooth")
    sq += [(f, 0.92, "out"), (f + 7, 1.04, "smooth"), (f + 15, 0.95, "out"), (f + 22, 1.03, "smooth")]
    if f > 0:
        _nod(c, f, 6.0)
    _nod(c, f + 15, 8.0)
    # the arm on the hip's side swings out loose with the step, then in
    _low(c, s, f + 3, out=6.0)
    _low(c, s, f + 18)
    if wave:
        # the other arm rolls out in a slow wave, the wrist leading, the fingers trailing, the head after it, and
        # up into the snap
        sd = _sd(-s)
        arm_to(c, sd, f + 2, (0.40, -0.19, 0.29), root=shoulder(0.02, 0.0, 0.0), pole=(0.7, 0.3, -0.6),
               hand=(0.2, -0.3, -0.9), thumb=(0.0, -1.0, 0.0), i="smooth", clamp=True, fingers_="relaxed")
        arm_to(c, sd, f + 8, (0.49, -0.12, 0.40), root=shoulder(0.03, 0.02, 0.0), pole=(0.7, 0.3, -0.6),
               hand=(0.5, -0.1, -0.85), thumb=(0.0, -1.0, 0.1), i="smooth", clamp=True, fingers_="open")
        head(c, f + 9, tilt=4.0 * s, turn=-12.0 * s, down=-2.0, i="smooth")
    else:
        _low(c, -s, f + 4)
    if snap:
        _snap(c, -s, f + 15, name)
        if after:
            _low(c, -s, f + 25)
        # the brows go up with the snap, the lips pursed
        brows(c, f + 12, up=0.0, tilt=-2.0, i="smooth")
        brows(c, f + 15, up=0.6, tilt=-6.0, i="out")
        brows(c, f + 24, up=0.05, tilt=-2.0, i="smooth")
        mouth(c, f + 12, shape=O, open_=0.12, width=-0.25, i="const")
        mouth(c, f + 21, shape=SMILE, open_=0.0, width=0.6, i="const")


def dance_loop():
    c = Clip("dance_loop", N, True, 1, "S Q F M",
             "A laid-back groove at half time: a step out to one side, the hips out over it and the top rolled back, "
             "the other foot touching in beside it, a snap of the fingers out by its shoulder on the backbeat, the "
             "brows up and the lips pursed, a nod on every beat; once a phrase it glides to the side leaning back, "
             "stops and looks at you over its glasses, a brow up, nods and pushes them back up (ting); then it laces "
             "its hands behind its head, leans back into them, crosses its ankles and lets the music turn it round, "
             "slowly, as in a hammock")
    c.event("beat", 0)
    c.k("root", 0, loc=(0, 0, 0))
    sq = []
    for nm in ("L", "R"):
        c.k("leg_" + nm, 0, rot=(0, 0, 0), loc=(0, 0, 0), layer="cross")
    head(c, 0, down=0.0, layer="nod")

    # ---------------------------------------------------------------- bars 1 and 2: the groove
    # the face: eyes shut behind the shades, a small grin, the brows easy; the lenses glinting a little
    lids(c, 0, up=1.0, low=0.0, shape=HAPPY, i="const")
    lens(c, 0, glint=0.2, see=0.0)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.6, i="const")
    brows(c, 0, up=0.05, tilt=-2.0)
    gaze(c, 0, 0.0, 0.0, pupil=1.0, wet=0.0)
    glasses(c, 0, 0.0)
    fx(c, 0, blush=0.2, sheen=0.15)
    names = iter(["finger_snap", "finger_snap_2", "finger_snap_3", "finger_snap_4", "finger_snap_5"])
    for b, s in ((0, 1.0), (2, -1.0), (4, 1.0), (6, -1.0)):
        _step(c, _b(b), s, sq, name=next(names), wave=b == 6, after=b != 6)
    # the feet, a step-touch: each foot steps out every four beats, touches in between; the right one landed out
    # of the turn, touches in on beat 1
    _foot_cycle(c, -1.0, -30, lo=0)
    _foot_cycle(c, 1.0, 0)
    _foot_cycle(c, -1.0, 30)
    _foot_cycle(c, 1.0, 60, hi=_b(7) + 4)
    _foot_cycle(c, -1.0, 90, hi=90)

    # ---------------------------------------------------------------- bar 3: the glide and the look
    g0, g1 = _b(8), _b(8) + 26
    f10, f11 = _b(10), _b(11)
    # the right foot, out from beat 6, and the left one, touched in beside it on 7, set down flat and both slide to
    # its left, the left on its toe the first half, the right the second; it leans back, the hips leading, smooth
    c.plant("R", g0 - 6, w=1.0, off=(-W, 0.0, STEP_Z), i="ease")
    c.plant("L", g0, w=1.0, off=(-0.03, -0.004, 0.02), i="smooth")
    c.k("foot_L", g0, rot=(12.0, 0.0, 0.0), i="smooth")
    c.k("foot_L", g0 + 13, rot=(0.0, 0.0, 0.0), i="smooth")
    c.k("foot_R", g0 - 6, rot=(0.0, 0.0, 0.0), i="smooth")
    c.k("foot_R", g0 + 13, rot=(12.0, 0.0, 0.0), i="smooth")
    c.k("foot_R", g1, rot=(0.0, 0.0, 0.0), i="ease")
    c.plant("L", g1, w=1.0, off=(0.07, 0.0, 0.006), i="ease")
    c.plant("R", g0 + 13, w=1.0, off=(0.02, 0.0, 0.027), i="smooth")
    c.plant("R", g1, w=1.0, off=(0.055, 0.0, 0.01), i="ease")
    for sd, x, z in (("L", 0.07, 0.006), ("R", 0.055, 0.01)):
        c.plant(sd, _b(12) - 14, w=1.0, off=(x, 0.0, z), i="smooth")
    body(c, g0, tilt=-6.0, x=-0.055, turn=-6.0, lean=-6.0, i="smooth")
    body(c, g0 + 13, tilt=-13.0, x=0.0, turn=0.0, lean=-7.0, i="smooth")
    body(c, g1, tilt=-9.0, x=0.06, turn=4.0, lean=-6.0, i="ease")
    body(c, f10, tilt=-3.0, x=0.055, turn=4.0, lean=-4.0, i="ease")
    head(c, g0 + 4, tilt=-4.0, turn=-6.0, down=-3.0, i="smooth")
    head(c, g0 + 18, tilt=-5.0, turn=-4.0, down=-3.0, i="smooth")
    # a dip on every beat under the glide and the look, as under the steps
    sq += [(g0, 0.95, "out"), (g0 + 7, 1.02, "smooth"), (_b(9), 0.95, "out"), (_b(9) + 7, 1.02, "smooth"),
           (f10, 0.95, "out"), (f10 + 7, 1.02, "smooth"), (f11, 0.95, "out"), (f11 + 7, 1.02, "smooth")]
    _nod(c, g0, 7.0)
    _nod(c, _b(9), 7.0)
    # the pulse goes on under the glide, the look and the lacing up: a dip on every beat
    body(c, 0, z=0.0, layer="bob")
    body(c, g0 - 7, z=0.0, i="smooth", layer="bob")
    for b in range(8, 14):
        _bob(c, _b(b))
    body(c, TURN - 8, z=0.0, i="smooth", layer="bob")
    # the arms: the right hand on its hip, the left out to its side, flat, smoothing the air as it goes
    hand_on_hip(c, "R", g0 - 2, i="smooth")
    arm_to(c, "L", g0 - 2, (0.42, -0.18, 0.32), root=shoulder(0.02, 0.0, 0.0), pole=(0.6, 0.2, -0.8),
           hand=(0.9, -0.2, -0.3), thumb=(0.0, -1.0, 0.0), i="smooth", clamp=True, fingers_="open")
    arm_to(c, "L", g0 + 13, (0.43, -0.18, 0.34), root=shoulder(0.02, 0.0, 0.0), pole=(0.6, 0.2, -0.8),
           hand=(0.95, -0.1, -0.1), thumb=(0.0, -1.0, 0.0), i="smooth", clamp=True, fingers_="open")
    brows(c, g0, up=-0.2, tilt=-6.0, i="ease")
    mouth(c, g0, shape=SMILE, open_=0.0, width=0.45, i="ease")
    # beat 10: a finger draws the glasses down its nose: a look at you over the frame, a brow up, a smirk
    look_head = (7.0, 6.0, 0.0)
    head(c, f10 - 8, down=0.0, tilt=5.0, turn=0.0, i="smooth")
    head(c, f10 - 1, down=look_head[0], tilt=look_head[1], turn=look_head[2], i="ease")
    head(c, f11 - 2, down=look_head[0], tilt=look_head[1], turn=look_head[2], i="ease")
    _push_rim(c, f10 - 6, 0.0, head_rot=(0.0, 5.0, 0.0), i="smooth", approach=(0.03, 0.03, 0.0))
    _push_rim(c, f10 - 1, 0.85, head_rot=look_head, i="ease")
    glasses(c, f10 - 7, 0.0, i="ease")
    glasses(c, f10 - 1, 0.85, i="ease")
    _low(c, 1.0, f10 + 7, i="ease")
    hand_on_hip(c, "R", f11 + 4)
    lids(c, f10 - 4, up=0.25, low=0.1, shape=OPEN, i="const")
    gaze(c, f10 - 2, 0.0, 0.25, pupil=1.05, i="ease")
    brows(c, f10 - 1, up=1.0, tilt=-8.0, side="L", i="out")
    brows(c, f10 - 1, up=-0.25, tilt=-5.0, side="R", i="out")
    mouth(c, f10 + 3, shape=SMILE, open_=0.0, width=0.75, i="smooth")
    fx(c, f10, blush=0.35, sheen=0.15)
    # beat 11: a small nod up to you, half a smile, and the glasses pushed back up with a finger (ting)
    up_head = (-5.0, 3.0, 0.0)
    head(c, f11 + 3, down=up_head[0], tilt=up_head[1], turn=up_head[2], i="out")
    head(c, f11 + 8, down=up_head[0], tilt=up_head[1], turn=up_head[2], i="ease")
    _push_rim(c, f11 + 1, 0.85, head_rot=(4.0, 5.0, 0.0), i="smooth", approach=(0.03, 0.02, 0.0))
    _push_rim(c, f11 + 5, 0.85, head_rot=up_head, i="ease")
    _push_rim(c, f11 + 9, 0.0, head_rot=up_head, i="out")
    glasses(c, f11 + 5, 0.85, i="ease")
    glasses(c, f11 + 9, 0.0, i="out")
    c.event("glasses_push", f11 + 8)
    c.event("ting", f11 + 10)
    lens(c, f11 + 8, glint=0.2, i="smooth")
    lens(c, f11 + 11, glint=0.6, i="smooth")
    lens(c, f11 + 16, glint=0.2, i="smooth")
    lids(c, f11 + 9, up=1.0, low=0.0, shape=HAPPY, i="const")
    gaze(c, f11 + 9, 0.0, 0.0, pupil=1.0, i="ease")
    brows(c, f11 + 6, up=0.05, tilt=-2.0, i="ease")
    mouth(c, f11 + 9, shape=SMILE, open_=0.0, width=0.6, i="ease")
    fx(c, f11 + 12, blush=0.2, sheen=0.15)

    # ---------------------------------------------------------------- bar 4: one more step, and the lazy turn
    f12, f13 = _b(12), _b(13)
    # beat 12: a step out to its right, the left foot touching in on 13; the hands go up behind its head
    body(c, f12, tilt=-12.0, x=-0.06, turn=-10.0, lean=-4.0, i="smooth")
    body(c, f13, tilt=-7.0, x=-0.045, turn=-6.0, lean=-7.0, i="smooth")
    head(c, f12 + 4, tilt=-6.0, turn=4.0, down=1.0, i="smooth")
    head(c, f13 + 2, tilt=-4.0, turn=2.0, down=-4.0, i="smooth")
    sq += [(f12, 0.93, "out"), (f12 + 7, 1.035, "smooth"), (f13, 0.96, "out")]
    _nod(c, f12, 7.0)
    _nod(c, f13, 7.0)
    c.plant("R", f12 - 6, w=1.0, off=(0.02, -0.006, 0.03), i="smooth")
    c.plant("R", f12, w=1.0, off=(-W, 0.0, STEP_Z), i="ease")
    c.plant("L", f12 + 2, w=1.0, off=(0.07, 0.0, 0.006), i="smooth")
    c.plant("L", f12 + 8, w=1.0, off=(0.03, -0.006, 0.028), i="smooth")
    c.plant("L", f13, w=1.0, off=(-TOUCH[0], TOUCH[1], TOUCH[2]), i="ease")
    c.k("foot_L", f12 + 2, rot=(0.0, 0.0, 0.0), i="smooth")
    c.k("foot_L", f13 - 2, rot=(18.0, 0.0, 0.0), i="ease")
    c.k("foot_R", f12 - 6, rot=(-6.0, 0.0, 0.0), i="smooth")
    c.k("foot_R", f12, rot=(0.0, 0.0, 0.0), i="ease")
    # straight from its hip and from the glasses up behind its head, unhurried
    hand_on_hip(c, "R", f12 - 2, i="smooth")
    _hammock(c, LACE, i="ease")
    lids(c, f12, up=1.0, low=0.0, shape=CLOSED, i="const")
    mouth(c, f12, shape=SMILE, open_=0.0, width=0.75, i="ease")
    brows(c, f13, up=0.35, tilt=2.0, i="ease")
    # 13.5 to 16: the turn, reclined: lying back in its hands, its ankles crossed, legs together, as in a hammock
    body(c, TURN - 6, tilt=2.0, x=-0.015, turn=-2.0, lean=-9.0, i="smooth")
    body(c, ROUND - 4, tilt=0.0, x=0.0, turn=0.0, lean=-9.0, i="smooth")
    head(c, TURN - 4, tilt=0.0, turn=0.0, down=-6.0, i="smooth")
    head(c, ROUND - 4, tilt=0.0, turn=0.0, down=-6.0, i="smooth")
    sq += [(TURN - 6, 0.98, "smooth"), (TURN + 6, 1.02, "smooth"), (ROUND - 4, 1.01, "smooth")]
    for sd in ("L", "R"):
        c.plant(sd, TURN - 8, w=1.0, i="smooth")
        c.plant(sd, TURN - 2, w=0.0, i="smooth")
        c.plant(sd, ROUND - 2, w=0.0, i="smooth")
    c.plant("R", TURN - 8, off=(-W, 0.0, STEP_Z), i="smooth")
    c.plant("L", TURN - 8, off=(-TOUCH[0], TOUCH[1], TOUCH[2]), i="smooth")
    for sd in ("L", "R"):
        c.k("foot_" + sd, TURN, rot=(0.0, 0.0, 0.0), i="smooth")
    for sd in ("L", "R"):
        c.k("leg_" + sd, TURN - 8, rot=(0, 0, 0), loc=(0, 0, 0), i="smooth", layer="cross")
        c.k("leg_" + sd, ROUND - 2, rot=(0, 0, 0), loc=(0, 0, 0), i="smooth", layer="cross")
    for f in (TURN, ROUND - 8):
        leg(c, "L", f, out=-12.0, kick=-4.0, foot_up=-10.0, i="smooth", layer="cross")
        leg(c, "R", f, out=-26.0, kick=14.0, lift=0.012, foot_up=-14.0, i="smooth", layer="cross")
    _hammock(c, ROUND - 10, i="ease")
    mouth(c, TURN, shape=SMILE, open_=0.0, width=0.9, i="ease")
    brows(c, TURN, up=0.45, tilt=3.0, i="ease")
    fx(c, TURN, blush=0.3, sheen=0.25)
    # coming round it lets go of its head, the arms dropping loose, and lands on the step to its left (frame 0)
    for sd in ("L", "R"):
        c.plant(sd, ROUND, w=1.0, i="smooth")
    c.plant("R", ROUND, off=(-W, 0.0, STEP_Z), i="smooth")
    c.plant("L", ROUND, off=(0.01, -0.006, 0.03), i="smooth")
    # (over the shoulder by the side of its head on the way: no whirl of the hands)
    hand_by_head(c, "L", N - 4, i="smooth")
    hand_by_head(c, "R", N - 3, i="smooth")

    lids(c, ROUND, up=1.0, low=0.0, shape=HAPPY, i="const")
    mouth(c, ROUND, shape=SMILE, open_=0.0, width=0.6, i="const")
    brows(c, ROUND + 2, up=0.05, tilt=-2.0, i="ease")
    fx(c, ROUND, blush=0.2, sheen=0.15)

    squash_track(c, sorted(sq))
    osc(c, "leaf", "rot", 1, 7.0, 30, layer="sway")
    follow(c, stem_gain=0.9, limb_gain=0.25)
    return c
