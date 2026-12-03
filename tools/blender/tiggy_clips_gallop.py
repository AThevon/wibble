"""Tiggy's gallop (docs/tiggy.md, "Its gallop"): upright it walks, in a hurry it drops onto all fours and bounds
like a tiger cub, and gets back up onto its hind legs when it slows down or stops.

- `gallop` (loop): a half bound, a cub's gallop (its arms are short: a full rotary gallop reads as a scramble at its
  size). The front paws land one after the other, the near one first, the body pitched over them nose down and
  bunching; the hind feet swing in under its belly and land together (the near one a frame first) as the front paws
  lift; they push, the chest comes up, and it flies stretched out long, the front paws reaching far ahead, the hind
  legs trailing. The head stays level and forward through all of it, the ears back, the tail streaming out behind
  and rising as the front goes down.
- `gallop_drop`: from standing (its walk, its rest) into the gallop's flight: a lean into the travel, its paws
  swinging back, a push off its hind feet, and it is off, stretched out, the front paws reaching (it ends in the
  gallop's frame GALLOP_FROM_DROP).
- `gallop_rise`: from the gallop to its walk, still moving: the front paws brace, the hind feet come in under it,
  the weight rocks back onto them and the chest comes up, two steps and it walks on upright, chin up (it ends in its
  walk's first frame).
- `gallop_skid`: stopped dead at a gallop: a skid on four paws in a puff of dust, the body running on over them,
  the rump sinking onto its hind feet, up onto them with a little settle and a proud chin up, turned back to you.

Everything is authored where it shows: the runtime turns the body YAW_RT into its travel, so a point of the screen's
frame (x along the travel, y into the screen, z up) is turned back by it into the clip's (`clip_pt`). The paws and
the feet on the ground are laid on the ground going by at the clip's speed in that frame (`Path`), so a planted paw
or foot holds still on the screen while the engine plays the clip at its travel's pace; the paws are aimed every
frame with the body where it is once final (its floor keeper's lift and its squash included), so they land and hold
where they are put. In the air the hind legs swing from the hip (forward kinematics: a planted leg stands upright,
a trailing one would come off the body); a hind foot comes off the ground straight up and onto it straight down, a
frame each, so whatever frames the engine plays at speed it never slides along the floor, and it is pinned exactly on
its path where planted (`pin_feet`: a leg pinned under a squashed, pitched body is sheared off its mark).
"""

import math

from mathutils import Matrix, Vector

import creature_anim as CA
import tiggy_spec as S
from tiggy_clips import (COG_Z, OPEN, arm, hands_on_hips, OPEN_SMILE, PROUD, SMILE, SWISH, TAIL_LEN, arm_rest,
                         arm_to, blink, body, ear_follow, ears, fx, gaze, head, hop, lids, mood, mouth, own_clip,
                         rest_face, shoulder, squash, tail_follow, tail_mood, tail_to, to_body, whiskers)

YAW_RT = 25.0     # the runtime's yaw into a gait's travel (src/motion/body.rs TRAVEL_YAW)
FACE = 18.0       # the clip's own turn into its travel: 43 degrees with the runtime's, three quarters on

N = 14            # one stride a loop
STRIDE = 0.42     # m a stride
V = STRIDE / N    # the ground going by, m a frame
SPEED = round(V * S.FPS, 4)

DROP_N = 14       # into the gallop's frame GALLOP_FROM_DROP
FROM_DROP = 4     # src/motion/director.rs GALLOP_FROM_DROP
RISE_N = 20
RISE_V = 0.010    # the rise's ground, m a frame (0.3 m/s at 1x: a slowing walk)
SKID_N = 40
DEBUG = bool(__import__("os").environ.get("GALLOP_DEBUG"))


# ================================================================ frames
def _rz(deg):
    return Matrix.Rotation(math.radians(deg), 3, "Z")


def clip_pt(p):
    """A point of the screen's frame (x along the travel) as the clip's (the runtime adds YAW_RT)."""
    return _rz(-YAW_RT) @ Vector(p)


def heading(turn=FACE):
    """The body's forward and its right (the near side) in the screen's frame, turned `turn` in the clip."""
    a = math.radians(turn + YAW_RT)
    return Vector((math.sin(a), -math.cos(a), 0.0)), Vector((-math.cos(a), -math.sin(a), 0.0))


FWD, RIGHT = heading()


def spot(s, r, z=0.0, turn=FACE):
    """A point `s` ahead along the body, `r` to its right (the near side), `z` up, in the screen's frame."""
    f, rt = heading(turn)
    return f * s + rt * r + Vector((0.0, 0.0, z))


def _xf(info, out, bone, f, cache):
    return CA._pose_mats(info, out, bone, f, cache) @ info.rest[bone].inverted()


FOOT_REST = {"L": Vector((S.FOOT_C[0], S.FOOT_C[1], 0.0)), "R": Vector((-S.FOOT_C[0], S.FOOT_C[1], 0.0))}
PAW_UP = 0.052    # a paw's centre over the floor when it stands on it
PAW_REST = {"L": Vector(S._arm_point(1.0, S.HAND_C)), "R": Vector(S._arm_point(-1.0, S.HAND_C))}


