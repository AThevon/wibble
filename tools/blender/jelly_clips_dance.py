"""The jelly's dance: `dance_loop`, sixteen beats at 120 bpm (four bars, 15 frames a beat), the engine's spin on the
last beat (src/motion/body.rs, `dance_turns`, JELLY_SPIN: the turn back from beat 14.5, the whole turn in the screen's
plane through beat 15, round on frame 240 = frame 0).

Bubbly, all bounce: it is the one wibble made of jelly, so it dances with its whole body, down on every beat and up
on the off-beat, squashed and stretched far more than the others can. Bars 1 and 2: a bounce from side to side, a
nub pointing up on the side it leans to (the disco point), the other foot kicked out on the off-beat, both nubs up on
the fourth beat; bar 2 looks at its pointing nub and ends with a hop. Bar 3, what only a jelly can do: down in a deep
squat, a jiggle that wobbles it all over, a tall stretch with both nubs up to the sky, and a splat that wobbles back.
Bar 4: bounces growing into two hops, a squeeze for the wind-up, and the whip spin with its nubs and feet flung out.

Beats are counted from 0 here (beat b on frame 15 b), as the engine counts them.
"""

from jelly_clips import (Clip, antenna_follow, arm, crown_follow, film, fx, gaze, legs, lids, mouth, osc, squash,
                         squash_track)

BEAT = 15
N = 16 * BEAT

# the side it leans to on each beat (+1 toward +X, screen right; 0 centred), the disco point on that side
SIDES = {0: 1, 1: -1, 2: 1, 4: -1, 5: 1, 6: -1, 12: 1, 13: -1}
SWAY_X = 0.036      # m, the body over the foot it leans to
SWAY_TILT = 10.5    # deg, its top toward that side
SWAY_BEND = 10.0    # deg, its crown bending on toward that side, late: the jelly's curve
SWAY_TURN = 5.0     # deg, its front a little toward it
KICK = (0.035, 0.06)   # m, the free foot kicked out and up on the off-beat


# ------------------------------------------------------------------ nubs (both keyed, ls and hls on every key)
NUB = {
    "up": dict(raise_=80.0, hand=25.0, ls=1.8, hls=1.25),     # pointing up and out (the disco point)
    "down": dict(raise_=12.0, hand=2.0, ls=1.12, hls=1.0),      # hanging by its side
    "v": dict(raise_=86.0, hand=18.0, ls=1.75, hls=1.2),        # both up in a V
    "sky": dict(raise_=102.0, hand=6.0, ls=1.8, hls=1.25),      # straight up, stretched as far as they go
    "out": dict(raise_=32.0, hand=10.0, ls=1.25, hls=1.08),     # out to its sides
    "flung": dict(raise_=18.0, hand=28.0, ls=1.35, hls=1.12),   # flung out low by a splat
    "tuck": dict(raise_=-16.0, hand=-8.0, ls=1.0, hls=1.0),     # drawn in for the wind-up
    "wide": dict(raise_=42.0, hand=10.0, ls=1.45, hls=1.12),    # out wide through the spin
}


def _nub(c, side, f, pose, i="ease"):
    arm(c, side, f, i=i, **NUB[pose])


def _nubs(c, f, pose, s=0, i="ease"):
    """Both nubs: `pose` for both, or with s the disco point (the nub on side s up, the other down)."""
    if s:
        up, down = ("L", "R") if s > 0 else ("R", "L")
        _nub(c, up, f, "up", i=i)
        _nub(c, down, f, "down", i=i)
    else:
        _nub(c, "L", f, pose, i=i)
        _nub(c, "R", f, pose, i=i)


def _sway(c, f, s, i="smooth"):
    c.k("cog", f, rot=(0.0, SWAY_TILT * s, SWAY_TURN * s), loc=(SWAY_X * s, 0.0, None), i=i)
    c.k("crown", min(f + 3, N), rot=(0.0, SWAY_BEND * s, 0.0), i=i, layer="bend")


