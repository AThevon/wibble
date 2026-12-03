"""Sprig's walk (docs/sprig.md, "Its walk"): a waddle, the little steps of an earnest potted plant, the pot rocking
over each planted foot and swivelling with it; how it sets off with a tiny hop, stops with its feet together and a
bob, turns round with a quick shuffle, and its hurry waddle when it has to go fast (quick little steps, the pot
leaning into its way, the leaves streaming back, the arms tucked to the pot, never waving).

Every foot is placed by the footstep planner Melow's walk introduced (melow_clips_walk.py, kept the same here):
each step is a foothold on the ground, and while a foot carries the weight its ankle is solved so the foot rolls
on its sole without slipping, while the ground goes by under the clip at the speed the engine moves it. The
runtime turns a gait's body 25 degrees into its travel (src/motion/body.rs, TRAVEL_YAW): its travel in the clip is
that much toward the viewer from +X (`D`), so a planted foot stays put on the screen's floor once turned.
"""

import math

import numpy as np
from mathutils import Vector

import sprig_spec as S
from sprig_clips import (HAPPY, LEAF_LIFT_COMP, OPEN, SMILE, Clip, _foot_samples, arm, blink, body, bud, follow, fx,
                         gaze, hands, head, jump, leaf, leaf_flap, leaf_pose, lids, mouth, osc, own_clip, relaxed_arms,
                         rest_face, squash, squash_track, stem, sunny, tucked_arms)

FPS = 30.0
TRAVEL_YAW = 25.0
_TY = math.radians(TRAVEL_YAW)
D = Vector((math.cos(_TY), -math.sin(_TY), 0.0))      # its travel in the clip: screen right once the runtime yaws it

# the waddle: 24 frames (the jelly's), two little steps of 0.085 m, 0.2125 m/s at 1x; its stroll (0.17 m/s, the
# behaviour's Temperament::SPRIG proposed) plays it at 0.8x: a step every half second
WALK_FRAMES = 24
WALK_STEP = 0.085
WALK_SPEED = WALK_STEP * 2 / (WALK_FRAMES / FPS)
STROLL = 0.17
STROLL_START = 0.5          # the behaviour's ramp to its stroll (proposed), eased
STROLL_FLOOR = 0.15         # ... from this share of it
MOVING = 0.03               # the engine counts it moving past this (src/motion/director.rs MOVING)
# the hurry waddle (`jog`, the engine's name for a hurry gait): 20 frames, two quick bouncing steps of 0.24 m,
# 0.72 m/s at 1x
JOG_FRAMES = 20
JOG_STEP = 0.24
JOG_SPEED = JOG_STEP * 2 / (JOG_FRAMES / FPS)

BODY_TURN = 4.0             # the pot turned this much more into its travel than the runtime's yaw
SIDE = Vector((math.cos(math.radians(BODY_TURN)), math.sin(math.radians(BODY_TURN)), 0.0))
HEAD_BACK = -6.0            # its face turned back toward you a little
FOOT_YAW = 22.0             # the feet a little more toward its travel (clip degrees; 65 is straight along it)
TOE_OUT = 6.0               # and a little out, each its own way
TRACK = 1.0                 # its feet's lines as far apart as its standing feet

GAITS = {
    "walk_waddle": {"frames": WALK_FRAMES, "stride_m": WALK_STEP, "steps_per_loop": 2,
                    "speed_m_s": round(WALK_SPEED, 6),
                    "note": "its waddle: little steps, each foot planted heel to toe while the ground goes by at this "
                            "speed (25 degrees toward the viewer from +X in the clip, the runtime's yaw), the pot "
                            "rocking over it; a 0.17 m/s stroll plays it at 0.8x"},
    "jog": {"frames": JOG_FRAMES, "stride_m": round(JOG_STEP, 4), "steps_per_loop": 2,
            "speed_m_s": round(JOG_SPEED, 6),
            "note": "its hurry waddle: quick bouncing little steps with a hop between, the pot leaning into its way, "
                    "the leaves streaming back, the arms tucked to the pot"},
}

ANKLE = {"L": Vector(S.ANKLE), "R": Vector((-S.ANKLE[0], S.ANKLE[1], S.ANKLE[2]))}
FOOT_MID = {s: Vector((S.FOOT_C[0] * (1 if s == "L" else -1), S.FOOT_C[1], S.FOOT_C[2])) - ANKLE[s]
            for s in ("L", "R")}
SOLE_CLEAR = 0.003          # the floor keeper's clearance: the rest sole is exactly there


# ================================================================ the shoe rolling on the floor
def _sole_yz():
    a = ANKLE["L"]
    return np.array([(p.y - a.y, p.z - a.z) for p in _foot_samples() if p.x > 0])


_SOLE = None
_ROLL = None


