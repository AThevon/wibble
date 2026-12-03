"""Tiggy's dance: `dance_loop`, sixteen beats at 120 bpm (four bars, 15 frames a beat), the engine's spin on the
last beat (src/motion/body.rs, `dance_turns`: the turn back from beat 14.5, the whole turn in the screen's plane
through beat 15, round on frame 240 = frame 0).

It does not groove, it plays the music: it hops from foot to foot batting at the beat as at a toy, flings both paws
up, wiggles its rear when it cannot wait, pounces on the downbeat; then it teases on its toes, a paw on its hip and
a claw wagged at you, leaps, boxes the air double time, and the spin is a cartwheel star. Every hit is on the beat (a landing, a paw at
the end of its bat), the ears and the tail after it; every beat changes its outline.

Beats are counted from 0 here (beat b on frame 15 b), as the engine counts them.
"""

from tiggy_clips import (HAPPY, LASH, O, OPEN, OPEN_SMILE, PROUD, PUFFED, SMILE, SWISH, Clip, arm_to,
                         arms_up, body, ear_flick, ears, follow, fx, gaze, head, jump, hop, legs, lids,
                         mood, mouth, osc, puff, shoulder, squash_track, tail_mood, tail_swish,
                         tiptoe, whiskers)

BEAT = 15
N = 16 * BEAT
# the spin (the engine's JELLY_SPIN): coiled from here, the star burst open before the turn starts on frame 225 and
# held until it is round (about frame 232)
SPIN_COIL = 214
SPIN_STAR = 222
SPIN_HOLD = 233


def _b(n):
    return int(round(n * BEAT))


# ------------------------------------------------------------------ paws (authored for the left side, body frame)
OUT = (0.385, -0.15, 0.47)         # the end of a bat: out past its cheek and up
OUT_LOW = (0.43, -0.16, 0.33)      # a jab out to its side at shoulder height (the fast bats)
COCK = (0.19, -0.33, 0.42)         # cocked in front of its cheek, ready
GUARD = (0.11, -0.34, 0.40)        # a boxer's guard under its chin
HIP = (0.292, -0.110, 0.238)       # on its hip
CHEST = (0.10, -0.31, 0.32)        # drawn in to its chest


def _paw(c, side, f, where, i="ease"):
    if where == "out":
        arm_to(c, side, f, OUT, root=shoulder(0.02, 0.07, -0.02), curl=-45.0, bend=20.0, i=i, clamp=True)
    elif where == "jab":
        arm_to(c, side, f, OUT_LOW, root=shoulder(0.02, 0.02, -0.02), curl=-40.0, bend=10.0, i=i, clamp=True)
    elif where == "cock":
        arm_to(c, side, f, COCK, root=shoulder(0.06, 0.04, 0.0), curl=30.0, bend=-20.0, i=i)
    elif where == "guard":
        arm_to(c, side, f, GUARD, root=shoulder(0.07, 0.03, 0.02), curl=35.0, bend=-25.0, i=i)
    elif where == "hip":
        arm_to(c, side, f, HIP, root=shoulder(0.0, 0.0, 0.0), bend=30.0, curl=-40.0, i=i)
    elif where == "chest":
        arm_to(c, side, f, CHEST, root=shoulder(0.06, 0.0, 0.03), bend=-20.0, curl=30.0, i=i)
    elif where == "mid":
        arm_to(c, side, f, (0.38, -0.17, 0.35), root=shoulder(0.02, 0.03, -0.01), curl=-20.0, bend=10.0, i=i,
               clamp=True)
    elif where == "high":
        # straight up beside its head, the shoulder slid up its side (the little arm cannot reach over the head)
        arm_to(c, side, f, (0.38, -0.12, 0.60), root=shoulder(0.0, 0.12, -0.02), curl=-30.0, bend=15.0, i=i,
               clamp=True)
    elif where == "up":
        arms_up(c, f, i=i, side=side, z=0.50, x=0.42, curl=-30.0, bend=15.0)
    elif where == "star":
        # out level with its shoulders: turned on its side in the spin it stays inside its window
        arm_to(c, side, f, (0.43, -0.14, 0.35), root=shoulder(0.0, 0.03, -0.02), curl=-10.0, bend=0.0, i=i,
               clamp=True)
    else:
        raise ValueError(where)


def _paws(c, f, where, i="ease"):
    for side in ("L", "R"):
        _paw(c, side, f, where, i=i)