# ================================================================ paths on the ground and in the air
class Path:
    """Where a paw or a foot is, frame by frame, in the screen's frame: planted (sliding back with the ground at
    its plant's speed, m a frame), or through the air along a smooth curve through its waypoints, leaving and
    meeting the ground at the ground's speed."""

    def __init__(self, n, loop):
        self.n, self.loop = n, loop
        self.plants = []   # (f0, f1, point at f0, speed)
        self.waypoints = []

    def plant(self, f0, f1, at, speed=V):
        self.plants.append((f0, f1, Vector(at), speed))
        return self

    def air(self, f, p):
        self.waypoints.append((f, Vector(p)))
        return self

    def _knots(self):
        k = []
        for f0, f1, p, v in self.plants:
            m = Vector((-v, 0.0, 0.0))
            k.append((f0, p.copy(), m, True))
            k.append((f1, p - Vector((v * (f1 - f0), 0.0, 0.0)), m, True))
        for f, p in self.waypoints:
            k.append((f, p.copy(), None, False))
        k.sort(key=lambda q: q[0])
        if self.loop:
            k = [(f - self.n, p, m, g) for f, p, m, g in k] + k + [(f + self.n, p, m, g) for f, p, m, g in k]
        return k

    def planted(self, f):
        if self.loop:
            f = f % self.n
        for f0, f1, p, v in self.plants:
            for g in ((f, f + self.n) if self.loop else (f,)):
                if f0 <= g <= f1:
                    return p - Vector((v * (g - f0), 0.0, 0.0))
        return None

    def at(self, f):
        """(point, planted)."""
        q = self.planted(f)
        if q is not None:
            return q, True
        k = self._knots()
        if self.loop:
            f = f % self.n
        before = [q for q in k if q[0] < f]
        after = [q for q in k if q[0] > f]
        if not before:
            return after[0][1].copy(), False
        if not after:
            return before[-1][1].copy(), False
        ia = k.index(before[-1])
        ib = ia + 1

        def tangent(i):
            fi, pi, mi, _ = k[i]
            if mi is not None:
                return mi
            lo, hi = k[max(i - 1, 0)], k[min(i + 1, len(k) - 1)]
            if hi[0] == lo[0]:
                return Vector()
            return (hi[1] - lo[1]) / (hi[0] - lo[0])

        fa, pa, _, _ = k[ia]
        fb, pb, _, _ = k[ib]
        h = fb - fa
        t = (f - fa) / h
        ma, mb = tangent(ia) * h, tangent(ib) * h
        t2, t3 = t * t, t * t * t
        return ((2 * t3 - 3 * t2 + 1) * pa + (t3 - 2 * t2 + t) * ma + (-2 * t3 + 3 * t2) * pb + (t3 - t2) * mb), False


def plant_feet(c, paths, frames, weights):
    """The hind feet on their paths (plant offsets from the leg's rest, in the clip's frame), each frame's plant
    weight from `weights[side](f)` (1 on the ground, 0 swung from the hip)."""
    for side in ("L", "R"):
        for f in frames:
            p, _ = paths[side].at(f)
            q = clip_pt(p) - FOOT_REST[side]
            c.plant(side, f, w=weights[side](f), off=(q.x, q.y, max(0.0, p.z)), i="linear")


def leg_fk(c, side, f, kick=0.0, out=0.0, foot=0.0, i="smooth"):
    """A hind leg swung from its hip (unplanted): kick + forward under the belly, - back; the foot's toes down
    (foot +) or up."""
    sg = 1.0 if side == "L" else -1.0
    c.k("leg_" + side, f, rot=(kick, -sg * out, 0.0), loc=(0.0, 0.0, 0.0), i=i)
    c.k("foot_" + side, f, rot=(foot, 0.0, 0.0), i=i)


def ramp(points):
    """A weight over frames from (frame, value) points, eased between them."""
    pts = sorted(points)

    def w(f):
        if f <= pts[0][0]:
            return pts[0][1]
        for (fa, va), (fb, vb) in zip(pts, pts[1:]):
            if fa <= f <= fb:
                t = (f - fa) / float(fb - fa)
                return va + (vb - va) * t * t * (3.0 - 2.0 * t)
        return pts[-1][1]
    return w


def aim_paws(c, info, paths, frames, pads=None, last_i="linear", rounds=4):
    """The front paws on their paths, frame by frame, with the body where it is once final: the paw's centre
    PAW_UP over the path's point. `frames[side]` the frames to aim; `pads(f, side, planted)` the paw's (bend, curl,
    shoulder slide). The little arm under a squashed body does not land exactly where it is aimed: each round
    aims again by what it missed."""
    out = CA.evaluate(c, info)
    cogs = {f: _xf(info, out, "cog", f, {}) for side in ("L", "R") for f in frames[side]}
    miss = {}
    for _ in range(rounds):
        for side in ("L", "R"):
            fs = list(frames[side])
            sg = 1.0 if side == "L" else -1.0
            for n, f in enumerate(fs):
                p, on = paths[side].at(f)
                want = clip_pt(p) + Vector((0.0, 0.0, PAW_UP))
                q = cogs[f].inverted() @ (want + miss.get((side, f), Vector()))
                q = Vector((sg * q.x, q.y, q.z))
                bend, curl, root = pads(f, side, on) if pads else ((-15.0, -45.0, (0.06, -0.02, 0.0)) if on else
                                                                     (-30.0, 0.0, (0.06, 0.0, 0.0)))
                arm_to(c, side, f, tuple(q), root=shoulder(*root), bend=bend, curl=curl, clamp=True,
                       i=last_i if n == len(fs) - 1 else "linear")
        out = CA.evaluate(c, info)
        worst, worst_on, bad = 0.0, 0.0, []
        for side in ("L", "R"):
            for f in frames[side]:
                p, on = paths[side].at(f)
                err = clip_pt(p) + Vector((0.0, 0.0, PAW_UP)) - paw_world(info, out, side, f)
                if on or err.length < 0.03:
                    # out of the little arm's reach in the air: left as near as it goes
                    miss[(side, f)] = miss.get((side, f), Vector()) + err
                worst = max(worst, err.length)
                if on:
                    worst_on = max(worst_on, err.length)
                if err.length > 0.01:
                    bad.append("%s%d%s %.3f" % (side, f, "*" if on else "", err.length))
        if worst < 0.002:
            break
    c.paw_miss = (worst_on, worst)
    if DEBUG:
        print("AIM %s: missed by %.4f m on the floor, %.4f m at most: %s" % (c.name, worst_on, worst, " ".join(bad)))