def _kick(c, side, f0):
    """The free foot kicked out to its side and up on the off-beat, down again before the next beat."""
    g = 1.0 if side == "L" else -1.0
    c.plant(side, f0 + 1, off=(0.0, 0.0, 0.0), i="out")
    c.plant(side, f0 + 3, off=(g * 0.1 * KICK[0], 0.0, 0.5 * KICK[1]))    # up off the floor before it goes out
    c.plant(side, f0 + 6, off=(g * KICK[0], 0.0, KICK[1]), i="in")
    c.plant(side, f0 + 11, off=(0.0, 0.0, 0.0))


def _hop(c, up, top, down, h):
    """Off the floor from `up` to `down` (the landing, on a beat), `h` m at `top`, the feet tucked in the air: they
    leave the floor last (a frame of gummy legs) and reach for it a frame before it lands."""
    c.k("root", up, loc=(0, 0, 0), i="out")
    c.k("root", top, loc=(0, 0, h), i="in")
    c.k("root", down, loc=(0, 0, 0))
    for side in ("L", "R"):
        c.plant(side, up + 1, w=1.0)
        c.plant(side, up + 2, w=0.0)
        c.plant(side, down - 2, w=0.0)
        c.plant(side, down - 1, w=1.0)
    legs(c, up, out=0.0, foot_up=0.0)
    legs(c, top, out=12.0, foot_up=-16.0)
    legs(c, down - 1, out=0.0, foot_up=0.0)


def _flash(c, f, freckle=0.7):
    """The freckles lit on a beat, fading by its off-beat."""
    fx(c, f, freckle=freckle, i="out")
    fx(c, f + 8, freckle=0.1, i="in")


