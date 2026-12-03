"""Melow's walk (docs/melow.md, "Its walk"): a nonchalant stroll, the walk of someone super chill and a bit cocky
in no hurry at all; how it sets off, stops, turns round, and its easy jog when it has to hurry.

Every foot is placed by a little footstep planner: each step is a foothold on the ground, and while a foot
carries the weight its ankle is solved so the shoe rolls heel to toe on the floor without slipping (the rolling
contact of its sole, from the same sample points the floor keeper uses), while the ground goes by under the clip
at the speed the engine moves it (`ground`, metres along its travel). The runtime turns a gait's body 25 degrees
into its travel (src/motion/body.rs, TRAVEL_YAW): its travel in the clip is that much toward the viewer from +X
(`D`), so a planted foot stays put on the screen's floor once turned.
"""

import math

import numpy as np
from mathutils import Vector

import melow_spec as S
from melow_clips import (SMILE, arm, arm_to, body, brow_raise, brows, chill, fingers, follow, fx, gaze, glasses,
                         hand_on_hip, hands, head, leaf, lens, lids, mouth, nod, own_clip, rest_face, shoulder,
                         squash_track, Clip, _foot_samples)

FPS = 30.0
TRAVEL_YAW = 25.0
_TY = math.radians(TRAVEL_YAW)
D = Vector((math.cos(_TY), -math.sin(_TY), 0.0))      # its travel in the clip: screen right once the runtime yaws it

# the walk: 24 frames (the jelly's), two steps of 0.12 m, 0.30 m/s at 1x; its stroll (0.18 m/s, the behaviour's
# Temperament::MELOW) plays it at 0.6x: a step every 0.67 s, 90 to the minute, the beat its head nods to
WALK_FRAMES = 24
WALK_STEP = 0.12
WALK_SPEED = WALK_STEP * 2 / (WALK_FRAMES / FPS)
STROLL = 0.18
STROLL_START = 0.8          # the behaviour's ramp to its stroll (Temperament::MELOW.stroll_start), eased
STROLL_FLOOR = 0.15         # ... from this share of it
MOVING = 0.03               # the engine counts it moving past this (src/motion/director.rs MOVING)
# the jog: 20 frames, two bounding steps of a third of a metre, 1 m/s at 1x
JOG_FRAMES = 20
JOG_STEP = 1.0 / 3.0
JOG_SPEED = JOG_STEP * 2 / (JOG_FRAMES / FPS)

BODY_TURN = 8.0             # the melon turned this much more into its travel than the runtime's yaw
# its own side to side (toward its left foot), turned with it: mostly across the screen once the runtime yaws it,
# so the hips' sway over the planted foot reads at the desktop's size (across its travel is the screen's depth)
SIDE = Vector((math.cos(math.radians(BODY_TURN)), math.sin(math.radians(BODY_TURN)), 0.0))
HEAD_BACK = -4.0            # its face turned back toward you a little
FOOT_YAW = 16.0             # the shoes a little more toward its travel (clip degrees; 65 is straight along it)
TOE_OUT = 11.0              # and a little out, each its own way
TRACK = 0.95                # its feet's lines as far apart as its standing feet, a touch in