def _lowest(th):
    """The lowest point of the shoe pitched `th` degrees (+ heel up), from the ankle: (y, z)."""
    global _SOLE
    if _SOLE is None:
        _SOLE = _sole_yz()
    t = math.radians(th)
    y = _SOLE[:, 0] * math.cos(t) - _SOLE[:, 1] * math.sin(t)
    z = _SOLE[:, 0] * math.sin(t) + _SOLE[:, 1] * math.cos(t)
    k = int(np.argmin(z))
    return float(y[k]), float(z[k])


def low_z(th):
    return _lowest(th)[1]


def _roll_table():
    """The ankle's offset (along the shoe toward its toe as -y, up as z) from where it is with the shoe flat, as
    the shoe rolls on its sole without slipping, for pitches -45 to 60 degrees (a quarter of a degree apart)."""
    global _ROLL
    if _ROLL is not None:
        return _ROLL
    z0 = low_z(0.0)
    step = 0.25
    out = {0: (0.0, 0.0)}
    for sgn in (1, -1):
        ay, az = 0.0, 0.0
        th = 0.0
        for k in range(1, int((60 if sgn > 0 else 45) / step) + 1):
            cy, cz = _lowest(th)
            cy, cz = ay + cy, az + cz              # the contact, on the floor
            d = math.radians(sgn * step)
            vy, vz = ay - cy, az - cz
            ay = cy + vy * math.cos(d) - vz * math.sin(d)
            az = cz + vy * math.sin(d) + vz * math.cos(d)
            th += sgn * step
            az = z0 - low_z(th)                    # back onto the floor exactly
            out[sgn * k] = (ay, az)
    _ROLL = (step, out)
    return _ROLL


def roll(th):
    step, tab = _roll_table()
    x = th / step
    k0 = int(math.floor(x))
    k0 = max(min(k0, max(tab)), min(tab))
    k1 = max(min(k0 + 1, max(tab)), min(tab))
    a, b = tab[k0], tab[k1]
    u = x - k0 if k1 != k0 else 0.0
    return a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u


def rz(v, deg):
    a = math.radians(deg)
    return Vector((v.x * math.cos(a) - v.y * math.sin(a), v.x * math.sin(a) + v.y * math.cos(a), v.z))


def ankle_of(flat, yaw, th):
    """The ankle where the shoe stands on `flat` (the ankle's place with the shoe flat), turned `yaw`, rolled
    `th` (+ heel up) on its sole."""
    dy, dz = roll(th)
    return Vector((flat.x, flat.y, ANKLE["L"].z + dz)) + rz(Vector((0.0, dy, 0.0)), yaw)


def flat_at(side, along, yaw, lat=None):
    """The flat ankle's place that puts the middle of its shoe `along` its travel on its line: where it stands,
    turned with the melon (side by side on the screen, as a walk reads small)."""
    sg = 1.0 if side == "L" else -1.0
    lat = TRACK if lat is None else lat
    mid = rz(Vector((sg * S.FOOT_C[0] * lat, S.FOOT_C[1], 0.0)), BODY_TURN) + D * along
    off = rz(FOOT_MID[side], yaw)
    return Vector((mid.x - off.x, mid.y - off.y, 0.0))


# ================================================================ the footstep planner
def _smooth(u):
    u = min(1.0, max(0.0, u))
    return u * u * (3.0 - 2.0 * u)


def _curve(keys, f):
    """Piecewise eased values through (frame, value) keys."""
    if f <= keys[0][0]:
        return keys[0][1]
    for (f0, v0), (f1, v1) in zip(keys, keys[1:]):
        if f <= f1:
            return v0 + (v1 - v0) * _smooth((f - f0) / float(f1 - f0)) if f1 > f0 else v1
    return keys[-1][1]


class Stance:
    """A foot on the ground from `land` to `lift`: its flat ankle at `flat` (clip xy at the frame it lands),
    turned `yaw` (keys of (frame, deg) for a pivot), rolled through `pitch` keys (frame, deg)."""

    def __init__(self, land, lift, flat, yaw, pitch):
        self.land, self.lift, self.flat = land, lift, Vector(flat)
        self.yaw = yaw if isinstance(yaw, list) else [(land, yaw)]
        self.pitch = pitch

    def shifted(self, df):
        return Stance(self.land + df, self.lift + df, self.flat, [(f + df, v) for f, v in self.yaw],
                      [(f + df, v) for f, v in self.pitch])


class Swing:
    def __init__(self, height=0.026, peak=0.5, mid_pitch=10.0, mid_at=0.45, sweep=None):
        self.height, self.peak, self.mid_pitch, self.mid_at, self.sweep = height, peak, mid_pitch, mid_at, sweep