def paw_world(info, out, side, f):
    """Where a paw's centre is (the clip's frame), from the evaluated clip."""
    import tiggy_clips_toys as TY
    return TY._xf(info, out, "hand_" + side, f, {}) @ TY.PAW_C[side]


# ================================================================ a pose of another clip
def match_pose(c, f, src, fs, skip=(), only=None):
    """Keys every channel `src` has at its frame `fs` (all its layers and springs summed) on c's main layer at
    frame f, so c passes through (or ends in) that very pose; c's other layers must be at rest there."""
    acc = CA._group_arrays(src)
    CA.apply_drags(src, acc)
    for (bone, group), arr in acc.items():
        if bone in skip or (only is not None and bone not in only):
            continue
        v = tuple(float(x) for x in arr[fs])
        if bone.startswith("@plant_"):
            side = bone[-1]
            if group == "w":
                c.plant(side, f, w=v[0])
            else:
                c.plant(side, f, off=v)
        elif group == "ctrl":
            c.ctrl(bone, f, v)
        elif bone == "root":
            c.k("root", f, loc=(0, 0, v[2]))
        else:
            c.k(bone, f, **{group: v})


# ================================================================ the tail, laid in the world
def tail_world(c, f, up, curl=10.0, wave=0.0, side=0.0, B=None, i="smooth", turn=FACE):
    """The tail streaming out behind the body (its back, in the screen's frame), leaving its root `up` degrees over
    the horizontal, each bone `curl` more (+ up), `wave` degrees of a wave down it, `side` toward the viewer; laid
    back into the body's rest frame of pose B for tail_to."""
    B = B or {}
    back = -heading(turn)[0]
    H = Vector((0.0, 0.0, COG_Z))
    R = CA.world_rot_matrix((B.get("lean", 0.0), B.get("tilt", 0.0), B.get("turn", 0.0)))
    p = R @ (Vector(S.TAIL_PTS[0]) - H) + H + Vector((B.get("x", 0.0), B.get("y", 0.0), B.get("z", 0.0)))
    toward = Vector((back.y, -back.x, 0.0))   # toward the viewer, across the back direction
    if toward.y > 0:
        toward = -toward
    pts = []
    for k in range(5):
        a = math.radians(up + curl * k + wave * (k - 1.0) * 0.5)
        s = math.radians(side)
        d = (back * math.cos(s) + toward * math.sin(s)) * math.cos(a) + Vector((0.0, 0.0, math.sin(a)))
        p = p + clip_pt(d.normalized()) * TAIL_LEN[k]
        pts.append(Vector(to_body(tuple(p), lean=B.get("lean", 0.0), tilt=B.get("tilt", 0.0),
                                  turn=B.get("turn", 0.0), x=B.get("x", 0.0), y=B.get("y", 0.0),
                                  z=B.get("z", 0.0))))
    tail_to(c, f, pts, i=i)


# ================================================================ the gallop
# the body over a stride: (frame, pitch, height, roll, stretch); its hop off the floor in the flight
BODY = [(0, 44.0, -0.034, -2.0, 0.92), (1, 36.0, -0.032, -1.0, 0.98), (2, 28.0, -0.024, 0.0, 1.06),
        (4, 32.0, 0.000, 1.0, 1.12), (6, 50.0, -0.006, 2.0, 1.05), (7, 59.0, -0.014, 3.0, 1.00),
        (9, 64.0, -0.036, 2.0, 0.90), (11, 58.0, -0.046, 0.0, 0.86), (13, 51.0, -0.040, -2.0, 0.89)]
HOP = [(1, 0.0, "linear"), (2, 0.004, "out"), (4, 0.085, "in"), (7, 0.0, "linear"),
       # bunched, it rides up over its hind feet as they swing in under it (room for its front paws under its chest)
       (8, 0.0, "linear"), (10, 0.047, "linear"), (11, 0.053, "linear"), (12, 0.030, "linear"), (13, 0.0, "linear")]
# the tail's rise off its root, each bone's curl up from there (streaming out behind and up, its tip some 60
# degrees over the horizontal, not a flag), and how far it swings toward the viewer (the body is turned 43 degrees
# into its travel: out behind toward the viewer it fits its window, straight back it would run out of it)
TAIL_UP, TAIL_CURL, TAIL_SIDE = 44.0, 6.0, 105.0
HEAD_HOLD = 0.62  # how much of the body's pitch the head takes back: the rest tips it, nose down, into its travel
# the front paws: (side, landing frame, lifting frame, lateral); their way through the air, (frame, ahead, up)
FRONT = [("R", 7, 10, 0.085), ("L", 8, 11, -0.085)]
FRONT_LAND = 0.22
FRONT_AIR = [(1, 0.24, 0.09), (3, 0.29, 0.15), (5, 0.31, 0.11)]
FRONT_PEEL = (2, 0.02, 0.09)   # two frames after it lifts, the paw peels off up and back (frames, back, up)
# the hind feet: (side, landing frame, lifting frame, lateral); swung from the hip between (frame, kick, toes)
HIND = [("R", 11, 15, 0.11), ("L", 12, 16, -0.11)]
HIND_LAND = 0.04
HIND_LIFT = 0.03   # m straight up off the ground (and down onto it) the frame after it lifts and before it lands
HIND_EASE = 4      # frames from the ground to its swing from the hip (the plant let go), and back
HIND_COME = (0.05, 0.055)  # two frames before it lands: so far behind where it lands, so high (m)
HIND_FK = [(1, -30.0, 0.0), (3, -68.0, 60.0), (5, -70.0, 62.0), (7, -25.0, 30.0), (9, 15.0, 0.0), (11, 20.0, -5.0),
           (13, 8.0, 0.0)]