def dance_loop():
    c = Clip("dance_loop", N, True, 1, "S Q F M",
             "Four bars at 120 bpm, all bounce: from side to side pointing a nub up on the side it leans to, a foot "
             "kicked out on the off-beat, both nubs up on the fourth beat, a hop; a deep squat, a jiggle all over, a "
             "tall stretch with its nubs to the sky and a splat that wobbles back; two hops growing into the spin, "
             "nubs and feet flung out; film mode 6; runtime time-warps to the tempo")

    # ---------------------------------------------------------------- the body: sway, squash, hops
    c.plant("L", 0, w=1.0, off=(0.0, 0.0, 0.0))
    c.plant("R", 0, w=1.0, off=(0.0, 0.0, 0.0))
    legs(c, 0, out=0.0, foot_up=0.0)
    c.k("root", 0, loc=(0, 0, 0))
    for b in range(16):
        f0 = b * BEAT
        s = SIDES.get(b)
        if s is not None:
            _sway(c, f0, s)
        elif b in (3, 7, 8, 9, 10, 11, 14):
            _sway(c, f0, 0)
    # the off-beat kicks: the foot that is free on the beat, out on its own side
    for b, s in SIDES.items():
        if b in (6, 12, 13):
            continue    # a hop takes off before its off-beat
        _kick(c, "R" if s > 0 else "L", b * BEAT)
    # still over its foot as it takes off, across in the air
    for up, side in ((95, -1), (187, 1), (201, -1)):
        _sway(c, up, side, i="ease")
    for b in (6, 12, 13):
        _sway(c, b * BEAT, SIDES[b], i="ease")
    # the spin: centred from the wind-up, round and back over the left foot on frame 240 = 0
    _sway(c, 217, 0, i="ease")
    _sway(c, 232, 0, i="ease")

    sq = []
    for b in (0, 1, 2, 3, 4, 5):
        sq += [(b * BEAT, 0.90, "out"), (b * BEAT + 7, 1.07, "in")]
    sq += [
        # beat 6, then the hop landing on beat 7, both nubs up
        (90, 0.90, "out"), (95, 1.10, "out"), (100, 1.05, "ease"), (103, 1.07, "in"),
        (105, 0.86, "out"), (110, 1.05, "ease"), (115, 1.01, "in"),
        # bar 3: the deep squat, rising through the jiggle, the stretch, the splat and its wobble
        (120, 0.85, "ease"), (132, 0.90, "ease"), (144, 0.96, "in"), (147, 0.93, "snap"),
        (150, 1.14, "ease"), (159, 1.12, "in"),
        (165, 0.84, "out"), (170, 1.07, "ease"), (175, 0.96, "ease"),
        # bar 4: a bounce, two hops growing, the wind-up squeeze, stretched through the turn
        (180, 0.90, "out"), (186, 1.08, "ease"), (191, 1.04, "ease"), (194, 1.06, "in"),
        (195, 0.88, "out"), (201, 1.10, "ease"), (205, 1.05, "ease"), (209, 1.07, "in"),
        (210, 0.87, "out"), (214, 1.04, "in"), (218, 0.91, "ease"), (222, 0.93, "snap"),
        (225, 1.06, "ease"), (232, 1.05, "ease"), (236, 1.03, "in"),
    ]
    squash_track(c, sq)
    _hop(c, 95, 100, 105, 0.11)
    _hop(c, 187, 191, 195, 0.075)
    _hop(c, 201, 205, 210, 0.10)

    # the jiggle (beats 8 and 9): the whole body wobbling side to side twice a beat, dying out into the stretch,
    # a squash ripple with it; the crown and the antenna follow late
    def jig_env(f):
        return min(1.0, (f - 120) / 4.0) * max(0.0, min(1.0, (147 - f) / 8.0))

    osc(c, "cog", "rot", 1, 12.0, 15, f0=120, f1=150, layer="jig", env=jig_env)
    osc(c, "cog", "loc", 0, 0.02, 15, f0=120, f1=150, layer="jig", env=jig_env)
    f = 120.0
    k = 0
    while f <= 150.0 + 1e-6:
        a = 0.045 * jig_env(f) if 120 < f < 147 else 0.0
        squash(c, f, 1.0 + (a if k % 2 else -a), i="smooth", layer="jig", ground=True)
        f += 3.75
        k += 1

    # the spin: it leaps into it, feet let go and flung apart with the nubs, back on the floor for the landing
    c.k("root", 223, loc=(0, 0, 0), i="out")
    c.k("root", 229, loc=(0, 0, 0.045))
    c.k("root", 233, loc=(0, 0, 0.04), i="in")
    c.k("root", 238, loc=(0, 0, 0))
    for side in ("L", "R"):
        c.plant(side, 224, w=1.0)
        c.plant(side, 225, w=0.0)
        c.plant(side, 236, w=0.0)
        c.plant(side, 237, w=1.0)
    legs(c, 225, out=0.0, foot_up=0.0)
    legs(c, 229, out=20.0, foot_up=-16.0)
    legs(c, 236, out=0.0, foot_up=0.0)

    # ---------------------------------------------------------------- nubs
    for b in range(16):
        f0 = b * BEAT
        s = SIDES.get(b)
        if s is not None:
            _nubs(c, f0, None, s)
            _nubs(c, f0 + 3, None, s)
    _nubs(c, 45, "v")
    _nubs(c, 49, "v")
    # the hop: nubs up as it leaves, a V on the landing
    _nubs(c, 96, "v")
    _nubs(c, 105, "v")
    _nubs(c, 109, "v")
    # the squat: down by its feet, then out and shaking through the jiggle
    _nubs(c, 116, "down")
    _nubs(c, 120, "down")
    _nubs(c, 125, "out")
    osc(c, "arm_L_01", "rot", 1, -18.0, 7.5, f0=125, f1=140, layer="jig")
    osc(c, "arm_R_01", "rot", 1, 18.0, 7.5, f0=125, f1=140, layer="jig")
    _nubs(c, 141, "out")
    _nubs(c, 146, "down")
    # the stretch: straight up to the sky, held; flung out by the splat; down again into bar 4
    _nubs(c, 150, "sky")
    _nubs(c, 160, "sky")
    _nubs(c, 165, "flung")
    _nubs(c, 171, "out")
    _nubs(c, 176, "down")
    # the second hop lands on beat 14 with a V, the wind-up tucks them in, the turn flings them wide
    _nubs(c, 206, "v")
    _nubs(c, 210, "v")
    _nubs(c, 213, "v")
    _nubs(c, 218, "tuck")
    _nubs(c, 222, "tuck")
    _nubs(c, 226, "wide")
    _nubs(c, 234, "wide")

    # ---------------------------------------------------------------- face
    # bar 1: eyes open on you for its first two beats, then happy squints; up on the fourth beat its eyes pop
    # open, sparkling, and stay so through bar 2, looking at the nub it points with, then at you for the hop
    lids(c, 0, up=0.0, low=0.12, shape=0, brow=0.0, i="const")
    lids(c, 26, up=0.0, low=0.0, shape=1, brow=0.0, i="const")
    lids(c, 44, up=0.0, low=0.15, shape=5, i="const")
    gaze(c, 0, 0.0, 0.0, pupil=1.15)
    gaze(c, 20, 0.0, 0.0, pupil=1.0)
    for b in (4, 5, 6):
        s = SIDES[b]
        gaze(c, b * BEAT - 2, 0.38 * s, 0.32, i="snap")
        gaze(c, b * BEAT + 10, 0.38 * s, 0.32)
    gaze(c, 102, 0.0, 0.0, i="snap")
    # bar 3: squeezed shut down in the squat, open and giggling through the jiggle, wide open up in the stretch,
    # squeezed by the splat a moment, open again as it wobbles back
    lids(c, 118, up=0.0, low=0.0, shape=1, i="const")
    lids(c, 129, up=0.0, low=0.15, shape=0, brow=0.0, i="const")
    lids(c, 147, up=0.0, low=0.0, shape=4, brow=0.0, i="const")
    lids(c, 150, brow=6.0)
    lids(c, 160, brow=6.0)
    lids(c, 163, up=0.0, low=0.0, shape=1, brow=0.0, i="const")
    lids(c, 171, up=0.0, low=0.15, shape=0, brow=0.0, i="const")
    # bar 4: open and sparkling for the hops, squeezed for the wind-up and the turn
    lids(c, 178, up=0.0, low=0.15, shape=5, i="const")
    lids(c, 216, up=0.0, low=0.0, shape=2, i="const")
    lids(c, 225, up=0.0, low=0.0, shape=1, i="const")
    gaze(c, 180, 0.0, 0.0, pupil=1.0)
    gaze(c, 200, 0.0, 0.1, pupil=1.25)
    gaze(c, 217, 0.0, 0.0, pupil=1.0)

    mouth(c, 0, shape=3, open_=0.5, width=0.2, i="const")
    mouth(c, 45, shape=3, open_=0.75, width=0.3, i="const")
    mouth(c, 52, shape=3, open_=0.5, width=0.2, i="const")
    mouth(c, 105, shape=3, open_=0.8, width=0.35, i="const")
    mouth(c, 112, shape=3, open_=0.45, width=0.2, i="const")
    mouth(c, 120, shape=2, open_=0.35, width=0.1, i="const")    # a wobbly giggle through the jiggle
    mouth(c, 147, shape=1, open_=0.6, width=-0.1, i="const")    # an "o" up in the stretch
    mouth(c, 165, shape=3, open_=0.7, width=0.3, i="const")
    mouth(c, 178, shape=3, open_=0.5, width=0.2, i="const")
    mouth(c, 216, shape=0, open_=0.0, width=0.45, i="const")    # a squeezed grin
    mouth(c, 225, shape=3, open_=0.85, width=0.35, i="const")   # wheee

    fx(c, 0, blush=0.45, freckle=0.7, i="out")
    for b in range(1, 16):
        if b in (8, 9):
            continue
        _flash(c, b * BEAT, freckle=0.85 if b in (3, 7, 10, 11) else 0.7)
    fx(c, 8, freckle=0.1, i="in")
    # the jiggle twinkles the freckles twice a beat
    for k in range(8):
        fx(c, 120 + 3.75 * k, freckle=0.55 if k % 2 == 0 else 0.15, i="smooth")
    fx(c, 150, blush=0.6)
    fx(c, 170, blush=0.45)

    film(c, 0, cov=1.0, bulge=0.0, mode=6)
    film(c, 147, bulge=0.0)
    film(c, 150, bulge=0.25)
    film(c, 165, bulge=-0.15)
    film(c, 175, bulge=0.0)

    crown_follow(c, 0.75)
    antenna_follow(c, 1.3)
    c.event("beat", 0)
    return c