def plan_feet(c, side, stances, ground, swing, frames=None, rel=None):
    """Keys the leg (plant offset) and the shoe (pitch and yaw) of one side on every frame. `ground(f)` is how far
    the ground has gone by its travel at frame f (it goes by along -D); a stance stays put on it. `rel` records the
    feet's clip places for the checks."""
    stances = sorted(stances, key=lambda s: s.land)
    frames = range(c.N + 1) if frames is None else frames
    out = {}
    for f in frames:
        cur = next((s for s in stances if s.land <= f <= s.lift), None)
        if cur is not None:
            flat = cur.flat - D * (ground(f) - ground(cur.land))
            yaw = _curve(cur.yaw, f)
            th = _curve(cur.pitch, f)
            ank = ankle_of(flat, yaw, th)
            on = True
        else:
            a = max((s for s in stances if s.lift < f), key=lambda s: s.lift)
            b = min((s for s in stances if s.land > f), key=lambda s: s.land)
            u = (f - a.lift) / float(b.land - a.lift)
            th_a, th_b = _curve(a.pitch, a.lift), _curve(b.pitch, b.land)
            ya, yb = _curve(a.yaw, a.lift), _curve(b.yaw, b.land)
            p0 = ankle_of(a.flat - D * (ground(a.lift) - ground(a.land)), ya, th_a)
            p1 = ankle_of(b.flat, yb, th_b)
            s = (swing.sweep or _smooth)(u)
            th = _curve([(0.0, th_a), (swing.mid_at, swing.mid_pitch), (1.0, th_b)], u)
            yaw = ya + (yb - ya) * _smooth(u)
            hx = p0 + (p1 - p0) * s
            pk = swing.peak
            bump = math.sin(math.pi * (u / pk * 0.5 if u < pk else 0.5 + (u - pk) / (1.0 - pk) * 0.5))
            z = p0.z + (p1.z - p0.z) * u + swing.height * bump
            z = max(z, SOLE_CLEAR - low_z(th))
            ank = Vector((hx.x, hx.y, z))
            on = False
        off = ank - ANKLE[side]
        c.plant(side, f, w=1.0, off=(off.x, off.y, off.z), i="linear")
        c.k("foot_" + side, f, rot=(th, 0.0, yaw), i="linear")
        out[f] = (ank, on)
    if rel is not None:
        rel[side] = out
    return out


def looped(stances, n):
    return [s.shifted(k * n) for s in stances for k in (-1, 0, 1)]


def steady(speed):
    return lambda f: speed * f / FPS


# ================================================================ the poses
def stroll_body(c, f, i="smooth", k=1.0):
    """Its waddle's carriage: turned into its travel, leaning into it a touch, the chin up and its face turned back
    to you a little."""
    body(c, f, turn=BODY_TURN * k, lean=1.3 * k, tilt=2.7 * k, i=i)
    head(c, f, down=-3.0 * k, tilt=-1.0 * k, turn=HEAD_BACK * k, i=i)


# its travel in the pot's own frame (turned BODY_TURN + the runtime's yaw from facing you)
_TT = math.radians(TRAVEL_YAW + BODY_TURN)
ALONG_OUT, ALONG_FWD = math.cos(_TT), math.sin(_TT)


def swing_arm(c, side, f, swing=0.0, i="smooth", layer="main"):
    """A stubby arm held a little out for balance, the elbow soft, swinging a little along its travel (+ toward
    it): a waddle's arms, never flung."""
    sg = 1.0 if side == "L" else -1.0
    out = sg * ALONG_OUT * swing * 0.4
    fwd = ALONG_FWD * swing * 1.2
    arm(c, side, f, raise_=21.0 + out, fwd=fwd, elbow=20.0 + abs(swing) * 0.5, wrist=10.0, i=i, layer=layer)


def foot_yaws():
    return FOOT_YAW + TOE_OUT, FOOT_YAW - TOE_OUT


# ================================================================ the waddle
# frame, the dip, the pot over the planted foot (along SIDE), its rock in the screen plane toward that foot, its
# swivel (the swinging foot's side carried forward); the left foot down 0..14, the right 12..26
WALK_SWAY = ((0, -0.003, 0.008, 3.0, 3.5), (3, -0.009, 0.016, 6.0, 6.0), (8, 0.004, 0.019, 7.0, 6.5),
             (12, -0.003, -0.008, -3.0, -3.5), (15, -0.009, -0.016, -6.0, -6.0), (20, 0.004, -0.019, -7.0, -6.5),
             (24, -0.003, 0.008, 3.0, 3.5))