BODY_AT = {b[0]: b for b in BODY}
BODY_AT[FROM_DROP] = BODY_AT.get(FROM_DROP) or (FROM_DROP, 0, 0, 0, 1.12)


def rel_squash(c, f, want, m0, m1, n):
    """The body's squash `want` at frame f as seen, its main layer easing from m0 (frame 0) to m1 (frame n), where
    a pose of another clip is matched: the squash layer keys what is left (None: at rest)."""
    t = f / float(n)
    m = m0 + (m1 - m0) * t * t * (3.0 - 2.0 * t)
    squash(c, f, 1.0 if want is None else want / m, i="smooth")


def gallop_paths(fk=None):
    """The front paws' and the hind feet's paths; `fk[side][f]` where a hind foot swung from the hip alone is (a
    path point), for the hind paths to meet it."""
    front, hind = {}, {}
    for side, f0, f1, r in FRONT:
        d = f0 - FRONT[0][1]
        p = Path(N, True).plant(f0, f1, spot(FRONT_LAND, r))
        for f, s, z in FRONT_AIR:
            p.air(f + d, spot(s, r * (1.35 if f < 3 else 1.15), z))
        k, back, up = FRONT_PEEL
        p.air((f1 + k) % N, spot(FRONT_LAND - V * (f1 - f0) - back, r * 1.15, up))
        front[side] = p
    for side, f0, f1, r in HIND:
        p = Path(N, True).plant(f0, f1, spot(HIND_LAND, r))
        # it comes off the ground straight up and sets down straight down, a frame each, still on the ground going
        # by (whatever frames the engine plays at speed, a foot near the floor never moves along it); further off
        # it is swung from the hip, its plant let go: the path meets the swing where it hands the foot over
        end = p.planted(f1)
        p.air((f1 + 1) % N, end - Vector((V, 0.0, -HIND_LIFT)))
        p.air((f0 - 1) % N, spot(HIND_LAND, r) + Vector((V, 0.0, HIND_LIFT)))
        p.air((f0 - 2) % N, spot(HIND_LAND, r) + Vector((2 * V - HIND_COME[0], 0.0, HIND_COME[1])))
        if fk is not None:
            for g in ((f1 + HIND_EASE) % N, (f0 - HIND_EASE) % N):
                p.air(g, fk[side][g])
        hind[side] = p
    return front, hind


def swung_feet(c, info):
    """Where each hind foot is, frame by frame, swung from the hip alone (no plant yet), as a path point."""
    out = CA.evaluate(c, info)
    pts = {}
    for sd in ("L", "R"):
        head = info.rest["foot_" + sd].translation
        pts[sd] = [_rz(YAW_RT) @ (CA._pose_mats(info, out, "foot_" + sd, f, {}).translation - head + FOOT_REST[sd])
                   for f in range(c.N + 1)]
    return pts


def pin_feet(c, info, frames, rounds=3):
    """The hind feet held exactly on their paths where planted (weight 1): the leg pinned under a squashed,
    pitched body is not quite where it is put (a squash under a rotation shears it), so each round puts it back
    by what it missed. `frames[side]` the frames to pin."""
    paths, weights = c.hind
    worst = 0.0
    for _ in range(rounds):
        out = CA.evaluate(c, info)
        worst = 0.0
        for sd in ("L", "R"):
            head = info.rest["foot_" + sd].translation
            track = c.tracks[("@plant_" + sd, "main", "off")]
            keys = {int(k[0]): n for n, k in enumerate(track)}
            for f in frames[sd]:
                if weights[sd](f) < 1.0 - 1e-6:
                    continue
                p, _ = paths[sd].at(f)
                want = head - FOOT_REST[sd] + clip_pt(p)
                want.z = head.z + max(0.0, p.z)
                miss = want - CA._pose_mats(info, out, "foot_" + sd, f, {}).translation
                worst = max(worst, miss.length)
                at, o, i = track[keys[f]]
                track[keys[f]] = (at, tuple(Vector(o) + miss), i)
        if worst < 2e-4:
            break
    c.foot_miss = worst
    if DEBUG:
        print("PIN %s: hind feet off their paths by %.4f m at most" % (c.name, worst))