def _feet(c, f, x=0.0, w=1.0, i="ease", lift=(0.0, 0.0), spread=0.0):
    """Both feet planted (w 1) under a body moved x sideways, `spread` meters apart more, `lift` off the floor."""
    c.plant("L", f, w=w, off=(x + spread, 0.0, lift[0]), i=i)
    c.plant("R", f, w=w, off=(x - spread, 0.0, lift[1]), i=i)


def _bounce(c, f, s, side_x=0.04):
    """One bat on the beat at frame f: it lands over its foot on side s (+1 screen right, its left foot) from the
    hop before, the paw on that side at the end of its bat, the other cocked; it springs off again at f + 5."""
    sideL = "L" if s > 0 else "R"
    other = "R" if s > 0 else "L"
    x = side_x * s
    body(c, f, tilt=13.0 * s, x=x, turn=8.0 * s, lean=2.0, z=-0.015, i="out")
    body(c, f + 9, tilt=2.0 * s, x=0.3 * x, turn=2.0 * s, lean=-2.0, z=0.01, i="ease")
    head(c, f, down=9.0, tilt=5.0 * s, turn=5.0 * s, i="out")
    head(c, f + 9, down=-6.0, tilt=0.0, turn=0.0)
    if f >= 4:
        _paw(c, sideL, f - 4, "cock", i="snap")
    _paw(c, sideL, f, "out")
    _paw(c, sideL, f + 4, "out")
    _paw(c, sideL, f + 11, "cock", i="snap")
    _paw(c, other, f, "cock")
    _feet(c, f, x=x * 0.85)
    _feet(c, f + 4, x=x * 0.85)
    ear_flick(c, sideL, f + 2, amp=20.0)


def _hop(c, f_off, f_land, h, f_top=None):
    """Off the floor at f_off, back down on f_land, h meters up; the feet let go and plant again."""
    top = f_top if f_top is not None else (f_off + f_land) // 2
    jump(c, f_off, top, f_land, h)
    c.plant("L", f_off + 1, w=0.0)
    c.plant("R", f_off + 1, w=0.0)
    c.plant("L", f_land - 1, w=0.0)
    c.plant("R", f_land - 1, w=0.0)
    c.plant("L", f_land, w=1.0, i="out")
    c.plant("R", f_land, w=1.0, i="out")
    legs(c, f_off)
    legs(c, top, kick=-10.0, foot_up=-25.0)
    legs(c, f_land)