# a soft clay squash only: a squash of the cog's scale under a planted leg turned with it leaves a shear its joint
# cannot hold, so the foot would drift a hair on the floor
WALK_SQUASH = ((0, 0.997), (3, 0.988), (8, 1.005), (12, 0.997), (15, 0.988), (20, 1.005), (24, 0.997))
# the top counters half the rock a frame late (its face steadier than its pot), a little bob of its own each step
WALK_NOD = ((0, 0.5, -0.4), (4, 2.6, -1.2), (9, -0.8, -1.4), (12, 0.5, 0.4), (16, 2.6, 1.2), (21, -0.8, 1.4),
            (24, 0.5, -0.4))
# the left arm's swing toward its travel (the right's the other way), against the legs, a beat late
WALK_ARMS = ((0, -10.0), (4, -12.0), (9, -2.0), (12, 10.0), (16, 12.0), (21, 2.0), (24, -10.0))
WALK_PITCH = ((0, 0.0), (8, 0.0), (14, 24.0))                     # a round foot lands flat, peels off its toe
WALK_SWING = Swing(height=0.024, peak=0.45, mid_pitch=6.0, mid_at=0.45)
WALK_HALF = WALK_SPEED / FPS * 14 / 2.0


def walk_face(c, f, i="ease"):
    sunny(c, f, smile=0.55, i=i)
    gaze(c, f, 0.38, 0.06, i=i)
    fx(c, f, blush=0.15, glow=0.0, wet=0.0, i=i)


def _at(table, k, col=1):
    return _curve([(r[0], r[col]) for r in table], k)


def walk_pose(c, f, k=0, i="smooth", face=True):
    """Every channel but the feet as the waddle has it at its frame k, at frame f."""
    stroll_body(c, f, i=i)
    p = SIDE * _at(WALK_SWAY, k, 2)
    body(c, f, x=p.x, y=p.y, z=_at(WALK_SWAY, k, 1), tilt=_at(WALK_SWAY, k, 3), turn=_at(WALK_SWAY, k, 4), lean=0.0,
         i=i, layer="sway")
    squash_track(c, [(f, _at(WALK_SQUASH, k), i)])
    head(c, f, down=_at(WALK_NOD, k, 1), tilt=_at(WALK_NOD, k, 2), i=i, layer="nod")
    s = _at(WALK_ARMS, k)
    swing_arm(c, "L", f, s, i=i)
    swing_arm(c, "R", f, -s, i=i)
    hands(c, f, "relaxed", i=i)
    leaf_pose(c, f, "perky", k=0.6, i=i)
    stem(c, f, tilt=-3.0, i=i)
    if face:
        walk_face(c, f, i=i)


def walk_feet0(side):
    """Where the waddle's feet are at its frame 0: (flat ankle, yaw, pitch)."""
    yl, yr = foot_yaws()
    if side == "L":
        return flat_at("L", WALK_HALF, yl), yl, WALK_PITCH[0][1]
    flat = flat_at("R", WALK_HALF, yr) - D * (WALK_SPEED / FPS * 12)
    return flat, yr, _curve([(f + 12, v) for f, v in WALK_PITCH], 24)


def walk_waddle():
    c = Clip("walk_waddle", WALK_FRAMES, True, 1, "L S Q F B",
             "Its waddle toward +X (two little steps of 0.085 m, 0.21 m/s at 1x): turned into its travel and leaning "
             "into it a touch, chin up; each round foot lands flat and peels off its toe, planted "
             "while it carries the weight; the pot rocks over the planted foot and swivels with each step, a dip "
             "as it lands and a rise, the face steadier than the pot; the stubby arms held a little out for balance "
             "and swinging a little against the steps; the leaves and the bud bob after each step")
    N = WALK_FRAMES
    yl, yr = foot_yaws()
    st_l = [Stance(0, 14, flat_at("L", WALK_HALF, yl), yl, list(WALK_PITCH))]
    st_r = [Stance(12, 26, flat_at("R", WALK_HALF, yr), yr, [(f + 12, v) for f, v in WALK_PITCH])]
    g = steady(WALK_SPEED)
    plan_feet(c, "L", looped(st_l, N), g, WALK_SWING)
    plan_feet(c, "R", looped(st_r, N), g, WALK_SWING)
    stroll_body(c, 0)
    stroll_body(c, N)
    for f, z, sway, tilt, turn in WALK_SWAY:
        p = SIDE * sway
        body(c, f, x=p.x, y=p.y, z=z, tilt=tilt, turn=turn, lean=0.0, i="smooth", layer="sway")
    squash_track(c, [(f, v, "smooth") for f, v in WALK_SQUASH])
    for f, d, t in WALK_NOD:
        head(c, f, down=d, tilt=t, i="smooth", layer="nod")
    for f, s in WALK_ARMS:
        swing_arm(c, "L", f, s)
        swing_arm(c, "R", f, -s)
    hands(c, 0, "relaxed")
    leaf_pose(c, 0, "perky", k=0.6)
    stem(c, 0, tilt=-3.0)
    walk_face(c, 0)
    follow(c, plant=1.1, leaves_=1.2, limbs=0.4)
    return c