def gallop(info):
    c = own_clip("gallop", N, True, 1, "F",
                 "In a hurry toward +X, on all fours (one stride of %.2f m a loop): a half bound, the front paws "
                 "landing one after the other, the body pitched over them and bunching, the hind feet swinging in "
                 "under its belly and landing together as the front lift, a push, the chest up and a flight "
                 "stretched out long, the front paws reaching far ahead, the hind legs trailing; the head level and "
                 "forward, ears back, the tail streaming out behind" % STRIDE)
    for f, lean, z, tilt, st in BODY:
        body(c, f, lean=lean, tilt=tilt, turn=FACE, z=z, i="smooth")
        squash(c, f, st, i="smooth")
        # the head holds level, a frame behind the body's pitch
        head(c, (f + 1) % N, down=-HEAD_HOLD * lean, i="smooth")
    for f, h, i in HOP:
        hop(c, f, h, i=i)
    for side, f0, f1, r in HIND:
        d = f0 - HIND[0][1]
        for f, kick, toes in HIND_FK:
            leg_fk(c, side, (f + d) % N, kick=kick, foot=toes)
    front, hind = gallop_paths(swung_feet(c, info))
    _weights = {}
    for side, f0, f1, r in HIND:
        d = f0 - HIND[0][1]
        # on the path from a frame before its landing (11 + d) to a frame after its push (1 + d), let go to swing
        # from the hip between, eased over HIND_EASE frames each way
        up, down = HIND[0][2] - N + 1, HIND[0][1] - 1

        def w(f, d=d, up=up, down=down):
            g = (f - d) % N
            return ramp([(up, 1.0), (up + HIND_EASE - 1, 0.0), (down - HIND_EASE + 1, 0.0), (down, 1.0)])(g) \
                if up <= g <= down else 1.0
        _weights[side] = w
    plant_feet(c, hind, range(N + 1), _weights)
    c.hind = (hind, _weights)
    for f, wave in ((0, 8.0), (3, -4.0), (6, -12.0), (9, 4.0), (11, 10.0)):
        lean = [b[1] for b in BODY if b[0] <= f][-1]
        # it rises as the front goes down and drops as the chest comes up: a counterweight
        tail_world(c, f, up=TAIL_UP + 0.35 * (lean - 50.0), curl=TAIL_CURL, wave=wave, side=TAIL_SIDE,
                   B=dict(lean=lean, turn=FACE))
    ears(c, 0, "back", k=0.85)
    whiskers(c, 0, up=-6.0, fwd=-12.0)
    lids(c, 0, up=0.05, low=0.12, shape=OPEN, brow=-8.0)
    gaze(c, 0, 0.75, -0.08)
    mouth(c, 0, shape=OPEN_SMILE, open_=0.25, width=0.4)
    fx(c, 0, blush=0.3, glint=0.0, shine=0.15)
    mood(c, 0, mode=SWISH, swish=0.0, puff_=0.0)
    tail_follow(c, 0.7)
    ear_follow(c, 0.9)
    c.paths = (front, {"L": range(N + 1), "R": range(N + 1)})
    return c


def _pads_still(f, side, on):
    """A paw braced on the floor, or on its way off it (the ways in and out)."""
    if on:
        return -12.0, -50.0, (0.06, -0.03, 0.0)
    return -28.0, -5.0, (0.06, 0.0, 0.0)


def _pads(f, side, on):
    if on:
        # the shoulder rolls forward to meet the floor ahead, back over the paw as the body passes it
        land = dict((sd, f0) for sd, f0, _, _ in FRONT)[side]
        k = (f - land) % N
        return -12.0, -50.0, (max(0.02, 0.10 - 0.025 * k), -0.03, 0.0)
    # off the floor the shoulder stays back as the paw peels off and tucks, forward as it reaches
    lift = dict((sd, f1) for sd, _, f1, _ in FRONT)[side]
    k = (f - lift) % N
    return -28.0, -5.0, (0.02 if k <= 3 else min(0.07, 0.02 + 0.02 * (k - 3)), 0.0, 0.0)


GAITS = {
    "gallop": {"frames": N, "stride_m": STRIDE, "steps_per_loop": 1, "speed_m_s": SPEED,
               "note": "in a hurry, on all fours: a half bound, one stride a loop (in place of a roll); the clip "
                       "turns the body %g degrees into its travel on top of the runtime's" % FACE},
    "gallop_drop": {"frames": DROP_N, "speed_m_s": SPEED,
                    "note": "onto all fours, played at the pace of its travel as the gallop is"},
    "gallop_rise": {"frames": RISE_N, "speed_m_s": round(RISE_V * S.FPS, 4),
                    "note": "back up onto its hind legs, played at the pace of its travel (a slowing walk at 1x)"},
}


# ================================================================ ways in and out
def _rest_feet():
    """Where its feet stand at rest, in the screen's frame (the runtime's yaw on)."""
    return {sd: _rz(YAW_RT) @ FOOT_REST[sd] for sd in ("L", "R")}


def _rest_paw(side):
    """A paw's rest place as a path point (its centre PAW_UP under it), the screen's frame, the body at rest."""
    return _rz(YAW_RT) @ (PAW_REST[side] - Vector((0.0, 0.0, PAW_UP)))