def dance_loop():
    c = Clip("dance_loop", N, True, 1, "S Q F M",
             "It cannot stand still, it plays the music: it hops from foot to foot batting at each beat as at a toy, "
             "pumps both paws up, wiggles its rear, pounces on the downbeat; on its toes, a paw on its hip, a claw "
             "wagged at you; a leap, the air boxed double time, and the spin is a cartwheel star")
    c.event("beat", 0)
    # ---------------------------------------------------------------- the floor and the hops
    # everything rests on the ground but the hops; the feet are keyed where the body is over them
    hops = [
        (_b(0) + 5, _b(1), 0.065), (_b(1) + 5, _b(2), 0.065),        # bar 1: from foot to foot
        (_b(2) + 6, _b(3), 0.04),                                     # paws up: a small hop
        (_b(3) + 5, _b(4), 0.065), (_b(4) + 5, _b(5), 0.065),        # bar 2
        (_b(5) + 5, _b(6), 0.05),
        (_b(6) + 9, _b(7), 0.10),                                     # the pounce-step
        (_b(9) + 7, _b(10), 0.14),                                    # bar 3: the leap
        (_b(10) + 7, _b(11), 0.05),
        (_b(11) + 3, _b(11) + 8, 0.03),                               # a boxer's skip, on its toes
    ]
    for f_off, f_land, h in hops:
        _hop(c, f_off, f_land, h)
    hop(c, 0, 0.0)
    _feet(c, 0, x=0.04)

    # ---------------------------------------------------------------- bar 1 (beats 0 to 3)
    _bounce(c, _b(0), 1.0)
    _bounce(c, _b(1), -1.0)
    # beat 2: both paws flung up in the V, square, chest out
    body(c, _b(2), tilt=0.0, x=0.0, turn=0.0, lean=-6.0, z=-0.01, i="out")
    head(c, _b(2), down=-10.0, tilt=0.0, turn=0.0, i="out")
    _paw(c, "L", _b(2) - 3, "cock", i="snap")
    # raise the roof: the paws pumped up on every half beat
    for f in (_b(2), _b(2.5), _b(3), _b(3.5)):
        _paws(c, f, "high")
        _paws(c, f + 4, "mid")
    _feet(c, _b(2), x=0.0, spread=0.01)
    _feet(c, _b(2) + 5, x=0.0, spread=0.01)
    body(c, _b(3), lean=-4.0, x=0.0, tilt=0.0, z=-0.01, i="out")
    head(c, _b(3), down=6.0, tilt=0.0)
    _feet(c, _b(3), x=0.0, spread=0.01)
    _feet(c, _b(3) + 4, x=0.0, spread=0.01)
    ear_flick(c, "L", _b(3) + 1, amp=18.0)
    ear_flick(c, "R", _b(3) + 2, amp=18.0)
    # the rear wiggles double time between beats 2 and 3, the head counter-rolling so the face stays put
    for b0 in (_b(2) + 2,):
        osc(c, "cog", "rot", 1, 7.0, 7.5, f0=b0, f1=b0 + 7.5 * 1.5, layer="wiggle",
            env=lambda f, b0=b0: 1.0 - 0.3 * (f - b0) / 11.25)
        osc(c, "cog", "loc", 0, 0.014, 7.5, f0=b0, f1=b0 + 7.5 * 1.5, layer="wiggle")
        osc(c, "crown", "rot", 1, -6.0, 7.5, f0=b0, f1=b0 + 7.5 * 1.5, layer="wiggle")
    for b_ in ("cog", "crown"):
        c.k(b_, 0, rot=(0, 0, 0), loc=(0, 0, 0) if b_ == "cog" else None, layer="wiggle")
    for side in ("L", "R"):
        c.k("hand_" + side, 0, rot=(0, 0, 0), layer="wag")
    # into bar 2 from the other side
    _paw(c, "R", _b(3) + 11, "cock")
    _paw(c, "L", _b(3) + 11, "cock")

    # ---------------------------------------------------------------- bar 2 (beats 4 to 7)
    _bounce(c, _b(4), -1.0)
    _bounce(c, _b(5), 1.0)
    # beat 6: the coil, turned to screen right, low, paws together at its chest, eyes on the prey
    C = dict(lean=14.0, tilt=4.0, turn=14.0, x=0.01, z=-0.05)
    body(c, _b(6), i="out", **C)
    body(c, _b(6) + 8, lean=18.0, tilt=5.0, turn=16.0, x=0.0, z=-0.07)
    head(c, _b(6), down=-18.0, tilt=-4.0, turn=-6.0, i="out")
    _paws(c, _b(6), "chest")
    _paws(c, _b(6) + 7, "chest")
    _feet(c, _b(6), x=0.0, spread=0.02)
    _feet(c, _b(6) + 8, x=0.0, spread=0.02)
    # the hunter's wiggle: double time (a wiggle a half beat long still reads drawn at 15 frames a second)
    b0 = _b(6) + 1
    osc(c, "cog", "rot", 2, 8.0, 7.5, f0=b0, f1=b0 + 10, layer="wiggle")
    osc(c, "crown", "rot", 2, -8.0, 7.5, f0=b0, f1=b0 + 10, layer="wiggle")
    # beat 7: the pounce-step lands a step to screen right, leaning over it, both paws slapping down together on
    # the prey in front of its belly, its feet showing under them
    P = dict(lean=26.0, tilt=12.0, turn=10.0, x=0.085, z=-0.05)
    body(c, _b(6) + 12, lean=-4.0, tilt=10.0, turn=10.0, x=0.04, z=0.0, i="ease")
    body(c, _b(7), i="out", **P)
    body(c, _b(7) + 4, **P)
    head(c, _b(6) + 12, down=-12.0, tilt=-6.0, turn=-4.0)
    head(c, _b(7), down=-16.0, tilt=-4.0, turn=-6.0, i="out")
    _paws(c, _b(6) + 12, "up")
    for f in (_b(7), _b(7) + 4):
        # 10 cm either side of the body moved over (each side authored for the left, the pose mirrored)
        for side, px in (("L", P["x"] + 0.10), ("R", 0.10 - P["x"])):
            arm_to(c, side, f, (px, -0.33, 0.24), root=shoulder(0.06, -0.02, 0.0), bend=-25.0, curl=-35.0,
                   body=P, clamp=True)
    _feet(c, _b(7), x=0.07)
    _feet(c, _b(7) + 4, x=0.07)
    # pops back up to the middle, chin up: got it; up on its toes for the tease
    body(c, _b(7) + 10, lean=-6.0, tilt=-3.0, turn=0.0, x=0.02, z=0.0)
    head(c, _b(7) + 10, down=-14.0, tilt=6.0, turn=0.0)
    _paws(c, _b(7) + 10, "hip")
    _feet(c, _b(7) + 10, x=0.02)

    # ---------------------------------------------------------------- bar 3 (beats 8 to 11): the tease
    for k, s in enumerate((-1.0, 1.0)):
        f = _b(8 + k)
        # the hips thrown far out to one side, the top and the head over the other
        hold = 10 if k == 0 else 3
        body(c, f, tilt=-17.0 * s, x=0.065 * s, turn=-10.0 * s, lean=-6.0, z=0.02, i="out")
        body(c, f + hold, tilt=-15.0 * s, x=0.06 * s, turn=-9.0 * s, lean=-6.0, z=0.02)
        head(c, f, down=-10.0, tilt=-6.0 * s, turn=-6.0 * s, i="out")
        head(c, f + hold, down=-10.0, tilt=-5.0 * s, turn=-5.0 * s)
        # one paw on its hip, the other up by its head wagging a claw at you: eh, eh
        hi, lo = ("L", "R") if s < 0 else ("R", "L")
        _paw(c, lo, f, "hip")
        _paw(c, hi, f - 3, "mid", i="snap")
        _paw(c, hi, f, "high")
        _paw(c, hi, f + hold, "high")
        osc(c, "hand_" + hi, "rot", 1, 22.0, 7.5, f0=f, f1=f + 7.5 * (2 if k == 0 else 1), layer="wag")
        tiptoe(c, f, 35.0, i="out")
        tiptoe(c, f + hold, 35.0)
    # up on its toes from the pounce's pop, off them for the leap
    tiptoe(c, _b(7) + 10, 0.0)
    # beat 10: a crouch, the leap, landing with both paws flung up, a tiny roar's shape
    tiptoe(c, _b(9) + 6, 0.0)
    body(c, _b(9) + 6, lean=10.0, tilt=0.0, turn=0.0, x=0.0, z=-0.04, i="in")
    body(c, _b(9) + 10, lean=-8.0, tilt=0.0, turn=0.0, x=0.0, z=0.02, i="out")
    body(c, _b(10), lean=-4.0, tilt=0.0, x=0.0, z=-0.02, i="out")
    head(c, _b(9) + 6, down=10.0, tilt=0.0, turn=0.0)
    head(c, _b(9) + 10, down=-16.0, tilt=0.0, turn=0.0)
    head(c, _b(10), down=-12.0, tilt=0.0, turn=0.0)
    _paws(c, _b(9) + 6, "chest")
    _paws(c, _b(9) + 10, "high", i="snap")
    _paws(c, _b(10) + 5, "high")
    _feet(c, _b(10), x=0.0, spread=0.015)
    _feet(c, _b(10) + 6, x=0.0, spread=0.015)
    ear_flick(c, "L", _b(10) + 3, amp=20.0)
    ear_flick(c, "R", _b(10) + 6, amp=20.0)
    # beat 11: a small hop down, paws to its chest; then up in a boxer's guard, skipping on the spot, leaning in,
    # eager, its head bobbing from side to side
    body(c, _b(11), lean=6.0, tilt=0.0, x=0.0, z=-0.03, i="out")
    head(c, _b(11), down=4.0, tilt=0.0)
    _paws(c, _b(11), "chest")
    _paws(c, _b(11) + 4, "guard", i="snap")
    _feet(c, _b(11), x=0.0, spread=0.02)
    body(c, _b(11) + 3, lean=8.0, tilt=-5.0, x=-0.012, z=-0.01)
    body(c, _b(11) + 8, lean=10.0, tilt=6.0, x=0.014, z=-0.035, i="out")
    body(c, _b(11) + 12, lean=10.0, tilt=0.0, x=0.0, z=-0.02)
    head(c, _b(11) + 4, down=-8.0, tilt=6.0, turn=-4.0)
    head(c, _b(11) + 9, down=-6.0, tilt=-6.0, turn=4.0, i="out")
    head(c, _b(11) + 13, down=-10.0, tilt=0.0, turn=0.0)
    _paws(c, _b(11) + 10, "guard")
    _feet(c, _b(11) + 8, x=0.0, spread=0.02)
    ear_flick(c, "R", _b(11) + 9, amp=16.0)

    # ---------------------------------------------------------------- bar 4 (beats 12 to 15): it cannot wait
    # a jab every half beat, right, left, right, left, the body bouncing small under them
    for k in range(4):
        f = _b(12 + 0.5 * k)
        s = -1.0 if k % 2 == 0 else 1.0
        sideL = "L" if s > 0 else "R"
        other = "R" if s > 0 else "L"
        body(c, f, lean=8.0, tilt=7.0 * s, turn=10.0 * s, x=0.02 * s, z=-0.025, i="out")
        head(c, f + 2, down=-6.0, tilt=-4.0 * s, turn=8.0 * s, i="out")
        _paw(c, sideL, f - 2, "guard", i="snap")
        _paw(c, sideL, f, "jab")
        _paw(c, sideL, f + 3, "jab")
        _paw(c, other, f, "guard")
        _feet(c, f, x=0.0, spread=0.03)
        ear_flick(c, sideL, f + 1, amp=16.0)
    # beat 14: the last jab comes back, it coils for the spin
    body(c, _b(14), lean=8.0, tilt=0.0, turn=0.0, x=0.0, z=-0.03)
    _paws(c, _b(14), "guard")
    W = dict(lean=10.0, tilt=0.0, turn=0.0, x=0.0, z=-0.05)
    body(c, SPIN_COIL, **W)
    body(c, SPIN_STAR - 3, **W)
    head(c, _b(14), down=-6.0, tilt=0.0, turn=0.0)
    head(c, SPIN_COIL, down=10.0, tilt=0.0, turn=0.0)
    _paws(c, SPIN_COIL, "chest")
    _paws(c, SPIN_STAR - 3, "chest", i="snap")
    _feet(c, _b(14), x=0.0, spread=0.03)
    _feet(c, SPIN_STAR - 3, x=0.0, spread=0.03)
    # the engine turns it back from beat 14.5 and whips it round on beat 15, the whole turn in about 7 frames from
    # frame 225: by then it has burst into a cartwheel star, arms out, legs kicked apart, stretched long, and it
    # holds it through the turn and a moment after, a ta-da, before it drops into beat 0
    body(c, SPIN_STAR, lean=-4.0, tilt=0.0, turn=0.0, x=0.0, z=0.02, i="out")
    body(c, SPIN_HOLD, lean=-2.0, tilt=0.0, turn=0.0, x=0.0, z=0.01)
    head(c, SPIN_STAR, down=-10.0, tilt=0.0, turn=0.0)
    head(c, SPIN_HOLD, down=-6.0, tilt=0.0, turn=0.0)
    _paws(c, SPIN_STAR, "star")
    _paws(c, SPIN_HOLD, "star")
    c.plant("L", SPIN_STAR - 2, w=1.0)
    c.plant("R", SPIN_STAR - 2, w=1.0)
    c.plant("L", SPIN_STAR, w=0.0)
    c.plant("R", SPIN_STAR, w=0.0)
    c.plant("L", _b(16) - 3, w=0.0)
    c.plant("R", _b(16) - 3, w=0.0)
    legs(c, SPIN_STAR - 2)
    legs(c, SPIN_STAR, out=16.0, foot_roll=-10.0, i="out")
    legs(c, SPIN_HOLD, out=14.0, foot_roll=-10.0)
    legs(c, _b(16) - 1)
    # beat 0 (frame 240 = 0): lands from the turn over its left foot
    _feet(c, 0, x=0.04)

    # ---------------------------------------------------------------- squash: down on each landing, up off it
    sq = [(0, 0.91, "out"), (5, 1.05, "ease"), (11, 1.02, "ease"),
          (15, 0.91, "out"), (20, 1.05, "ease"), (26, 1.02, "ease"),
          (30, 0.93, "out"), (36, 1.06, "ease"), (42, 1.02, "ease"),
          (45, 0.93, "out"), (50, 1.05, "ease"), (56, 1.02, "ease"),
          (60, 0.91, "out"), (65, 1.05, "ease"), (71, 1.02, "ease"),
          (75, 0.91, "out"), (80, 1.05, "ease"), (86, 1.02, "ease"),
          (90, 0.92, "out"), (98, 0.90, "in"), (100, 1.07, "snap"), (104, 1.03, "ease"),
          (105, 0.91, "out"), (112, 1.02, "ease"),
          (120, 1.04, "out"), (128, 1.03, "ease"), (135, 1.04, "out"), (138, 1.02, "ease"),
          (141, 0.90, "in"), (143, 1.08, "snap"), (147, 1.04, "ease"),
          (150, 0.92, "out"), (156, 1.04, "ease"), (162, 1.02, "ease"),
          (165, 0.93, "out"), (168, 1.03, "ease"), (173, 0.93, "out"), (177, 1.02, "ease"),
          (180, 0.95, "out"), (184, 1.01, "ease"), (187, 0.95, "out"), (191, 1.01, "ease"),
          (195, 0.95, "out"), (199, 1.01, "ease"), (202, 0.95, "out"), (206, 1.01, "ease"),
          (210, 0.97, "ease"), (SPIN_COIL, 0.93, "ease"), (SPIN_STAR - 3, 0.92, "in"), (SPIN_STAR, 1.03, "snap"),
          (SPIN_HOLD, 1.02, "ease"), (236, 1.0, "ease")]
    squash_track(c, sq)
    # the takeoffs' crouch is in the squash; the hops' heights are on the root (_hop)

    # ---------------------------------------------------------------- the tail: it dances too
    tail_mood(c, 0, "swish")
    for f, m in ((_b(1), "proud"), (_b(2), "proud"), (_b(3) + 8, "happy"), (_b(4), "proud"), (_b(5), "swish"),
                 (_b(6), "crouch"), (_b(7), "stream"), (_b(7) + 8, "proud"), (_b(8), "strut"), (_b(9), "swish"),
                 (_b(9) + 7, "happy"), (_b(10), "puffed"), (_b(10) + 5, "puffed"), (_b(10) + 12, "proud"),
                 (_b(11) + 8, "happy"), (_b(14), "swish"), (SPIN_COIL, "wrap"), (SPIN_STAR, "stream"),
                 (SPIN_HOLD, "proud")):
        tail_mood(c, f, m)
    # its tip lashes with the music: one swing a beat in bars 1 and 2, double time while it boxes
    tail_swish(c, 0, 94, amp=10.0, period=30)
    tail_swish(c, 178, 212, amp=10.0, period=15, layer="lash")
    puff(c, 0, 0.0)
    puff(c, _b(10) - 2, 0.0)
    puff(c, _b(10), 0.8, i="out")
    puff(c, _b(10) + 8, 0.0)

    # ---------------------------------------------------------------- ears
    ears(c, 0, "perk")
    ears(c, _b(2), "up")
    ears(c, _b(4), "perk")
    ears(c, _b(6), "flat", k=0.6)
    ears(c, _b(7), "perk", i="out")
    ears(c, _b(8), "smug")
    ears(c, _b(10) - 1, "smug")
    ears(c, _b(10), "alert", i="out")
    ears(c, _b(11) + 8, "perk")
    ears(c, SPIN_COIL, "flat", k=0.8)
    ears(c, SPIN_STAR, "back", k=0.8, i="out")
    ears(c, SPIN_HOLD, "perk")

    # ---------------------------------------------------------------- the face: eyes open, on its paws
    def keen_open(f, x=0.0, y=0.0, pupil=1.3, i="ease"):
        lids(c, f, up=0.0, low=0.12, shape=OPEN, brow=-5.0, i=i)
        gaze(c, f, x, y, pupil=pupil, i=i)

    keen_open(0, 0.35, 0.15)
    mouth(c, 0, shape=OPEN_SMILE, open_=0.4, width=0.6)
    gaze(c, _b(1) - 3, -0.35, 0.15, i="snap")
    # paws up: a happy squint
    lids(c, _b(2), up=0.0, shape=HAPPY, brow=-3.0, i="const")
    lids(c, _b(3) + 10, up=0.0, low=0.12, shape=OPEN, brow=-5.0, i="const")
    gaze(c, _b(2), 0.0, 0.0, pupil=1.2)
    mouth(c, _b(2), shape=OPEN_SMILE, open_=0.6, width=0.7)
    gaze(c, _b(4) - 3, -0.35, 0.15, pupil=1.3, i="snap")
    mouth(c, _b(4), shape=OPEN_SMILE, open_=0.4, width=0.6)
    gaze(c, _b(5) - 3, 0.35, 0.15, i="snap")
    # the coil: huge pupils on its prey; the pounce: got it
    gaze(c, _b(6), 0.6, -0.2, pupil=1.6, i="snap")
    mouth(c, _b(6), shape=SMILE, open_=0.0, width=-0.2)
    lids(c, _b(6), up=0.12, low=0.2, shape=OPEN, brow=-8.0)
    gaze(c, _b(7), 0.6, -0.5, pupil=1.6)
    mouth(c, _b(7), shape=OPEN_SMILE, open_=0.5, width=0.5, i="const")
    # the tease: smug, a side glance at you
    lids(c, _b(7) + 10, up=0.42, low=0.12, shape=OPEN, brow=-7.0)
    gaze(c, _b(7) + 10, 0.3, 0.05, pupil=0.85)
    mouth(c, _b(7) + 10, shape=SMILE, open_=0.0, width=0.55, i="const")
    gaze(c, _b(9), -0.3, 0.05, pupil=0.85, i="snap")
    lids(c, _b(9) + 8, up=0.42, low=0.12, shape=OPEN, brow=-7.0)
    # the leap: wide open, the tiny roar's shape on landing
    lids(c, _b(9) + 9, up=0.0, low=0.0, shape=OPEN, brow=-6.0, i="snap")
    gaze(c, _b(9) + 9, 0.0, 0.3, pupil=1.4, i="snap")
    mouth(c, _b(10), shape=O, open_=0.7, width=0.3, i="const")
    mouth(c, _b(11), shape=OPEN_SMILE, open_=0.35, width=0.5, i="const")
    gaze(c, _b(11), 0.0, 0.0, pupil=1.3)
    # boxing: eyes on each paw
    keen_open(_b(11) + 8, 0.0, 0.0, pupil=1.4)
    for k in range(4):
        s = -1.0 if k % 2 == 0 else 1.0
        gaze(c, _b(12 + 0.5 * k), 0.45 * s, 0.05, pupil=1.4, i="snap")
    mouth(c, _b(12), shape=OPEN_SMILE, open_=0.3, width=0.4, i="const")
    # the coil: a grin, pupils huge; the star: eyes shut, laughing
    gaze(c, SPIN_COIL, 0.0, 0.0, pupil=1.6)
    lids(c, SPIN_COIL, up=0.1, low=0.15, shape=OPEN, brow=-7.0)
    mouth(c, SPIN_COIL, shape=SMILE, open_=0.0, width=0.8, i="const")
    lids(c, SPIN_STAR, up=0.0, shape=HAPPY, brow=-2.0, i="const")
    mouth(c, SPIN_STAR, shape=OPEN_SMILE, open_=0.8, width=0.8, i="const")
    lids(c, 236, up=0.0, low=0.12, shape=OPEN, brow=-5.0, i="const")
    mouth(c, 236, shape=OPEN_SMILE, open_=0.4, width=0.6, i="const")
    whiskers(c, 0, up=6.0, fwd=6.0)
    whiskers(c, _b(6), up=0.0, fwd=14.0)
    whiskers(c, _b(7) + 8, up=8.0, fwd=0.0)
    whiskers(c, _b(8), up=10.0, fwd=8.0)
    whiskers(c, _b(12), up=4.0, fwd=10.0)
    fx(c, 0, blush=0.4, glint=0.0, shine=0.4)
    fx(c, _b(6), blush=0.2, shine=0.8)
    fx(c, _b(8), blush=0.5, shine=0.3)
    fx(c, _b(12), blush=0.3, shine=0.6)
    fx(c, _b(15), blush=0.6, shine=0.4)

    # ---------------------------------------------------------------- the tail's mood for the runtime
    mood(c, 0, mode=SWISH, swish=0.8, puff_=0.0, i="const")
    mood(c, _b(8), mode=PROUD, swish=0.4, i="const")
    mood(c, _b(10), mode=PUFFED, swish=0.0, i="const")
    mood(c, _b(10) + 8, mode=PROUD, swish=0.4, i="const")
    mood(c, _b(12), mode=LASH, swish=1.0, i="const")
    mood(c, _b(15), mode=SWISH, swish=0.8, i="const")
    follow(c, tail_gain=1.0, ear_gain=1.0, limb_gain=0.25)
    return c