# ================================================================ setting off, stopping, turning round
def square(side, turn=-TRAVEL_YAW):
    """Its feet where it stands square to you, turned `turn` in the clip (the runtime's yaw undone): (flat ankle,
    yaw)."""
    a = rz(Vector((ANKLE[side].x, ANKLE[side].y, 0.0)), turn)
    return Vector((a.x, a.y, 0.0)), turn


def ramp_ground(t0, frames):
    """How far the ground goes by under a stroll setting off (the behaviour eases in to its pace over
    STROLL_START from STROLL_FLOOR of it), from `t0` s into it, at each frame."""
    G = [0.0]
    for f in range(frames + 40):
        acc = 0.0
        for k in range(8):
            t = t0 + (f + (k + 0.5) / 8.0) / FPS
            u = min(1.0, t / STROLL_START)
            acc += STROLL * max(STROLL_FLOOR, u * u * (3.0 - 2.0 * u)) / (8.0 * FPS)
        G.append(G[-1] + acc)
    return lambda f: G[int(f)] + (G[int(f) + 1] - G[int(f)]) * (f - int(f)) if f >= 0 else 0.0


def _ramp_from():
    t = 0.0
    while STROLL * max(STROLL_FLOOR, _smooth(t / STROLL_START)) <= MOVING:
        t += 0.001
    return t


def stand_pose(c, f, i="ease"):
    """Its standing pose, square to you as the idle has it (turned back from the runtime's yaw in the clip)."""
    body(c, f, turn=-TRAVEL_YAW, tilt=0.0, lean=0.0, x=0.0, y=0.0, i=i)
    head(c, f, down=0.0, tilt=0.0, turn=0.0, i=i)
    relaxed_arms(c, f, i=i)


def walk_start():
    c = own_clip("walk_start", 36, False, 1, "L S F",
                 "Sets off from a standstill as the behaviour eases into its waddle: square to you, an eager little "
                 "bob (down, the leaves perking up, up onto its toes), the near foot steps out as the pot turns into "
                 "its travel, the far foot swings through, and it lands in the waddle's first frame")
    rest_face(c)
    N = 36
    g = ramp_ground(_ramp_from(), N)
    fl, yl, pl = walk_feet0("L")
    fr, yr, pr = walk_feet0("R")
    sl, ys = square("L")
    sr, _ = square("R")
    r_land = 21
    r_flat = fr + D * (g(N) - g(r_land))
    plan_feet(c, "R", [Stance(0, 11, sr, ys, [(0, 0.0), (5, 0.0), (8, 14.0), (11, 24.0)]),
                       Stance(r_land, N + 20, r_flat, yr, [(r_land, 0.0), (r_land + 3, 0.0), (r_land + 8, 0.0),
                                                           (N, pr), (N + 20, pr)])],
              g, Swing(height=0.026, peak=0.45, mid_pitch=6.0))
    plan_feet(c, "L", [Stance(0, 23, sl, ys, [(0, 0.0), (5, 0.0), (8, 12.0), (12, 4.0), (18, 0.0), (23, 24.0)]),
                       Stance(N, N + 20, fl, yl, [(N, pl), (N + 20, pl)])],
              g, Swing(height=0.026, peak=0.45, mid_pitch=6.0))
    stand_pose(c, 0)
    # the eager bob: down, then up onto its toes
    squash_track(c, [(0, 1.0, "ease"), (4, 0.955, "ease"), (8, 1.035, "out"), (13, 0.99, "ease"), (18, 1.0, "ease")])
    body(c, 4, turn=-TRAVEL_YAW, lean=2.0, tilt=0.0, z=-0.006)
    body(c, 8, turn=-TRAVEL_YAW + 4.0, lean=-1.0, tilt=0.0, z=0.010, i="out")
    head(c, 4, down=4.0, tilt=0.0)
    head(c, 8, down=-5.0, tilt=0.0, i="out")
    for side in ("L", "R"):
        arm(c, side, 4, raise_=6.0, fwd=0.0, elbow=24.0, wrist=10.0)
        arm(c, side, 9, raise_=22.0, fwd=6.0, elbow=18.0, wrist=4.0, i="out")
    leaf_pose(c, 0, "rest")
    leaf_pose(c, 5, "rest", k=0.0)
    leaf_pose(c, 11, "perky", k=1.0)
    body(c, 20, turn=BODY_TURN - 2.0, tilt=2.0, lean=1.0, z=0.0)
    head(c, 18, down=-4.0, tilt=0.0, turn=HEAD_BACK)
    swing_arm(c, "L", 22, 10.0)
    swing_arm(c, "R", 22, -10.0)
    walk_pose(c, N, 0, i="ease")
    for f in (0, 14):
        body(c, f, x=0.0, y=0.0, z=0.0, tilt=0.0, turn=0.0, lean=0.0, layer="sway")
        head(c, f, down=0.0, tilt=0.0, layer="nod")
    body(c, 22, z=-0.008, i="smooth", layer="sway")
    stem(c, 0)
    lids(c, 3, up=0.0, low=0.0)
    mouth(c, 4, shape=SMILE, open_=0.0, width=0.8)
    gaze(c, 2, 0.5, 0.1)
    walk_face(c, N)
    follow(c, plant=1.0, leaves_=1.1, limbs=0.4)
    return c