def gallop_drop(g, idle, info):
    """Standing to the gallop's frame FROM_DROP, the ground going by at its speed from the first frame."""
    c = own_clip("gallop_drop", DROP_N, False, 1, "F",
                 "Onto all fours toward +X, from standing: a dip and a lean into the travel, turning into it, its "
                 "paws swung back, a push off its hind feet, and it is off, stretched out, the front paws reaching "
                 "ahead (it ends in the gallop's frame %d, as the gallop's ground goes by)" % FROM_DROP)
    rest_face(c)
    c.k("cog", 0, scale=(1, 1, 1), loc=(0, 0, 0), layer="sq")
    E = DROP_N
    # first the turn into the travel and a look along it, then the dip over a few frames (a coil seen three
    # quarters on, never a crush face on as the runtime turns it round), the lean and the push
    body(c, 0, lean=0.0, tilt=0.0, turn=0.0, z=0.0)
    body(c, 3, lean=5.0, tilt=-1.0, turn=9.0, z=-0.010, i="smooth")
    body(c, 6, lean=16.0, tilt=-2.0, turn=13.0, z=-0.032, i="smooth")
    body(c, 8, lean=29.0, tilt=0.0, turn=FACE - 3.0, z=-0.020, i="smooth")
    body(c, 10, lean=34.0, tilt=1.0, turn=FACE, z=-0.004, i="smooth")
    for f, sq in ((0, 1.0), (3, 0.97), (6, 0.91), (8, 1.03), (10, 1.10), (E, None)):
        rel_squash(c, f, sq, 1.0, BODY_AT[FROM_DROP][4], E)
    hop(c, 0, 0.0)
    hop(c, 8, 0.0, i="out")
    head(c, 0, down=0.0, tilt=0.0, turn=0.0)
    head(c, 3, down=2.0, turn=6.0, i="smooth")
    head(c, 6, down=5.0, turn=4.0, i="smooth")
    head(c, 9, down=-0.55 * 32.0, turn=0.0, i="smooth")
    ears(c, 0, "up")
    ears(c, 2, "alert")
    ears(c, 6, "back", k=0.85)
    tail_mood(c, 0, "happy")
    # its tail starts where its rest has it (the drop comes in quick off a stand, so its feet hold)
    match_pose(c, 0, idle, 0, only=TAIL_BONES)
    tail_world(c, 4, up=TAIL_UP + 16.0, curl=10.0, wave=6.0, side=TAIL_SIDE, B=dict(lean=10.0, turn=11.0))
    tail_world(c, 8, up=TAIL_UP - 2.0, curl=TAIL_CURL, wave=-8.0, side=TAIL_SIDE, B=dict(lean=30.0, turn=FACE - 3.0))
    lids(c, 3, up=0.05, low=0.12, shape=OPEN, brow=-8.0)
    gaze(c, 2, 0.75, -0.08)
    mouth(c, 6, shape=OPEN_SMILE, open_=0.25, width=0.4)
    whiskers(c, 0, up=0.0, fwd=0.0)
    whiskers(c, 6, up=-6.0, fwd=-12.0)
    # the hind feet: planted where it stands, the ground going by, a push and they swing off from the hip
    feet = _rest_feet()
    hind = {}
    for side, f_up in (("R", 8), ("L", 9)):
        hind[side] = Path(E, False).plant(0, f_up, feet[side]).air(E, feet[side] - Vector((0.14, 0.0, -0.06)))
        leg_fk(c, side, 0, kick=0.0, foot=0.0)
        leg_fk(c, side, f_up, kick=-30.0, foot=0.0)
        leg_fk(c, side, f_up + 2, kick=-40.0, foot=40.0)
    weights = {sd: ramp([(0, 1.0), (f_up, 1.0), (f_up + 2, 0.0)]) for sd, f_up in (("R", 8), ("L", 9))}
    plant_feet(c, hind, range(E), weights)
    # it ends in the gallop's own frame: everything but its paws (aimed below, at the gallop's)
    match_pose(c, E, g, FROM_DROP, skip=ARMS)
    front = {}
    for side in ("L", "R"):
        r = 0.085 if side == "R" else -0.085
        p = Path(E, False).air(0, _rest_paw(side)).air(3, _rest_paw(side) + spot(0.02, 0.2 * r, 0.0))
        p.air(6, _rest_paw(side) + spot(0.05, 0.3 * r, -0.015))
        p.air(8, spot(0.26, r * 1.8, 0.14)).air(E, g.paths[0][side].at(FROM_DROP)[0])
        front[side] = p
    c.paths = (front, {"L": range(1, E + 1), "R": range(1, E + 1)})
    return c