# the gaits (meta "gaits"): stride, frames a loop, speed at 1x, from the numbers its clips are planned with
GAITS = {
    "walk_waddle": {"frames": WALK_FRAMES, "stride_m": WALK_STEP, "steps_per_loop": 2,
                    "speed_m_s": round(WALK_SPEED, 6),
                    "note": "its stroll, nonchalant: each shoe planted heel to toe while the ground goes by at this "
                            "speed (25 degrees toward the viewer from +X in the clip, the runtime's yaw); its 0.18 m/s "
                            "stroll plays it at 0.6x"},
    "jog": {"frames": JOG_FRAMES, "stride_m": round(JOG_STEP, 4), "steps_per_loop": 2,
            "speed_m_s": round(JOG_SPEED, 6),
            "note": "in a hurry: an easy bounding jog, a float between steps, the feet planted while they push"},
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
    """Its stroll's carriage: turned into its travel, laid back (the top back from where it goes), the chin up
    and its face turned back to you a little."""
    body(c, f, turn=BODY_TURN * k, lean=-7.0 * k, tilt=-5.0 * k, i=i)
    head(c, f, down=-9.0 * k, tilt=2.5 * k, turn=HEAD_BACK * k, i=i)


# its travel in the melon's own frame (turned BODY_TURN + the runtime's yaw from facing you): this much out to its
# left side, this much toward its front; an arm swung along it swings across the screen, where a swing toward
# its front alone goes mostly into the screen's depth and never shows
_TT = math.radians(TRAVEL_YAW + BODY_TURN)
ALONG_OUT, ALONG_FWD = math.cos(_TT), math.sin(_TT)


def loose_arm(c, side, f, swing=0.0, i="smooth", layer="main", low=0.0):
    """An arm hanging loose and low by its side, the elbow soft; swing + toward its travel (across the screen),
    - back: out and ahead for the left arm (the far one), across in front of the melon for the right one; it
    goes in toward the melon less than out, and the hand trails, dropped at the wrist, on the way back. The far
    (left) arm hangs in close by the melon, showing past it as it swings ahead."""
    sg = 1.0 if side == "L" else -1.0
    if side == "R":
        # the near arm, in front of the belly: a fuller swing and a softer elbow, so it reads as an arm swinging
        swing *= 1.35
        low -= 4.0
    out = sg * ALONG_OUT * swing
    out *= 0.6 if out > 0.0 else 0.4
    fwd = ALONG_FWD * swing * 1.4
    arm(c, side, f, raise_=(-7.0 if side == "L" else 2.5) + out - low, fwd=fwd,
        elbow=16.0 + abs(swing) * 0.6 + (10.0 if side == "R" else 0.0),
        wrist=12.0 + abs(swing) * 0.5, i=i, layer=layer)


def foot_yaws():
    return FOOT_YAW + TOE_OUT, FOOT_YAW - TOE_OUT


# ================================================================ the stroll
# the step's sway, dip and twist over its carriage (the left foot down 0..14, the right 12..26): frame, the dip,
# the hips over the planted foot (along SIDE, its own side to side: across the screen), the top rolled back the
# other way (so the melon swings from its hips, its top steadier), the turn after the leg; a soft dip, a lazy rise
WALK_SWAY = ((0, -0.003, 0.006, -2.5, -2.5), (3, -0.007, 0.018, -5.5, -1.5), (7, 0.002, 0.024, -7.0, 0.0),
             (12, -0.003, -0.006, 2.5, 2.5), (15, -0.007, -0.018, 5.5, 1.5), (19, 0.002, -0.024, 7.0, 0.0),
             (24, -0.003, 0.006, -2.5, -2.5))
WALK_SQUASH = ((0, 0.994), (3, 0.987), (8, 1.005), (12, 0.994), (15, 0.987), (20, 1.005), (24, 0.994))
# the head rides the step a frame late, a little nod on each beat; it counters the sway so the glasses stay steady
WALK_NOD = ((0, 0.5, 0.6), (5, 3.8, 1.6), (10, -1.0, 2.2), (12, 0.5, -0.6), (17, 3.8, -1.6), (22, -1.0, -2.2),
            (24, 0.5, 0.6))
# the left arm's swing toward its travel (the right's the other way): lazily against the legs, a beat late, the
# swing through quicker than the hang at each end
WALK_ARMS = ((0, -22.0), (3, -26.0), (8, -6.0), (12, 22.0), (15, 26.0), (20, 6.0), (24, -22.0))
WALK_PITCH = ((0, -13.0), (3, 0.0), (8, 0.0), (14, 34.0))       # heel strike, flat, toe off
WALK_SWING = Swing(height=0.034, peak=0.42, mid_pitch=10.0, mid_at=0.45)
WALK_HALF = WALK_SPEED / FPS * 14 / 2.0                           # a stance carries the foot 0.14 m: +-0.07


def walk_face(c, f, i="ease"):
    chill(c, f, smile=0.45, i=i)
    glasses(c, f, 0.0, i=i)
    gaze(c, f, 0.35, 0.05, i=i)
    fx(c, f, blush=0.15, sheen=0.0, i=i)
    lens(c, f, glint=0.0, see=0.0, i=i)


def _at(table, k, col=1):
    """A stroll table's column at its frame k, eased between its keys as the clip has it."""
    return _curve([(r[0], r[col]) for r in table], k)


def walk_pose(c, f, k=0, i="smooth", face=True):
    """Every channel but the feet as the stroll has it at its frame k, at frame f."""
    stroll_body(c, f, i=i)
    p = SIDE * _at(WALK_SWAY, k, 2)
    body(c, f, x=p.x, y=p.y, z=_at(WALK_SWAY, k, 1), tilt=_at(WALK_SWAY, k, 3), turn=_at(WALK_SWAY, k, 4), lean=0.0,
         i=i, layer="sway")
    squash_track(c, [(f, _at(WALK_SQUASH, k), i)])
    head(c, f, down=_at(WALK_NOD, k, 1), tilt=_at(WALK_NOD, k, 2), i=i, layer="nod")
    s = _at(WALK_ARMS, k)
    loose_arm(c, "L", f, s, i=i)
    loose_arm(c, "R", f, -s, i=i)
    hands(c, f, "relaxed", i=i)
    leaf(c, f, lift=-6.0, swing=-4.0, i=i)
    if face:
        walk_face(c, f, i=i)


def walk_feet0(side, k=0):
    """Where the stroll's feet are at its frame 0 (or 12, `k`, the right foot down): (flat ankle, yaw, pitch) of
    the foot `side`."""
    yl, yr = foot_yaws()
    down = "L" if k == 0 else "R"
    yaw = yl if side == "L" else yr
    if side == down:
        return flat_at(side, WALK_HALF, yaw), yaw, WALK_PITCH[0][1]
    # the other foot landed 12 frames before and is peeling off its toe
    flat = flat_at(side, WALK_HALF, yaw) - D * (WALK_SPEED / FPS * 12)
    return flat, yaw, _curve([(f + 12, v) for f, v in WALK_PITCH], 24)


def walk_waddle():
    c = Clip("walk_waddle", WALK_FRAMES, True, 1, "L S Q F B",
             "Its stroll toward +X, nonchalant (two steps of 0.12 m, 0.30 m/s at 1x, its 0.18 m/s stroll at 0.6x): "
             "turned into its travel and laid back, chin up; each shoe lands on its heel, rolls flat and peels off "
             "its toe, planted while it carries the weight, toes a little out; the hips sway over the planted foot "
             "with a soft dip after each step and a rise, the arms hang loose and low and swing lazily against the "
             "steps a beat late, the head nods each step to a beat only it hears, the stem and the leaf bob after")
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
        loose_arm(c, "L", f, s)
        loose_arm(c, "R", f, -s)
    hands(c, 0, "relaxed")
    leaf(c, 0, lift=-6.0, swing=-4.0)
    walk_face(c, 0)
    follow(c, stem_gain=1.1, limb_gain=0.5)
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
    """The time into a stroll the engine sees it moving (MOVING) and sets off its first step."""
    t = 0.0
    while STROLL * max(STROLL_FLOOR, _smooth(t / STROLL_START)) <= MOVING:
        t += 0.001
    return t


def walk_start():
    c = own_clip("walk_start", 36, False, 1, "L S F",
                 "Sets off from a standstill, as the behaviour eases into its stroll: square to you, a little shrug "
                 "(the shoulders up, the hand off its hip, the head down a touch), the near foot steps out as the "
                 "melon turns into its travel, the far foot swings through, and it lands in the stroll's first frame")
    rest_face(c)
    N = 36
    g = ramp_ground(_ramp_from(), N)
    # where the stroll will have its feet at frame N (its frame 0), the ground going on at its pace after
    fl, yl, pl = walk_feet0("L")
    fr, yr, pr = walk_feet0("R")
    sl, ys = square("L")
    sr, _ = square("R")
    # the near (right) foot first: off its toe at 10, down on its heel at 21, planted to N and on
    r_land = 21
    r_flat = fr + D * (g(N) - g(r_land))
    plan_feet(c, "R", [Stance(0, 10, sr, ys, [(0, 0.0), (5, 0.0), (10, 26.0)]),
                       Stance(r_land, N + 20, r_flat, yr, [(r_land, -13.0), (r_land + 3, 0.0), (r_land + 8, 0.0),
                                                           (N, pr), (N + 20, pr)])],
              g, Swing(height=0.026, peak=0.45, mid_pitch=8.0))
    plan_feet(c, "L", [Stance(0, 23, sl, ys, [(0, 0.0), (17, 0.0), (23, 30.0)]),
                       Stance(N, N + 20, fl, yl, [(N, pl), (N + 20, pl)])],
              g, Swing(height=0.026, peak=0.45, mid_pitch=8.0))
    # square to you and settled as it stands (the idle's stance), the right hand on its hip
    body(c, 0, turn=-TRAVEL_YAW, tilt=-3.0, lean=-3.0, x=0.006)
    head(c, 0, tilt=4.0, down=-2.0)
    hand_on_hip(c, "R", 0)
    arm(c, "L", 0, raise_=8.0, fwd=-6.0, elbow=16.0, wrist=10.0)
    for side in ("L", "R"):
        fingers(c, side, 0, "relaxed")
    body(c, 6, turn=-TRAVEL_YAW, tilt=-1.0, lean=-2.0, x=0.0)
    # the shrug: the shoulders up and the head down a touch, the hand off its hip on the way down
    for side in ("L", "R"):
        c.k("arm_%s_01" % side, 0, loc=(0.0, 0.0, 0.0), layer="shrug")
        c.k("arm_%s_01" % side, 7, loc=(0.0, 0.0, 0.022), i="out", layer="shrug")
        c.k("arm_%s_01" % side, 15, loc=(0.0, 0.0, 0.0), layer="shrug")
    head(c, 0, down=0.0, tilt=0.0, layer="shrug")
    head(c, 7, down=5.0, tilt=-3.0, i="out", layer="shrug")
    head(c, 15, down=0.0, tilt=0.0, layer="shrug")
    squash_track(c, [(0, 1.0, "ease"), (7, 1.025, "out"), (13, 0.985, "ease"), (18, 1.0, "ease")])
    arm(c, "R", 8, raise_=14.0, fwd=6.0, elbow=30.0, wrist=6.0)
    arm(c, "L", 8, raise_=12.0, fwd=4.0, elbow=24.0, wrist=6.0)
    # it turns into its travel as the first foot steps out
    body(c, 20, turn=BODY_TURN - 4.0, tilt=-3.0, lean=-5.0, x=0.0)
    head(c, 18, down=-6.0, tilt=2.0, turn=HEAD_BACK)
    loose_arm(c, "L", 22, 12.0)
    loose_arm(c, "R", 22, -12.0)
    walk_pose(c, N, 0, i="ease")
    for f in (0, 14):
        body(c, f, x=0.0, y=0.0, z=0.0, tilt=0.0, turn=0.0, lean=0.0, layer="sway")
        head(c, f, down=0.0, tilt=0.0, layer="nod")
    body(c, 22, z=-0.010, i="smooth", layer="sway")
    leaf(c, 0, lift=0.0, swing=0.0)
    brow_raise(c, 3, side="L", up=0.7, dur=12)
    chill(c, 8, smile=0.45)
    walk_face(c, N)
    follow(c, stem_gain=1.0, limb_gain=0.5)
    return c


def hand_on_flank(c, side, f, i="ease", z=0.32, front=12.0):
    """The hand laid flat on its flank at its hip (`front` degrees round from its side toward its face, at height
    z), the fingers down and forward along the rind, the elbow out and a little back: a hand on its hip that
    touches it."""
    p = Vector(S.surface_along((0.0, 0.0, z), (math.cos(math.radians(front)), -math.sin(math.radians(front)), 0.0)))
    n = Vector(tuple(float(v) for v in S.body_normal(np.array(tuple(p))))).normalized()
    down = Vector((0.0, -0.35, -1.0))
    down = (down - n * down.dot(n)).normalized()
    arm_to(c, side, f, tuple(p + n * 0.017), root=shoulder(0.0, 0.0, 0.0), pole=(1.0, 0.45, 0.25),
           hand=tuple(down), thumb=tuple((Vector((0.0, 1.0, 0.25)) - n * 0.25).normalized()), i=i, clamp=True,
           fingers_="relaxed")


# the settle: its weight on its right foot (the near one), the hip out over it, the top rolled back the other way,
# the head cocked to keep the glasses level, the left leg loose, its foot flat (as its idle has it)
SETTLE_HIP = 0.03
SETTLE_TILT = 9.0


def walk_stop():
    return _walk_stop("walk_stop", 0)


def walk_stop_right():
    return _walk_stop("walk_stop_right", 12)


def _walk_stop(name, k):
    """The stop out of the stroll's frame k: 0 (its left foot just down, the right peeling off behind) or 12 (the
    other way round). The engine starts it from the foot last down, as far into it as the walk is past it (its first
    frames go on as the walk's): wherever it stops, the back foot is already on its way through."""
    right = k == 12
    c = own_clip(name, 36, False, 1, "L S F",
                 "Out of the stroll's frame %d (its %s foot just down), standing: the back foot comes through and "
                 "sets down by the other, the front one shifts in beside it as the melon turns back square to you; "
                 "the weight drops onto its right hip with a little dip, the hip out over that foot and the top rolled "
                 "back, the other leg loose, its foot flat as its rest has it, the right hand flat on its hip, the elbow out; "
                 "a slow nod" % (k, "right" if right else "left"))
    rest_face(c)
    walk_pose(c, 0, k)
    N = 36
    g = lambda f: 0.0
    fl, yl, pl = walk_feet0("L", k)
    fr, yr, pr = walk_feet0("R", k)
    sl, ys = square("L")
    sr, _ = square("R")
    # the loose left foot sets down a touch out and ahead, toes out, and stays flat as the weight goes off it: its rest
    # has it flat, so a roll onto its ball would only come back down as the idle fades in
    sl_loose = sl + rz(Vector((0.012, -0.018, 0.0)), -TRAVEL_YAW)
    back = Swing(height=0.022, peak=0.45, mid_pitch=8.0)
    shift = Swing(height=0.016, peak=0.45, mid_pitch=6.0)
    if not right:
        # the right foot comes through to stand square, the left shifts in loose
        plan_feet(c, "R", [Stance(-20, 2, fr, yr, [(-20, pr), (0, pr), (2, 34.0)]),
                           Stance(14, N + 10, sr, ys, [(14, -6.0), (17, 0.0)])], g, back)
        plan_feet(c, "L", [Stance(-10, 16, fl, yl, [(-10, pl), (0, pl), (3, 0.0), (10, 0.0), (16, 24.0)]),
                           Stance(26, N + 10, sl_loose, ys + 12.0, [(26, -4.0), (29, 0.0)])], g, shift)
    else:
        # the left foot comes through and sets down loose, flat while it takes the weight, the right shifts in
        # square under it and the weight goes over onto it, the left staying flat
        plan_feet(c, "L", [Stance(-20, 2, fl, yl, [(-20, pl), (0, pl), (2, 34.0)]),
                           Stance(14, N + 10, sl_loose, ys + 12.0, [(14, -6.0), (17, 0.0)])], g, back)
        plan_feet(c, "R", [Stance(-10, 16, fr, yr, [(-10, pr), (0, pr), (3, 0.0), (10, 0.0), (16, 24.0)]),
                           Stance(26, N + 10, sr, ys, [(26, -4.0), (29, 0.0)])], g, shift)
    # the melon turns back square to you as the feet come together, then its weight drops onto its right hip
    hip = rz(Vector((-SETTLE_HIP, 0.0, 0.0)), -TRAVEL_YAW)
    body(c, 8, turn=BODY_TURN * 0.5, tilt=-2.0, lean=-4.0)
    body(c, 22, turn=-TRAVEL_YAW + 3.0, tilt=0.0, lean=-3.0, x=0.0, y=0.0)
    body(c, 30, turn=-TRAVEL_YAW, tilt=SETTLE_TILT + 1.5, lean=-3.0, x=hip.x * 1.1, y=hip.y * 1.1, i="out")
    body(c, N, turn=-TRAVEL_YAW, tilt=SETTLE_TILT, lean=-3.0, x=hip.x, y=hip.y)
    head(c, 10, down=-5.0, tilt=2.0, turn=HEAD_BACK * 0.5)
    head(c, 24, down=-3.0, tilt=0.0, turn=0.0)
    head(c, 30, down=-3.0, tilt=-SETTLE_TILT + 3.0, turn=4.0)
    head(c, N, down=-3.0, tilt=-SETTLE_TILT + 4.0, turn=4.0)
    sg = -1.0 if right else 1.0
    for f, z, t in ((4, -0.006, -2.0 * sg), (10, 0.0, 0.0), (26, -0.012, -1.5), (31, 0.002, 0.0), (N, 0.0, 0.0)):
        body(c, f, x=0.0, y=0.0, z=z, tilt=t, turn=0.0, lean=0.0, i="smooth", layer="sway")
    squash_track(c, [(0, _at(WALK_SQUASH, k), "smooth"), (5, 0.975, "smooth"), (12, 1.005, "smooth"),
                     (26, 0.965, "smooth"), (31, 1.01, "smooth"), (N, 1.0, "smooth")])
    for f, d, t in ((0, _at(WALK_NOD, k, 1), _at(WALK_NOD, k, 2)), (8, 0.0, 0.0)):
        head(c, f, down=d, tilt=t, i="smooth", layer="nod")
    nod(c, 27, amp=5.0, dur=9)
    # the arms swing to a stop; the right hand goes flat on its hip, the elbow out; the left hangs easy
    loose_arm(c, "L", 6, 10.0 * sg)
    loose_arm(c, "R", 6, -10.0 * sg)
    # (the elbow out early and the hand onto the hip over fourteen frames: never popped up in two)
    arm(c, "R", 12, raise_=16.0, fwd=-4.0, elbow=40.0, wrist=10.0)
    arm(c, "R", 19, raise_=26.0, fwd=-8.0, elbow=62.0, wrist=12.0)
    arm(c, "L", 18, raise_=4.0, fwd=-3.0, elbow=14.0, wrist=10.0)
    arm(c, "L", N, raise_=3.0, fwd=-2.0, elbow=16.0, wrist=12.0)
    hand_on_flank(c, "R", 26)
    hand_on_flank(c, "R", N)
    for side in ("L", "R"):
        fingers(c, side, 26, "relaxed")
    leaf(c, 0, lift=-6.0, swing=-4.0)
    leaf(c, 26, lift=0.0, swing=0.0)
    chill(c, 20)
    gaze(c, 20, 0.0, 0.0)
    brow_raise(c, 24, side="L", up=0.6, dur=10)
    follow(c, stem_gain=1.1, limb_gain=0.5)
    return c


def walk_turn():
    c = own_clip("walk_turn", 30, False, 1, "S F",
                 "Turns round under way with an easy pivot: up on the balls of its feet it swivels square to you "
                 "(the runtime flips its facing there, so the flip never shows), the head already round with a look "
                 "its new way over its glasses slid down its nose (the chin dipped, a brow up, held a beat), then "
                 "the near foot steps out into the stroll as the melon turns into its travel, the glasses pushed "
                 "back on with a nod, and it lands in the stroll's first frame")
    rest_face(c)
    walk_pose(c, 0, 0)
    N = 30
    flip = 5            # the facing flips 0.17 s into the runtime's 0.34 s turn; the yaw is back by 10
    # its new way from the flip on, at its stroll's pace (the clip plays at 1x)
    g = lambda f: STROLL * max(0.0, f - flip) / FPS
    fl, yl, pl = walk_feet0("L")
    fr, yr, pr = walk_feet0("R")
    sl, _ = square("L", 0.0)
    sr, _ = square("R", 0.0)

    def square_at(side, f):
        """Square to you on the screen while the runtime's yaw comes back after the flip."""
        u = _smooth((f - flip) / 5.0) if f > flip else 0.0
        return square(side, -TRAVEL_YAW * u)

    # the pivot: on the balls of its feet, swivelled square to you by the flip; held there on the screen
    # while the yaw comes back (the clip turns them back as it does), then the steps into the stroll
    for side, (fw, yw, pw), lift, land in (("R", (fr, yr, pr), 12, 21), ("L", (fl, yl, pl), 21, N)):
        keys = {}
        for f in range(0, lift + 1):
            if f <= flip:
                u = _smooth(f / float(flip))
                a, y = square(side, 0.0)
                keys[f] = (fw + (a - fw) * u, yw + (y - yw) * u, (pw if f == 0 else 0.0) * (1 - u) + 14.0 * u)
            else:
                a, y = square_at(side, f)
                keys[f] = (a - D * (g(f) - g(flip)), y, 14.0 * (1 - _smooth((f - flip) / 4.0)))
        _plan_keyed(c, side, keys, lift, land, g, fw, yw, pw, N)
    # the melon swivels square by the flip, the arms symmetric there, then turns into its new way
    body(c, flip, turn=0.0, tilt=0.0, lean=-3.0, x=0.0, y=0.0)
    head(c, flip, down=-3.0, tilt=0.0, turn=0.0)
    body(c, flip + 5, turn=-TRAVEL_YAW, tilt=0.0, lean=-3.0)
    for side in ("L", "R"):
        arm(c, side, flip, raise_=10.0, fwd=0.0, elbow=18.0, wrist=10.0)
    body(c, 20, turn=BODY_TURN - 6.0, tilt=-3.0, lean=-5.0)
    # a look its new way over its glasses (slid all the way down its nose, the chin dipped, a brow up, the eyes
    # over the frame), held a beat, then a nod pushes them back on as it strolls off
    head(c, flip + 5, down=7.0, tilt=4.0, turn=12.0, i="out")
    head(c, 20, down=6.0, tilt=3.0, turn=8.0)
    head(c, 26, down=-6.0, tilt=2.0, turn=HEAD_BACK)
    glasses(c, flip, 0.0)
    glasses(c, flip + 5, 0.85, i="out")
    glasses(c, 21, 0.85)
    glasses(c, 26, 0.0, i="in")
    brows(c, flip + 2, up=-0.15, tilt=-4.0, side="L")
    brows(c, flip + 6, up=1.0, tilt=-8.0, side="L")
    brows(c, 21, up=1.0, tilt=-8.0, side="L")
    brows(c, 27, up=-0.15, tilt=-4.0, side="L")
    lids(c, flip + 1, up=0.35, low=0.08)
    lids(c, flip + 5, up=0.2, low=0.1)
    lids(c, 21, up=0.2, low=0.1)
    lids(c, 26, up=0.35, low=0.08)
    gaze(c, flip, 0.0, 0.0)
    gaze(c, flip + 5, 0.55, 0.2)
    gaze(c, 22, 0.55, 0.2)
    loose_arm(c, "L", 18, 12.0)
    loose_arm(c, "R", 18, -12.0)
    for f in (flip,):
        body(c, f, x=0.0, y=0.0, z=0.0, tilt=0.0, turn=0.0, lean=0.0, layer="sway")
        head(c, f, down=0.0, tilt=0.0, layer="nod")
    squash_track(c, [(flip, 1.02, "smooth"), (flip + 6, 0.985, "smooth")])
    walk_pose(c, N, 0, i="ease", face=False)
    walk_face(c, N)
    follow(c, stem_gain=1.2, limb_gain=0.5)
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
        b_pitch = [(land, -13.0), (land + 3, 0.0), (land + 8, 0.0), (N, pwalk), (N + 20, pwalk)]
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


# ================================================================ the easy jog
JOG_PITCH = ((0, -6.0), (2, 0.0), (5, 30.0))
JOG_SWING = Swing(height=0.046, peak=0.38, mid_pitch=38.0, mid_at=0.32)


def jog():
    c = own_clip("jog", JOG_FRAMES, True, 1, "L S F B",
                 "In a hurry, an easy jog toward +X, still cool (two bounding steps of a third of a metre, 1 m/s at "
                 "1x): a light lope off each foot, a float between, the feet planted while they push; laid back a "
                 "little and turned into its travel, the elbows bent and the arms swinging loose against the legs, "
                 "the head riding the bounce, the leaf flapping after")
    N = JOG_FRAMES
    yl, yr = foot_yaws()
    half = JOG_SPEED / FPS * 5 / 2.0
    st_l = [Stance(0, 5, flat_at("L", half, yl, 0.85), yl, list(JOG_PITCH))]
    st_r = [Stance(10, 15, flat_at("R", half, yr, 0.85), yr, [(f + 10, v) for f, v in JOG_PITCH])]
    g = steady(JOG_SPEED)
    plan_feet(c, "L", looped(st_l, N), g, JOG_SWING)
    plan_feet(c, "R", looped(st_r, N), g, JOG_SWING)
    body(c, 0, turn=BODY_TURN, lean=-3.0, tilt=0.0, i="smooth")
    body(c, N, turn=BODY_TURN, lean=-3.0, tilt=0.0, i="smooth")
    head(c, 0, down=-5.0, tilt=1.0, turn=HEAD_BACK, i="smooth")
    head(c, N, down=-5.0, tilt=1.0, turn=HEAD_BACK, i="smooth")
    # the bounce: down through each stance, up and floating between
    for f, z, sway, tilt in ((0, 0.000, 0.006, -1.5), (2.5, -0.016, 0.012, -3.0), (5, 0.000, 0.006, -1.5),
                             (7.5, 0.020, 0.0, 0.0), (10, 0.000, -0.006, 1.5), (12.5, -0.016, -0.012, 3.0),
                             (15, 0.000, -0.006, 1.5), (17.5, 0.020, 0.0, 0.0), (20, 0.000, 0.006, -1.5)):
        p = SIDE * sway
        body(c, f, x=p.x, y=p.y, z=z, tilt=tilt, lean=0.0, turn=0.0, i="smooth", layer="sway")
    squash_track(c, [(0, 0.99, "smooth"), (2.5, 0.955, "smooth"), (5, 1.0, "smooth"), (7.5, 1.03, "smooth"),
                     (10, 0.99, "smooth"), (12.5, 0.955, "smooth"), (15, 1.0, "smooth"), (17.5, 1.03, "smooth"),
                     (20, 0.99, "smooth")])
    for f, d in ((0, 0.0), (3.5, 3.0), (8.5, -1.5), (10, 0.0), (13.5, 3.0), (18.5, -1.5), (20, 0.0)):
        head(c, f, down=d, i="smooth", layer="nod")
    # the arms bent, swinging loose against the legs a frame late
    for f, s in ((0, -14.0), (1, -20.0), (6, 0.0), (11, 20.0), (16, 0.0), (20, -14.0)):
        for side, sg in (("L", 1.0), ("R", -1.0)):
            arm(c, side, f, raise_=10.0 - 0.15 * abs(s), fwd=sg * s, elbow=62.0 + 0.4 * sg * s, wrist=10.0,
                i="smooth")
    hands(c, 0, "relaxed")
    leaf(c, 0, lift=-10.0, swing=-6.0)
    walk_face(c, 0)
    mouth(c, 0, shape=SMILE, open_=0.0, width=0.5)
    follow(c, stem_gain=1.2, limb_gain=0.5)
    return c


WALK = [walk_start, jog, walk_stop, walk_stop_right, walk_turn]