def walk_stop():
    c = own_clip("walk_stop", 36, False, 1, "L S F",
                 "Out of the waddle's frame 0, standing: the back foot comes through and sets down by the other, "
                 "the front one shifts in beside it as the pot turns back square to you; a little bob as it lands on "
                 "both feet, the leaves bouncing after, a pleased little nod")
    rest_face(c)
    walk_pose(c, 0, 0)
    N = 36
    g = lambda f: 0.0
    fl, yl, pl = walk_feet0("L")
    fr, yr, pr = walk_feet0("R")
    sl, ys = square("L")
    sr, _ = square("R")
    plan_feet(c, "R", [Stance(-20, 2, fr, yr, [(-20, pr), (0, pr), (2, 24.0)]),
                       Stance(14, N + 10, sr, ys, [(14, 0.0), (17, 0.0)])],
              g, Swing(height=0.022, peak=0.45, mid_pitch=6.0))
    plan_feet(c, "L", [Stance(-10, 16, fl, yl, [(-10, pl), (0, pl), (3, 0.0), (10, 0.0), (16, 20.0)]),
                       Stance(25, N + 10, sl, ys, [(25, 0.0), (28, 0.0)])],
              g, Swing(height=0.018, peak=0.45, mid_pitch=5.0))
    body(c, 8, turn=BODY_TURN * 0.5, tilt=1.0, lean=1.0)
    body(c, 22, turn=-TRAVEL_YAW + 3.0, tilt=0.0, lean=0.0, x=0.0, y=0.0)
    body(c, N, turn=-TRAVEL_YAW, tilt=0.0, lean=0.0, x=0.0, y=0.0)
    head(c, 10, down=-3.0, tilt=0.0, turn=HEAD_BACK * 0.5)
    head(c, 24, down=0.0, tilt=0.0, turn=0.0)
    head(c, N, down=0.0, tilt=0.0, turn=0.0)
    for f, z, t in ((4, -0.006, -2.0), (10, 0.0, 0.0), (26, -0.010, -1.5), (31, 0.003, 0.0), (N, 0.0, 0.0)):
        body(c, f, x=0.0, y=0.0, z=z, tilt=t, turn=0.0, lean=0.0, i="smooth", layer="sway")
    squash_track(c, [(0, _at(WALK_SQUASH, 0), "smooth"), (5, 0.975, "smooth"), (12, 1.005, "smooth"),
                     (27, 0.955, "smooth"), (31, 1.02, "smooth"), (N, 1.0, "smooth")])
    for f, d, t in ((0, 0.5, -1.0), (8, 0.0, 0.0)):
        head(c, f, down=d, tilt=t, i="smooth", layer="nod")
    head(c, 28, down=0.0, layer="pleased")
    head(c, 31, down=6.0, i="out", layer="pleased")
    head(c, N, down=0.0, layer="pleased")
    swing_arm(c, "L", 6, 8.0)
    swing_arm(c, "R", 6, -8.0)
    relaxed_arms(c, 22)
    relaxed_arms(c, N)
    leaf_pose(c, 0, "perky", k=0.6)
    leaf_pose(c, 24, "rest")
    leaf_flap(c, 27, amp=0.7)
    stem(c, 0, tilt=-3.0)
    stem(c, 24, tilt=0.0)
    sunny(c, 20)
    gaze(c, 20, 0.0, 0.0)
    lids(c, 29, up=0.8, shape=HAPPY)
    lids(c, 34, up=0.08, shape=OPEN)
    follow(c, plant=1.1, leaves_=1.2, limbs=0.4)
    return c