def gallop_rise(g, walk, info):
    """The gallop's braced frame to the walk's first, the ground going by at RISE_V."""
    c = own_clip("gallop_rise", RISE_N, False, 1, "F",
                 "Back up onto its hind legs toward +X as the gallop slows to a walk: the front paws brace, the hind "
                 "feet come in under it, the weight rocks back onto them and the chest comes up tall, chin up, a "
                 "step and it walks on (it ends in its walk's first frame)")
    E = RISE_N
    rest_face(c)
    c.k("cog", 0, scale=(1, 1, 1), loc=(0, 0, 0), layer="sq")
    match_pose(c, 0, g, 9, skip=ARMS + ("@plant_L", "@plant_R"))
    # the chest comes up as the hind feet take the weight (frames 3 and 4), not after: played slowly (a walk's pace,
    # the slowest it is played at) it still never lingers crouched on its paws
    for f, lean, turn, z in ((2, 48.0, FACE, -0.016), (4, 26.0, FACE - 6.0, -0.010), (6, 6.0, 8.0, 0.012),
                             (10, -7.0, 0.0, 0.002), (14, -5.0, 0.0, 0.0)):
        body(c, f, lean=lean, tilt=0.0, turn=turn, z=z, i="smooth")
    for f, sq in ((0, 1.0), (2, 1.03), (4, 1.05), (6, 1.12), (10, 1.0), (14, 1.04), (E, 1.0)):
        squash(c, f, sq, i="smooth")
    hop(c, 0, 0.0)
    for f, d in ((2, -0.6 * 48.0), (4, -0.6 * 26.0), (6, -10.0), (10, -20.0), (14, -16.0)):
        head(c, f, down=d, tilt=0.0, turn=0.0, i="smooth")
    ears(c, 5, "smug")
    lids(c, 6, up=0.4, low=0.08, shape=OPEN, brow=-9.0)
    mouth(c, 6, shape=SMILE, open_=0.0, width=0.7)
    tail_world(c, 5, up=TAIL_UP + 12.0, curl=16.0, wave=6.0, side=60.0, B=dict(lean=24.0, turn=FACE - 8.0))
    tail_mood(c, 12, "proud")
    # the hind feet: in from the hip, down under it, a step each, and into the walk's stance
    w0 = {sd: Vector(CA._group_arrays(walk)[("@plant_" + sd, "off")][0]) for sd in ("L", "R")}
    end = {sd: _rz(YAW_RT) @ (FOOT_REST[sd] + w0[sd]) for sd in ("L", "R")}
    hind = {
        "R": Path(E, False).plant(3, 7, end["R"] + Vector((0.12, 0.0, 0.0)), RISE_V)
                           .plant(12, E, end["R"] + Vector((RISE_V * (E - 12), 0.0, 0.0)), RISE_V),
        "L": Path(E, False).plant(4, 10, end["L"] + Vector((0.035, 0.0, 0.0)), RISE_V).plant(E, E, end["L"], RISE_V),
    }
    hind["R"].air(10, end["R"] + Vector((0.08, 0.0, 0.05)))
    hind["L"].air(0, end["L"] + Vector((0.10, 0.0, 0.07))).air(15, end["L"] + Vector((0.0, 0.0, 0.05)))
    hind["R"].air(0, end["R"] + Vector((0.17, 0.0, 0.07)))
    weights = {"R": ramp([(0, 0.0), (3, 1.0)]), "L": ramp([(0, 0.0), (4, 1.0)])}
    for side, f_land in (("R", 3), ("L", 4)):
        leg_fk(c, side, f_land, kick=10.0, foot=0.0)
    plant_feet(c, hind, range(0, E), weights)
    for side, f_up, f_down in (("R", 7, 12), ("L", 10, 20)):
        # the toes tip down only once the foot is off the floor, flat again to land
        c.k("foot_" + side, f_up, rot=(0, 0, 0), i="smooth")
        c.k("foot_" + side, f_up + 2, rot=(12, 0, 0), i="smooth")
        c.k("foot_" + side, f_down - 2, rot=(-6, 0, 0), i="smooth")
    c.k("foot_R", 12, rot=(0, 0, 0), i="smooth")
    # the front paws braced, the ground going by, then off the floor and up to the walk's swing
    front = {}
    for side, f0, r in (("R", 3, 0.085), ("L", 4, -0.085)):
        land = g.paths[0][side].at(9)[0]
        front[side] = Path(E, False).plant(0, f0, land, RISE_V)
    for side, f0 in (("R", 3), ("L", 4)):
        arm(c, side, f0 + 3, raise_=8.0, fwd=34.0, hand=-10.0, i="smooth")
    match_pose(c, E, walk, 0)
    c.paths = (front, {"R": range(0, 4), "L": range(0, 5)})
    return c