def walk_turn():
    c = own_clip("walk_turn", 30, False, 1, "S F",
                 "Turns round under way with a quick shuffle: on the balls of its feet it swivels square to you (the "
                 "runtime flips its facing there, so the flip never shows), the eyes already its new way, the leaves "
                 "swinging round after; then the near foot steps out into the waddle and it lands in its first frame")
    rest_face(c)
    walk_pose(c, 0, 0)
    N = 30
    flip = 5
    g = lambda f: STROLL * max(0.0, f - flip) / FPS
    fl, yl, pl = walk_feet0("L")
    fr, yr, pr = walk_feet0("R")

    def square_at(side, f):
        u = _smooth((f - flip) / 5.0) if f > flip else 0.0
        return square(side, -TRAVEL_YAW * u)

    for side, (fw, yw, pw), lift, land in (("R", (fr, yr, pr), 12, 21), ("L", (fl, yl, pl), 21, N)):
        keys = {}
        for f in range(0, lift + 1):
            if f <= flip:
                u = _smooth(f / float(flip))
                a, y = square(side, 0.0)
                keys[f] = (fw + (a - fw) * u, yw + (y - yw) * u, (pw if f == 0 else 0.0) * (1 - u) + 12.0 * u)
            else:
                a, y = square_at(side, f)
                keys[f] = (a - D * (g(f) - g(flip)), y, 12.0 * (1 - _smooth((f - flip) / 4.0)))
        _plan_keyed(c, side, keys, lift, land, g, fw, yw, pw, N)
    body(c, flip, turn=0.0, tilt=0.0, lean=0.0, x=0.0, y=0.0)
    head(c, flip, down=-2.0, tilt=0.0, turn=0.0)
    body(c, flip + 5, turn=-TRAVEL_YAW, tilt=0.0, lean=0.0)
    for side in ("L", "R"):
        arm(c, side, flip, raise_=16.0, fwd=0.0, elbow=22.0, wrist=10.0)
    body(c, 20, turn=BODY_TURN - 4.0, tilt=2.0, lean=1.0)
    head(c, flip + 4, down=-5.0, tilt=4.0, turn=10.0, i="out")
    head(c, 22, down=-3.0, tilt=0.0, turn=HEAD_BACK)
    gaze(c, 0, 0.38, 0.06)
    gaze(c, 3, 0.0, 0.1)
    gaze(c, flip + 3, 0.55, 0.1)
    swing_arm(c, "L", 18, 10.0)
    swing_arm(c, "R", 18, -10.0)
    for f in (flip,):
        body(c, f, x=0.0, y=0.0, z=0.0, tilt=0.0, turn=0.0, lean=0.0, layer="sway")
        head(c, f, down=0.0, tilt=0.0, layer="nod")
    squash_track(c, [(flip, 1.02, "smooth"), (flip + 6, 0.985, "smooth")])
    leaf_pose(c, flip, "perky", k=1.0)
    walk_pose(c, N, 0, i="ease", face=False)
    walk_face(c, N)
    follow(c, plant=1.3, leaves_=1.4, limbs=0.4)
    return c


def _plan_keyed(c, side, keys, lift, land, g, fw, yw, pw, N):
    """A foot keyed frame by frame (`keys`: flat ankle, yaw, pitch) up to `lift`, then a step down on its stroll's
    frame-0 place at `land`, planted to the end."""
    a = keys[lift]
    fwalk, ywalk, pwalk = walk_feet0(side)
    if side == "L":
        b_flat, b_pitch = fwalk, [(land, pwalk), (land + 20, pwalk)]
    else:
        b_flat = fwalk + D * (g(N) - g(land))
        b_pitch = [(land, 0.0), (land + 3, 0.0), (land + 8, 0.0), (N, pwalk), (N + 20, pwalk)]
    sw = Swing(height=0.026, peak=0.45, mid_pitch=8.0)
    for f in range(0, N + 1):
        if f <= lift:
            flat, yaw, th = keys[f]
            ank = ankle_of(flat, yaw, th)
        elif f < land:
            u = (f - lift) / float(land - lift)
            p0 = ankle_of(a[0], a[1], a[2])
            p1 = ankle_of(b_flat, ywalk, _curve(b_pitch, land))
            th = _curve([(0.0, a[2]), (sw.mid_at, sw.mid_pitch), (1.0, _curve(b_pitch, land))], u)
            yaw = a[1] + (ywalk - a[1]) * _smooth(u)
            hx = p0 + (p1 - p0) * _smooth(u)
            bump = math.sin(math.pi * (u / sw.peak * 0.5 if u < sw.peak else 0.5 + (u - sw.peak) / (1.0 - sw.peak)
                                       * 0.5))
            z = max(p0.z + (p1.z - p0.z) * u + sw.height * bump, SOLE_CLEAR - low_z(th))
            ank = Vector((hx.x, hx.y, z))
        else:
            th = _curve(b_pitch, f)
            yaw = ywalk
            ank = ankle_of(b_flat - D * (g(f) - g(land)), yaw, th)
        off = ank - ANKLE[side]
        c.plant(side, f, w=1.0, off=(off.x, off.y, off.z), i="linear")
        c.k("foot_" + side, f, rot=(th, 0.0, yaw), i="linear")


# ================================================================ the hurry waddle
JOG_PITCH = ((0, 0.0), (2, 0.0), (5, 26.0))
JOG_SWING = Swing(height=0.040, peak=0.40, mid_pitch=30.0, mid_at=0.32)


def jog():
    c = own_clip("jog", JOG_FRAMES, True, 1, "L S F B",
                 "In a hurry, its hurry waddle toward +X (two quick bouncing steps of 0.24 m, 0.72 m/s at 1x): quick "
                 "little steps with a hop between, the feet planted while they push; the pot leaning into its way and "
                 "rocking over each step, the arms tucked to the pot pumping a little (never flung), the leaves "
                 "streaming back and the bud pressed back on its stem, eager eyes ahead")
    N = JOG_FRAMES
    yl, yr = foot_yaws()
    half = JOG_SPEED / FPS * 5 / 2.0
    st_l = [Stance(0, 5, flat_at("L", half, yl, 0.9), yl, list(JOG_PITCH))]
    st_r = [Stance(10, 15, flat_at("R", half, yr, 0.9), yr, [(f + 10, v) for f, v in JOG_PITCH])]
    g = steady(JOG_SPEED)
    plan_feet(c, "L", looped(st_l, N), g, JOG_SWING)
    plan_feet(c, "R", looped(st_r, N), g, JOG_SWING)
    # leaning into its way: the top toward its travel
    for f in (0, N):
        body(c, f, turn=BODY_TURN, lean=4.0, tilt=9.0, i="smooth")
        head(c, f, down=-4.0, tilt=1.5, turn=HEAD_BACK, i="smooth")      # the pot one stiff mass, leaning
    for f, z, sway, tilt, turn in ((0, 0.000, 0.006, 2.5, 3.0), (2.5, -0.014, 0.010, 4.0, 4.0),
                                   (5, 0.000, 0.006, 2.5, 3.0), (7.5, 0.022, 0.0, 0.0, 0.0),
                                   (10, 0.000, -0.006, -2.5, -3.0), (12.5, -0.014, -0.010, -4.0, -4.0),
                                   (15, 0.000, -0.006, -2.5, -3.0), (17.5, 0.022, 0.0, 0.0, 0.0),
                                   (20, 0.000, 0.006, 2.5, 3.0)):
        p = SIDE * sway
        body(c, f, x=p.x, y=p.y, z=z, tilt=tilt, turn=turn, lean=0.0, i="smooth", layer="sway")
    squash_track(c, [(0, 0.99, "smooth"), (2.5, 0.955, "smooth"), (5, 1.0, "smooth"), (7.5, 1.03, "smooth"),
                     (10, 0.99, "smooth"), (12.5, 0.955, "smooth"), (15, 1.0, "smooth"), (17.5, 1.03, "smooth"),
                     (20, 0.99, "smooth")])
    for f, d in ((0, 0.0), (3.5, 3.0), (8.5, -1.5), (10, 0.0), (13.5, 3.0), (18.5, -1.5), (20, 0.0)):
        head(c, f, down=d, i="smooth", layer="nod")
    # the arms tucked to the pot, a little pump with the steps
    for f, s in ((0, -6.0), (1, -8.0), (6, 0.0), (11, 8.0), (16, 0.0), (20, -6.0)):
        tucked_arms(c, f, i="smooth", side="L", swing=s)
        tucked_arms(c, f, i="smooth", side="R", swing=-s)
    # the leaves streaming back, the bud pressed back on its stem
    leaf_pose(c, 0, "streamed")
    leaf_pose(c, N, "streamed")
    stem(c, 0, tilt=-16.0, lean=-4.0)
    stem(c, N, tilt=-16.0, lean=-4.0)
    bud(c, 0, tilt=-10.0)
    bud(c, N, tilt=-10.0)
    # ... fluttering in the wind of its hurry, each blade a little after the other: never a flap of wings
    for k, nm in enumerate(S.LEAF_NAMES):
        comp, sg = LEAF_LIFT_COMP[nm]
        osc(c, "leaf_%s_02" % nm, "rot", comp, sg * 5.0, 10, phase=1.7 * k, layer="flutter")
    sunny(c, 0, smile=0.4)
    mouth(c, 0, shape=SMILE, open_=0.15, width=0.3)
    lids(c, 0, up=0.0, low=0.05, shape=OPEN, tilt=-2.0)
    gaze(c, 0, 0.55, 0.0, pupil=1.0)
    fx(c, 0, blush=0.3, glow=0.0, wet=0.0)
    follow(c, plant=1.0, leaves_=0.45, limbs=0.2)
    return c


WALK = [walk_waddle, walk_start, jog, walk_stop, walk_turn]