def gallop_skid(g, idle, info):
    """The gallop's braced frame to its rest, stopped: a skid, the rump down, up, turned back to you."""
    c = own_clip("gallop_skid", SKID_N, False, 1, "F",
                 "Stopped dead at a gallop toward +X: a skid on four paws in a puff of dust, the body running on over "
                 "them, the rump sinking onto its hind feet; the weight rocks back onto them and up it comes, chest "
                 "out, turned back to you, a little settle, paws on its hips and a proud chin up (it ends at rest)")
    E = SKID_N
    rest_face(c)
    c.k("cog", 0, scale=(1, 1, 1), loc=(0, 0, 0), layer="sq")
    c.k("cog", 0, rot=(0, 0, 0), layer="you")
    match_pose(c, 0, g, 9, skip=ARMS + ("@plant_L", "@plant_R"))
    run = clip_pt(Vector((0.05, 0.0, 0.0)))
    for f, lean, turn, z, k in ((3, 66.0, FACE, -0.040, 0.8), (7, 60.0, FACE, -0.048, 1.0), (11, 46.0, FACE - 4.0, -0.045, 0.8),
                                (16, 28.0, 8.0, -0.030, 0.4), (20, 9.0, 3.0, -0.004, 0.1), (24, -6.0, 0.0, 0.012, 0.0),
                                (28, -3.0, 0.0, 0.0, 0.0), (33, -1.0, 0.0, 0.0, 0.0)):
        body(c, f, lean=lean, tilt=0.0, turn=turn, x=run.x * k, y=run.y * k, z=z, i="smooth")
    for f, sq in ((0, None), (3, 0.92), (7, 0.88), (11, 0.9), (16, 1.0), (24, 1.07), (28, 0.95), (31, 1.02),
                  (35, 0.99), (E, None)):
        rel_squash(c, f, sq, BODY_AT[9][4], 1.0, E)
    # it turns back to you as it comes up: the runtime's yaw stays on till the rest takes over
    c.k("cog", 12, rot=(0, 0, 0), layer="you")
    c.k("cog", 23, rot=(0, 0, -YAW_RT), i="smooth", layer="you")
    c.k("cog", E, rot=(0, 0, -YAW_RT), layer="you")
    hop(c, 0, 0.0)
    for f, d, tl in ((3, -0.5 * 66.0, 0.0), (7, -0.55 * 60.0, 0.0), (11, -0.55 * 46.0, 0.0), (16, -14.0, 0.0),
                     (24, -22.0, -4.0), (29, -18.0, -6.0), (35, -14.0, -5.0)):
        head(c, f, down=d, tilt=tl, turn=0.0, i="smooth")
    c.event("dust_puff", 2)
    ears(c, 4, "back", k=0.5)
    ears(c, 17, "smug")
    lids(c, 4, up=0.0, low=0.0, shape=OPEN, brow=-4.0)
    lids(c, 18, up=0.45, low=0.08, shape=OPEN, brow=-10.0)
    blink(c, 29, base=0.45, dur=7)
    mouth(c, 4, shape=OPEN_SMILE, open_=0.15, width=0.5)
    mouth(c, 17, shape=SMILE, open_=0.0, width=0.8)
    gaze(c, 12, 0.3, -0.05)
    gaze(c, 20, -0.25, 0.0)
    gaze(c, 34, 0.0, 0.0)
    fx(c, 18, blush=0.25, glint=0.5, shine=0.0)
    fx(c, 30, blush=0.2, glint=0.0, shine=0.0)
    tail_world(c, 8, up=TAIL_UP + 10.0, curl=16.0, wave=10.0, side=60.0, B=dict(lean=60.0, turn=FACE))
    tail_mood(c, 20, "proud")
    mood(c, 18, mode=PROUD, swish=0.4, puff_=0.0)
    # the paws skid on ahead, then brace; the hind feet land under it and stay
    front = {}
    for side, f_up in (("R", 13), ("L", 14)):
        land = g.paths[0][side].at(9)[0]
        slid = land + Vector((0.06, 0.0, 0.0))
        front[side] = Path(E, False).plant(0, 5, land, -0.012).plant(5, f_up, slid, 0.0)
    for side, f_up in (("R", 13), ("L", 14)):
        arm(c, side, f_up + 4, raise_=10.0, fwd=30.0, hand=-15.0, i="smooth")
    hands_on_hips(c, 27, i="smooth")
    hands_on_hips(c, 34)
    arm_rest(c, "L", E - 1)
    arm_rest(c, "R", E - 1)
    # it ends turned back to you as its rest has it: its feet where they stand at rest under it facing you (the
    # runtime's yaw goes as its rest comes in, its feet staying put)
    feet = {sd: FOOT_REST[sd].copy() for sd in ("L", "R")}
    hind = {}
    for side, f_land in (("R", 3), ("L", 4)):
        # down a touch behind where it stands, carried on forward a little by its run (the creature has stopped:
        # a planted foot never slides back), then it holds
        hind[side] = Path(E, False).air(0, feet[side] + Vector((0.12, 0.0, 0.07))) \
            .plant(f_land, 8, feet[side] - Vector((0.004 * (8 - f_land), 0.0, 0.0)), -0.004).plant(8, E, feet[side], 0.0)
        leg_fk(c, side, f_land, kick=10.0, foot=0.0)
    weights = {"R": ramp([(0, 0.0), (1, 0.0), (3, 1.0)]), "L": ramp([(0, 0.0), (2, 0.0), (4, 1.0)])}
    plant_feet(c, hind, range(0, E + 1), weights)
    match_pose(c, E, idle, 0, skip=("@plant_L", "@plant_R") + ARMS)
    for sd in ("L", "R"):
        c.k("foot_" + sd, 9, rot=(0, 0, 0))
    c.paths = (front, {"R": range(0, 14), "L": range(0, 15)})
    return c


ARMS = ("arm_L_01", "hand_L", "arm_R_01", "hand_R")
TAIL_BONES = ("tail_01", "tail_02", "tail_03", "tail_04", "tail_05")


def build(keep_on_floor, info):
    """The gallop's clips, each with its body final before its paws are aimed; the ways in and out of it end in
    (and start from) the gallop's own poses, its walk's and its rest's."""
    import tiggy_clips_core as CO
    clips = []
    g = gallop(info)
    keep_on_floor(g)
    pin_feet(g, info, {"L": range(N + 1), "R": range(N + 1)})
    aim_paws(g, info, g.paths[0], g.paths[1], pads=_pads)
    clips.append(g)
    if DEBUG:
        out = CA.evaluate(g, info)
        for f in range(N + 1):
            print("PAW f%d " % f + " ".join("%s %s want %s" % (sd, tuple(round(v, 3) for v in _rz(YAW_RT) @ paw_world(info, out, sd, f)),
                                                         tuple(round(v, 3) for v in g.paths[0][sd].at(f)[0])) for sd in ("L", "R")))
        for f in range(N + 1):
            # the hind feet in the screen's frame, the ground's travel added back: still while planted
            q = {sd: _rz(YAW_RT) @ CA._pose_mats(info, out, "foot_" + sd, f, {}).translation for sd in ("L", "R")}
            print("FOOT f%d " % f + " ".join("%s x %.4f z %.4f" % (sd, q[sd].x + V * f, q[sd].z) for sd in ("L", "R")))
            q = {sd: _rz(YAW_RT) @ paw_world(info, out, sd, f) for sd in ("L", "R")}
            print("PAWS f%d " % f + " ".join("%s x %.4f z %.4f" % (sd, q[sd].x + V * f, q[sd].z) for sd in ("L", "R")))
    walk, idle = CO.walk_waddle(), CO.idle_breathe()
    keep_on_floor(walk)
    keep_on_floor(idle)
    for c in (gallop_drop(g, idle, info), gallop_rise(g, walk, info), gallop_skid(g, idle, info)):
        keep_on_floor(c)
        aim_paws(c, info, c.paths[0], c.paths[1], pads=_pads_still, last_i="smooth")
        clips.append(c)
    return clips
