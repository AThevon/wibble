"""Caillou's own play with its toys (docs/caillou.md, "Its play"): a river pebble it treats as a little friend
(a shy poke, a careful roll, polished in its mittens, a cuddle against its cheek) and a slate of crystal shards
it nibbles (shyly, held up to the light first, in secret). Each clip is one beat of its play file
(caillou_play.py writes `caillou.play.json` from the cues each clip carries): `c.cues` says at which frame the
toy is taken into a mitten, let go or eaten.

Its arms are short and its legs stubby: to reach a toy on the floor the heavy stone tips over onto its near
foot (the far foot lifts off as a counterweight) and stretches a mitten down. The toys lie on its left
(+X, screen right), STAND from its middle (the behaviour's approach, `stand_m`).
"""

import math

from mathutils import Vector

import caillou_spec as S
import creature_anim as CA
from caillou_clips import (BREATHE, CALM, DIM, FLASH, FLICKER, TWINKLE, arm, arm_rest, arm_to, body, cover_eyes,  # noqa: F401
                           crystal_follow, flank_root, fx, gaze, geode, leg, lids, limb_follow, mouth, osc,
                           own_clip, rattle, rest_face, stand, thud_track)

STAND = 0.40                                   # the toy's centre this far from its middle (stand_m)
PEBBLE_R = 0.056                               # the pebble as drawn (src/motion/toys.rs MARBLE_RADIUS)
PEBBLE = Vector((STAND, 0.0, PEBBLE_R))        # where it lies when it plays with it (Blender)
# the mitten on the pebble's top, a little behind it (the pebble shows in front): where it takes it, and how it carries it from then on
GRAB = PEBBLE + Vector((0.020, 0.030, 0.082))
CARRY = GRAB - PEBBLE                          # a carried pebble's centre is the mitten's minus this
BEHIND = PEBBLE + Vector((-0.068, -0.010, 0.072))   # the mitten against its inner top (a poke, a push)
# a crystal shard pinched on the inner side of the mitten, a little in front (Blender, palm to shard)
SHARD_OFF = Vector((-0.040, -0.022, 0.016))
SLATE = 0.36                                   # the slate's centre (its stand_m)
SLATE_MITT = Vector((SLATE + 0.030, -0.020, 0.075))  # down at the slate (the shard glides the last cm in)
C = Vector((0.0, 0.0, S.ZC))


def front_y(x, z):
    return S.front_point(x, z)[1]


# ================================================================ body poses
class Pose:
    """The shell's rotation (tilt, lean, turn, degrees) and its move `d` (meters, world axes)."""

    def __init__(self, tilt=0.0, lean=0.0, turn=0.0, d=(0.0, 0.0, 0.0)):
        self.tilt, self.lean, self.turn, self.d = tilt, lean, turn, Vector(d)

    def R(self):
        return CA.world_rot_matrix((self.lean, self.tilt, self.turn))

    def world(self, p):
        """A point of the shell's rest frame, where the pose puts it."""
        return C + self.d + self.R() @ (Vector(p) - C)

    def local(self, p):
        return C + self.R().transposed() @ (Vector(p) - C - self.d)


def upright(tilt=0.0, lean=0.0, turn=0.0, x=0.0, z=0.0):
    return Pose(tilt, lean, turn, (x, 0.0, z))


HIP_L = Vector(S.HIP)


def stooped(deg, turn=0.0, lean=0.0):
    """Tipped over onto its near (left) foot by `deg`: it pivots about its left hip, so the planted leg holds and
    the right side rises."""
    p = Pose(deg, lean, turn)
    p.d = HIP_L - (C + p.R() @ (HIP_L - C))
    return p


def key(c, f, pose, i="ease"):
    body(c, f, tilt=pose.tilt, lean=pose.lean, turn=pose.turn, x=pose.d.x, y=pose.d.y, z=pose.d.z, i=i)


def mitt(c, side, f, p, pose, bend=-10.0, i="ease"):
    """The `side` mitten's centre (its palm socket) at the world point `p`, the shell in `pose`."""
    q = pose.local(p)
    if side == "R":
        q.x = -q.x
    mitt_local(c, side, f, q, bend=bend, i=i)


LOW_ROOT_Z = 0.25


def _stretch(q, root):
    return ((q - root).length - (S.HAND_C - S.ARM_LEN)) / S.ARM_LEN


def mitt_local(c, side, f, q, bend=-10.0, i="ease"):
    """The mitten's centre at `q` in the shell's rest frame, authored for the left side (the right mitten's is
    mirrored). In front, the shoulder comes forward round the flank; low at its side, it slides down it."""
    q = Vector(q)
    if q.y < -0.12:
        # the shoulder low on the flank, so the arm comes up to the mitten rather than across the stone
        root = flank_root(tuple(q), q.z - 0.09)
    else:
        # the rest shoulder, unless the mitten is out of its reach and the shoulder slid down the flank reaches
        root = None
        if q.z > 0.45:
            # raised high at its side: the shoulder climbs the flank
            z = q.z - 0.10
            root = (S.side_point(z) - 0.02, -0.03, z)
        low = Vector((S.side_point(LOW_ROOT_Z) - 0.018, -0.02, LOW_ROOT_Z))
        if root is None and _stretch(q, Vector(S.ARM_ROOT)) > 1.7 and 0.7 <= _stretch(q, low) <= 1.75:
            root = tuple(low)
    arm_to(c, side, f, tuple(q), root=root, bend=bend, i=i)


def carry(c, f, q, pose, i="ease"):
    """The left mitten carrying the pebble with its centre at the world point `q`."""
    mitt(c, "L", f, Vector(q) + CARRY, pose, i=i)


def far_foot_up(c, f0, f1, f2, f3):
    """The right foot leaves the floor as the stone tips onto its left (f0 to f1), swings out as a
    counterweight, and comes back down where it was (f2 to f3)."""
    c.plant("R", f0, w=1.0, off=(0, 0, 0))
    c.plant("R", f0 + 2, w=1.0, off=(0, 0, 0.025))      # up off the floor first, then free
    c.plant("R", f0 + 5, w=0.0, off=(0, 0, 0.025))
    # pinned again while still in the air, so it sets down where it stood and never slides
    c.plant("R", f3 - 7, w=0.0, off=(0, 0, 0.035))
    c.plant("R", f3 - 3, w=1.0, off=(0, 0, 0.035))
    c.plant("R", f3, w=1.0, off=(0, 0, 0), i="in")
    leg(c, "R", f0, out=0.0, kick=0.0, foot_up=0.0)
    leg(c, "R", f1, out=16.0, kick=-14.0, foot_up=-12.0)
    leg(c, "R", f2, out=16.0, kick=-14.0, foot_up=-12.0)
    leg(c, "R", f3 - 2, out=8.0, kick=-7.0, foot_up=-6.0)
    leg(c, "R", f3, out=0.0, kick=0.0, foot_up=0.0)


def start(c):
    stand(c)
    rest_face(c)
    key(c, 0, upright())
    arm_rest(c, "L", 0)
    arm_rest(c, "R", 0)
    c.cues = []


def finish(c, f):
    """Back to rest, face and all, by `f`."""
    key(c, f, upright())
    arm_rest(c, "L", f)
    arm_rest(c, "R", f)
    gaze(c, f, 0.0, 0.0)
    lids(c, f, up=0.0, low=0.0, brow=0.0)
    lids(c, f, shape=0, i="const")
    mouth(c, f, shape=0, open_=0.0, width=0.0)
    mouth(c, f, shape=0, i="const")


def cue(c, f, **kw):
    kw["frame"] = f
    c.cues.append(kw)


# ================================================================ the pebble
def pebble_notice():
    c = own_clip("pebble_notice", 54, False, 2, "S B",
                 "A pebble rolls in: startled, its crystals prick up, mittens to its cheeks; it peeks and "
                 "sees a little stone like itself: its eyes sparkle, it blushes and gives it a tiny shy wave")
    start(c)
    key(c, 3, upright(lean=-4.0, z=0.012), i="snap")
    key(c, 9, upright(lean=-2.0))
    key(c, 22, upright(tilt=3.0, turn=6.0))
    key(c, 46, upright(tilt=4.0, turn=8.0))
    hands = Vector((0.19, front_y(0.19, 0.38) - 0.044, 0.38))
    mitt_local(c, "L", 4, hands, i="snap")
    mitt_local(c, "R", 4, hands, i="snap")
    mitt_local(c, "L", 18, hands + Vector((0.0, 0.0, -0.02)))
    mitt_local(c, "R", 18, hands + Vector((0.0, 0.0, -0.02)))
    # the right mitten stays by its cheek, the left waves low toward the pebble
    cheek = Vector((0.13, front_y(0.13, 0.36) - 0.046, 0.36))
    mitt_local(c, "R", 26, cheek)
    mitt_local(c, "R", 46, cheek)
    arm(c, "L", 26, raise_=26.0, fwd=26.0, hand=10.0)
    for k, f in enumerate(range(29, 44, 4)):
        arm(c, "L", f, raise_=30.0, fwd=26.0, hand=34.0 if k % 2 == 0 else -14.0, i="smooth")
    arm(c, "L", 45, raise_=24.0, fwd=16.0, hand=6.0)
    # it comes from either side: a look down, one way, the other, then at it as it nears (toward its left)
    gaze(c, 3, 0.0, -0.5, pupil=0.8, i="snap")
    gaze(c, 11, -0.65, -0.45, pupil=1.0, i="snap")
    gaze(c, 16, 0.65, -0.45, i="snap")
    gaze(c, 22, 0.45, -0.45, pupil=1.15)
    gaze(c, 44, 0.5, -0.4)
    lids(c, 3, up=0.0, brow=12.0)
    lids(c, 3, shape=4, i="const")
    lids(c, 12, up=0.25, brow=8.0)
    lids(c, 12, shape=0, i="const")
    lids(c, 22, up=0.0, brow=-2.0)
    lids(c, 22, shape=5, i="const")
    mouth(c, 3, shape=1, open_=0.5, i="const")
    mouth(c, 12, shape=7, open_=0.0, width=0.0, i="const")
    mouth(c, 22, shape=3, open_=0.3, width=0.35, i="const")
    fx(c, 3, light=0.7, blush=0.25, i="snap")
    fx(c, 14, light=0.25)
    fx(c, 24, light=0.5, blush=0.85)
    fx(c, 46, light=0.3, blush=0.6)
    geode(c, 3, bristle=0.5, mode=FLASH, i="snap")
    geode(c, 12, bristle=0.1, mode=CALM, i="const")
    geode(c, 22, bristle=0.25, mode=TWINKLE, i="const")
    geode(c, 46, bristle=0.0, mode=CALM, i="const")
    finish(c, 54)
    c.event("sparkle", 24)
    limb_follow(c, 0.4)
    crystal_follow(c)
    return c


def pebble_poke():
    c = own_clip("pebble_poke", 72, False, 2, "S B",
                 "A shy poke: it tips over toward the pebble, a mitten out, hesitates, a glance at you, and pokes it; "
                 "it rolls off a little; eep, it snaps upright and hides behind its mittens, peeks after it, giggles")
    start(c)
    s1, s2, s3 = stooped(8.0, turn=6.0), stooped(13.0, turn=9.0), stooped(10.0, turn=9.0)
    key(c, 4, upright())
    key(c, 12, s1, i="smooth")
    key(c, 18, s2)
    key(c, 21, s3)
    key(c, 25, s2, i="snap")
    key(c, 27, s2)
    key(c, 31, upright(lean=-5.0), i="out")
    key(c, 36, upright())
    far_foot_up(c, 4, 12, 27, 36)
    arm_rest(c, "L", 4)
    mitt(c, "L", 12, PEBBLE + Vector((-0.040, -0.020, 0.150)), s1, i="smooth")
    mitt(c, "L", 18, PEBBLE + Vector((-0.058, -0.015, 0.104)), s2)
    mitt(c, "L", 21, PEBBLE + Vector((-0.050, -0.020, 0.140)), s3)
    mitt(c, "L", 25, BEHIND, s2, i="snap")                 # poke
    mitt(c, "L", 27, BEHIND + Vector((0.030, 0.0, -0.002)), s2)
    cue(c, 25, release=(0.5, 0.0), at="pebble")
    arm_rest(c, "R", 27)
    # eep: behind its mittens, a peek after it, a giggle
    cover_eyes(c, 33, i="snap")
    cover_eyes(c, 44)
    cover_eyes(c, 49, side="L", peek=1.0)
    cover_eyes(c, 56, side="L", peek=1.0)
    cover_eyes(c, 49, side="R")
    cover_eyes(c, 56, side="R", peek=0.6)
    arm_rest(c, "L", 66)
    arm_rest(c, "R", 66)
    body(c, 0, tilt=0.0, layer="giggle")
    body(c, 52, tilt=0.0, layer="giggle")
    osc(c, "cog", "rot", 1, 2.5, 6, f0=52, f1=64, layer="giggle")
    body(c, 64, tilt=0.0, layer="giggle")
    gaze(c, 2, 0.75, -0.65)
    gaze(c, 18, 0.75, -0.7)
    gaze(c, 20, 0.1, 0.0, i="snap")                       # a glance at you
    gaze(c, 23, 0.75, -0.7, i="snap")
    gaze(c, 32, 0.0, 0.0)
    gaze(c, 48, 0.9, -0.45, i="snap")                      # where did it go
    gaze(c, 60, 0.6, -0.3)
    gaze(c, 70, 0.0, 0.0)
    lids(c, 2, up=0.15, brow=8.0)
    lids(c, 25, up=0.0, brow=14.0, i="snap")
    lids(c, 25, shape=4, i="const")
    lids(c, 33, up=1.0, brow=10.0)
    lids(c, 33, shape=2, i="const")
    lids(c, 47, up=0.0, brow=6.0)
    lids(c, 47, shape=0, i="const")
    lids(c, 53, up=0.0, brow=0.0)
    lids(c, 53, shape=1, i="const")
    mouth(c, 2, shape=7, open_=0.0, width=-0.1, i="const")
    mouth(c, 26, shape=1, open_=0.55, i="const")
    mouth(c, 34, shape=2, open_=0.1, i="const")
    mouth(c, 53, shape=3, open_=0.35, width=0.3, i="const")
    fx(c, 0, blush=0.25, light=0.12)
    fx(c, 20, blush=0.5)
    fx(c, 26, light=0.45, i="snap")
    fx(c, 40, light=0.15)
    fx(c, 56, blush=0.95, light=0.3)
    fx(c, 70, blush=0.55, light=0.15)
    geode(c, 25, bristle=0.0, mode=CALM, i="const")
    geode(c, 26, bristle=0.5, flicker=0.4, mode=FLICKER, i="snap")
    geode(c, 40, bristle=0.0, flicker=0.0, mode=CALM, i="const")
    finish(c, 72)
    c.event("tap", 25)
    limb_follow(c, 0.4)
    crystal_follow(c)
    return c


def pebble_roll():
    c = own_clip("pebble_roll", 96, False, 2, "S B",
                 "A careful roll: it tips down low behind the pebble, shuts one eye and lines it up, the tip of its "
                 "tongue out; draws its mitten back and sends it rolling away; "
                 "a mitten to its brow it watches it go, its crystals breathing light, and rocks on its feet, proud")
    start(c)
    s = stooped(14.0, turn=12.0)
    push = stooped(16.0, turn=12.0)
    key(c, 6, upright())
    key(c, 16, s)
    key(c, 37, stooped(13.0, turn=12.0))
    key(c, 41, push, i="snap")
    key(c, 46, stooped(13.0, turn=10.0))
    key(c, 56, upright(turn=8.0))
    key(c, 66, upright(turn=10.0))
    key(c, 86, upright(turn=6.0))
    far_foot_up(c, 6, 16, 46, 56)
    body(c, 0, tilt=0.0, layer="aim")
    body(c, 20, tilt=0.0, layer="aim")
    osc(c, "cog", "rot", 1, 1.6, 8, f0=20, f1=32, layer="aim")
    body(c, 34, tilt=0.0, layer="aim")
    body(c, 0, tilt=0.0, layer="sway")
    body(c, 60, tilt=0.0, layer="sway")
    osc(c, "cog", "rot", 1, 3.0, 16, f0=60, f1=84, layer="sway")
    body(c, 86, tilt=0.0, layer="sway")
    arm_rest(c, "L", 6)
    mitt(c, "L", 16, BEHIND + Vector((-0.006, 0.0, 0.006)), s)
    mitt(c, "L", 34, BEHIND + Vector((-0.006, 0.0, 0.006)), s)
    mitt(c, "L", 37, BEHIND + Vector((-0.040, -0.002, 0.016)), stooped(13.0, turn=12.0))
    mitt(c, "L", 41, BEHIND, push, i="snap")              # the push
    mitt(c, "L", 46, PEBBLE + Vector((0.000, -0.012, 0.080)), stooped(13.0, turn=10.0))
    cue(c, 41, release=(0.9, 0.0), at="pebble")
    # a mitten to its brow like a visor, watching it go
    visor = Vector((0.17, front_y(0.17, 0.53) - 0.040, 0.53))
    mitt_local(c, "L", 56, visor, bend=-35.0)
    mitt_local(c, "L", 82, visor, bend=-35.0)
    arm_rest(c, "R", 6)
    arm_rest(c, "R", 44)
    arm(c, "R", 58, raise_=-8.0, fwd=10.0, hand=-20.0)
    arm(c, "R", 82, raise_=-8.0, fwd=10.0, hand=-20.0)
    gaze(c, 3, 0.7, -0.7)
    gaze(c, 41, 0.8, -0.6)
    gaze(c, 50, 0.95, -0.4)
    gaze(c, 64, 1.0, -0.25)
    gaze(c, 84, 0.8, -0.2)
    lids(c, 3, up=0.2, brow=-8.0)
    lids(c, 18, up=0.4, side="L", brow=-12.0)            # aiming: one eye shut
    lids(c, 18, up=1.0, side="R", brow=-12.0)
    lids(c, 18, shape=2, side="R", i="const")
    lids(c, 41, up=0.0, brow=4.0, i="snap")
    lids(c, 41, shape=0, i="const")
    lids(c, 52, shape=5, i="const")
    lids(c, 76, up=0.0, brow=0.0)
    lids(c, 76, shape=1, i="const")
    mouth(c, 16, shape=7, open_=0.0, width=-0.35, i="const")
    mouth(c, 41, shape=1, open_=0.3, i="const")
    mouth(c, 52, shape=3, open_=0.25, width=0.3, i="const")
    mouth(c, 76, shape=0, open_=0.0, width=0.5, i="const")
    fx(c, 0, blush=0.25, light=0.12)
    fx(c, 41, light=0.3, i="snap")
    fx(c, 56, light=0.55, blush=0.55)
    fx(c, 84, light=0.4, blush=0.6)
    geode(c, 40, mode=CALM, i="const")
    geode(c, 41, bristle=0.3, mode=FLASH, i="snap")
    geode(c, 50, bristle=0.15, mode=BREATHE, i="const")
    geode(c, 88, bristle=0.0, mode=CALM, i="const")
    finish(c, 96)
    c.event("tap", 41)
    limb_follow(c, 0.4)
    crystal_follow(c)
    return c


def _pick_up(c, f0, f_grab, i_s=None):
    """Tips down onto it (f0 to f_grab), the left mitten on top of it; it is taken at f_grab."""
    s1, s2 = stooped(16.0, turn=8.0), stooped(26.0, turn=12.0)
    key(c, f0, upright())
    key(c, f0 + 8, s1, i="smooth")
    key(c, f_grab, s2)
    arm_rest(c, "L", f0)
    mitt(c, "L", f0 + 8, GRAB + Vector((-0.02, -0.01, 0.06)), s1, i="smooth")
    mitt(c, "L", f_grab, GRAB, s2)
    cue(c, f_grab, hold="socket_palm_L", offset="pebble")


def _lift(c, f_grab, path):
    """Up with it from the floor: `path` is [(frame, pebble centre (world), pose)]."""
    for f, q, pose in path:
        key(c, f, pose, i="smooth")
        carry(c, f, q, pose, i="smooth")


def _set_down(c, f_from, f_down):
    """From upright, it tips down again and puts the pebble back where it took it (let go at f_down)."""
    a, b = stooped(10.0, turn=6.0), stooped(26.0, turn=12.0)
    q1 = PEBBLE + Vector((-0.02, -0.08, 0.10))
    _lift(c, f_from, [(f_from + (f_down - f_from) // 3, q1, a)])
    key(c, f_down, b)
    carry(c, f_down, PEBBLE, b)
    cue(c, f_down, release=(0.0, 0.0))


def pebble_polish():
    c = own_clip("pebble_polish", 150, False, 2, "S B",
                 "Polished: it tips down over the pebble, a mitten on it, bends close and breathes on it (hah), rubs it "
                 "round and round on the floor, its tongue out; lifts it up by its face to look at it: it gleams, "
                 "its own crystals twinkle back; puts it back down, gently")
    start(c)
    _pick_up(c, 4, 20)
    far_foot_up(c, 4, 12, 86, 94)
    far_foot_up(c, 110, 118, 138, 146)
    low = stooped(28.0, turn=12.0, lean=5.0)
    # hah: bent close over it
    key(c, 26, low)
    carry(c, 26, PEBBLE + Vector((-0.004, 0.0, 0.004)), low)
    key(c, 32, low)
    carry(c, 32, PEBBLE + Vector((-0.004, 0.0, 0.004)), low)
    # round and round on the floor under its mitten, the stone swaying with it
    rub = stooped(26.0, turn=12.0)
    for k, f in enumerate(range(36, 73, 3)):
        a = k * math.pi / 2.0
        q = PEBBLE + Vector((0.026 * math.cos(a), 0.018 * math.sin(a), 0.0))
        key(c, f, rub, i="smooth")
        carry(c, f, q, rub, i="smooth")
    carry(c, 74, PEBBLE, rub)
    key(c, 74, rub)
    body(c, 0, turn=0.0, layer="rub")
    body(c, 36, turn=0.0, layer="rub")
    osc(c, "cog", "rot", 2, 3.0, 12, f0=36, f1=72, layer="rub")
    body(c, 72, turn=0.0, layer="rub")
    # held up by its face: it gleams
    up_by = Vector((0.29, -0.20, 0.42))
    p = upright(turn=6.0)
    _lift(c, 74, [(82, PEBBLE + Vector((0.0, -0.04, 0.035)), stooped(24.0, turn=11.0)),
                  (92, up_by, p)])
    key(c, 108, p)
    carry(c, 108, up_by + Vector((0.0, 0.0, 0.012)), p)
    _set_down(c, 108, 128)
    mitt(c, "L", 134, GRAB + Vector((0.0, -0.01, 0.05)), stooped(18.0, turn=10.0))
    key(c, 134, stooped(18.0, turn=10.0))
    key(c, 142, upright())
    arm_rest(c, "L", 142)
    arm_rest(c, "R", 20)
    arm(c, "R", 30, raise_=-6.0, fwd=6.0, hand=-16.0)
    arm(c, "R", 72, raise_=-6.0, fwd=6.0, hand=-16.0)
    arm_rest(c, "R", 84)
    gaze(c, 2, 0.7, -0.7)
    gaze(c, 20, 0.7, -0.8)
    gaze(c, 74, 0.7, -0.8)
    gaze(c, 92, 0.6, 0.05)
    gaze(c, 108, 0.6, 0.1)
    gaze(c, 118, 0.6, -0.6)
    gaze(c, 140, 0.4, -0.4)
    lids(c, 2, up=0.1, brow=2.0)
    lids(c, 24, up=0.6, brow=-2.0)                       # hah
    lids(c, 36, up=0.35, brow=-3.0)                      # rubbing, intent
    lids(c, 90, up=0.0, brow=0.0)
    lids(c, 92, shape=5, i="const")
    lids(c, 110, shape=0, i="const")
    lids(c, 136, shape=1, i="const")
    mouth(c, 2, shape=0, open_=0.0, width=0.2, i="const")
    mouth(c, 24, shape=1, open_=0.65, i="const")         # hah
    mouth(c, 34, shape=7, open_=0.0, width=-0.3, i="const")
    mouth(c, 92, shape=3, open_=0.4, width=0.35, i="const")
    mouth(c, 110, shape=0, open_=0.0, width=0.3, i="const")
    mouth(c, 136, shape=0, open_=0.0, width=0.5, i="const")
    fx(c, 0, blush=0.25, light=0.12)
    fx(c, 36, blush=0.4, light=0.2)
    fx(c, 92, light=0.2)
    fx(c, 95, light=0.85, blush=0.6, i="snap")
    fx(c, 110, light=0.35)
    fx(c, 144, light=0.2, blush=0.55)
    geode(c, 94, mode=CALM, i="const")
    geode(c, 95, bristle=0.35, mode=TWINKLE, i="snap")
    geode(c, 114, bristle=0.0, mode=CALM, i="const")
    finish(c, 150)
    c.event("sparkle", 95)
    limb_follow(c, 0.3)
    crystal_follow(c)
    return c


def pebble_cuddle():
    c = own_clip("pebble_cuddle", 132, False, 2, "S B",
                 "A cuddle: it takes the pebble up to its cheek, shuts its eyes and leans into it, blushing, rocking "
                 "a little, its crystals glowing soft; puts it back down and pats it twice")
    start(c)
    _pick_up(c, 4, 20)
    far_foot_up(c, 4, 12, 26, 34)
    arm_rest(c, "R", 28)
    cheek = Vector((0.215, front_y(0.215, 0.37) - 0.062, 0.37))     # in the shell's rest frame
    lean_in = upright(tilt=7.0, turn=6.0)
    _lift(c, 20, [(28, PEBBLE + Vector((0.0, -0.04, 0.035)), stooped(24.0, turn=11.0)),
                  (34, PEBBLE + Vector((-0.03, -0.10, 0.13)), stooped(10.0, turn=5.0)),
                  (40, Vector((0.33, -0.22, 0.30)), stooped(3.0, turn=4.0)),
                  (44, lean_in.world(cheek), lean_in)])
    key(c, 84, lean_in)
    carry(c, 84, lean_in.world(cheek), lean_in)
    body(c, 0, tilt=0.0, layer="sway")
    body(c, 48, tilt=0.0, layer="sway")
    osc(c, "cog", "rot", 1, 3.5, 22, f0=48, f1=81, layer="sway")
    body(c, 82, tilt=0.0, layer="sway")
    # the other mitten on its cheek too, bashful
    other = Vector((0.20, front_y(0.20, 0.36) - 0.044, 0.36))
    mitt_local(c, "R", 44, other)
    mitt_local(c, "R", 84, other)
    arm_rest(c, "R", 96)
    _set_down(c, 86, 106)
    far_foot_up(c, 90, 98, 120, 128)
    # pat pat
    b = stooped(14.0, turn=10.0)
    top = PEBBLE + Vector((0.0, -0.012, PEBBLE_R + 0.040))
    for f, h in ((109, 0.05), (112, 0.0), (115, 0.05), (118, 0.0), (121, 0.07)):
        mitt(c, "L", f, top + Vector((0.0, 0.0, h)), b, i="snap" if h else "in")
    key(c, 121, b)
    key(c, 128, upright())
    arm_rest(c, "L", 128)
    gaze(c, 2, 0.7, -0.7)
    gaze(c, 36, 0.5, -0.3)
    gaze(c, 44, 0.6, -0.2)
    gaze(c, 86, 0.6, -0.2)
    gaze(c, 100, 0.7, -0.75)
    gaze(c, 124, 0.5, -0.5)
    lids(c, 2, up=0.1)
    lids(c, 40, up=0.0)
    lids(c, 44, up=1.0, brow=4.0)
    lids(c, 44, shape=1, i="const")                       # ^^
    lids(c, 86, up=0.0, brow=0.0)
    lids(c, 86, shape=0, i="const")
    lids(c, 110, shape=1, i="const")
    mouth(c, 40, shape=0, open_=0.0, width=0.55, i="const")
    mouth(c, 86, shape=0, open_=0.0, width=0.3, i="const")
    mouth(c, 110, shape=3, open_=0.25, width=0.35, i="const")
    fx(c, 0, blush=0.25, light=0.12)
    fx(c, 44, blush=1.0, light=0.5, inner=0.4)
    fx(c, 84, blush=0.9, light=0.45, inner=0.35)
    fx(c, 100, blush=0.6, light=0.2, inner=0.0)
    fx(c, 126, blush=0.5, light=0.15)
    geode(c, 43, mode=CALM, i="const")
    geode(c, 44, bristle=0.15, mode=BREATHE, i="const")
    geode(c, 90, bristle=0.0, mode=CALM, i="const")
    finish(c, 132)
    c.event("pat", 112)
    c.event("pat_2", 118)
    limb_follow(c, 0.3)
    crystal_follow(c)
    return c


def pebble_bye():
    c = own_clip("pebble_bye", 66, False, 2, "S B",
                 "Enough play: a contented sigh, its crystals breathing light; a little "
                 "wave to the pebble, a blush")
    start(c)
    arm(c, "L", 8, raise_=-8.0, fwd=10.0, hand=-16.0)
    arm(c, "R", 8, raise_=-8.0, fwd=10.0, hand=-16.0)
    arm(c, "R", 50, raise_=-8.0, fwd=10.0, hand=-16.0)
    key(c, 8, upright())
    key(c, 16, upright(lean=-3.0, z=0.010))               # a big breath in
    key(c, 28, upright(lean=2.0, z=-0.004))               # and out
    key(c, 34, upright(tilt=3.0, turn=8.0))
    key(c, 54, upright(tilt=3.0, turn=8.0))
    arm(c, "L", 30, raise_=-8.0, fwd=10.0, hand=-16.0)
    arm(c, "L", 36, raise_=30.0, fwd=14.0, hand=10.0)
    for k, f in enumerate(range(39, 52, 4)):
        arm(c, "L", f, raise_=34.0, fwd=14.0, hand=30.0 if k % 2 == 0 else -12.0, i="smooth")
    gaze(c, 8, 0.3, -0.3)
    gaze(c, 34, 0.8, -0.4)
    gaze(c, 54, 0.7, -0.3)
    lids(c, 14, up=1.0)
    lids(c, 14, shape=2, i="const")
    lids(c, 28, shape=1, i="const")
    lids(c, 34, up=0.0)
    lids(c, 34, shape=0, i="const")
    mouth(c, 14, shape=1, open_=0.25, i="const")
    mouth(c, 28, shape=0, open_=0.0, width=0.5, i="const")
    fx(c, 0, blush=0.25, light=0.12)
    fx(c, 18, light=0.6, inner=0.3)
    fx(c, 40, light=0.4, blush=0.75, inner=0.15)
    fx(c, 60, light=0.15, blush=0.4, inner=0.0)
    geode(c, 14, mode=BREATHE, i="const")
    geode(c, 56, mode=CALM, i="const")
    finish(c, 66)
    limb_follow(c, 0.4)
    crystal_follow(c)
    return c


def toy_sigh():
    c = own_clip("toy_sigh", 48, False, 2, "S B",
                 "It cannot get to it: a sigh, its arms droop, a scuff of its foot, a glance down")
    start(c)
    key(c, 10, upright(lean=6.0, z=-0.008))
    key(c, 36, upright(lean=5.0, turn=-6.0, z=-0.006))
    arm(c, "L", 10, raise_=-12.0, hand=-10.0)
    arm(c, "R", 10, raise_=-12.0, hand=-10.0)
    arm(c, "L", 38, raise_=-10.0, hand=-8.0)
    arm(c, "R", 38, raise_=-10.0, hand=-8.0)
    c.plant("R", 16, w=1.0, off=(0, 0, 0))
    c.plant("R", 17, w=1.0, off=(0, 0, 0.016))
    c.plant("R", 19, w=0.0, off=(0, 0, 0.016))
    c.plant("R", 27, w=0.0, off=(0, 0, 0.03))
    c.plant("R", 30, w=1.0, off=(0, 0, 0.03))
    c.plant("R", 33, w=1.0, off=(0, 0, 0), i="in")
    leg(c, "R", 16, kick=0.0)
    leg(c, "R", 18, kick=0.0, lift=0.016)
    for f, k in ((20, 14.0), (23, -6.0), (26, 12.0), (29, -4.0), (33, 0.0)):
        leg(c, "R", f, kick=k, foot_up=0.4 * k, lift=0.0 if f == 33 else 0.016, i="smooth")
    gaze(c, 6, 0.2, -0.6)
    gaze(c, 36, -0.2, -0.7)
    lids(c, 6, up=0.45, brow=10.0)
    mouth(c, 6, shape=2, open_=0.1, i="const")
    fx(c, 0, blush=0.25, light=0.12)
    fx(c, 12, blush=0.35, light=0.05)
    geode(c, 6, bristle=-0.3, mode=DIM, i="const")
    geode(c, 44, bristle=0.0, mode=CALM, i="const")
    finish(c, 48)
    limb_follow(c, 0.4)
    return c


# ================================================================ the crystal shards
def shards_notice():
    c = own_clip("shards_notice", 54, False, 2, "S B",
                 "Crystal shards! its own crystals spring open and flash, mittens to its cheeks, eyes sparkling, a "
                 "little hop of joy; then a shy look round (for me?) and a blush")
    start(c)
    cheeks = Vector((0.19, front_y(0.19, 0.38) - 0.044, 0.38))
    mitt_local(c, "L", 6, cheeks, i="snap")
    mitt_local(c, "R", 6, cheeks, i="snap")
    mitt_local(c, "L", 40, cheeks)
    mitt_local(c, "R", 40, cheeks)
    key(c, 4, upright(lean=-4.0), i="snap")
    key(c, 12, upright())
    c.k("root", 14, loc=(0, 0, 0.0), i="out")
    c.k("root", 18, loc=(0, 0, 0.035), i="in")
    c.k("root", 22, loc=(0, 0, 0.0))
    c.k("root", 0, loc=(0, 0, 0.0))
    thud_track(c, [(0, 1.0, "ease"), (21, 1.0, "in"), (22, 0.975, "out"), (26, 1.0, "ease")])
    key(c, 30, upright(turn=-8.0))
    key(c, 36, upright(turn=8.0))
    key(c, 42, upright(turn=2.0))
    gaze(c, 3, 0.0, -0.45, pupil=1.2, i="snap")
    gaze(c, 28, -0.7, 0.0)
    gaze(c, 34, 0.7, 0.0)
    gaze(c, 40, 0.1, 0.0)
    gaze(c, 48, 0.6, -0.5, pupil=1.0)
    lids(c, 3, up=0.0, brow=4.0)
    lids(c, 3, shape=5, i="const")
    lids(c, 26, shape=0, i="const")
    lids(c, 26, up=0.1, brow=8.0)
    lids(c, 42, up=0.0, brow=0.0)
    mouth(c, 3, shape=3, open_=0.55, width=0.3, i="const")
    mouth(c, 26, shape=0, open_=0.0, width=0.35, i="const")
    fx(c, 3, light=1.0, blush=0.4, i="snap")
    fx(c, 20, light=0.5)
    fx(c, 40, light=0.35, blush=0.9)
    geode(c, 3, bristle=0.9, mode=FLASH, i="snap")
    geode(c, 14, bristle=0.3, mode=TWINKLE, i="const")
    geode(c, 46, bristle=0.0, mode=CALM, i="const")
    rattle(c, 22, 10, amp=2.5)
    finish(c, 54)
    c.event("crystal_flash", 3)
    c.event("sparkle", 4)
    c.event("dust_puff", 22)
    limb_follow(c, 0.5)
    crystal_follow(c)
    return c


SLATE_POSE = (30.0, 12.0)


def _take_shard(c, f0=4, f_grab=18):
    s1, s2 = stooped(16.0, turn=8.0), stooped(*SLATE_POSE)
    key(c, f0, upright())
    key(c, f0 + 7, s1, i="smooth")
    key(c, f_grab, s2)
    arm_rest(c, "L", f0)
    mitt(c, "L", f0 + 7, SLATE_MITT + Vector((-0.01, -0.01, 0.08)), s1, i="smooth")
    mitt(c, "L", f_grab, SLATE_MITT, s2)
    far_foot_up(c, f0, f0 + 7, f_grab + 6, f_grab + 14)


def _shard_up(c, f_grab, f_up, spin=0.0):
    """Up with the shard from the slate (taken at f_grab), upright by f_up."""
    cue(c, f_grab, hold="socket_palm_L", offset="shard", spin=spin)
    p = stooped(12.0, turn=6.0)
    f = (f_grab + f_up) // 2
    key(c, f, p, i="smooth")
    mitt(c, "L", f, Vector((0.40, -0.10, 0.21)), p, i="smooth")
    key(c, f_up, upright())


MOUTH_MITT = Vector((0.085, front_y(0.085, 0.352) - 0.044, 0.352))   # the shard at its lips (rest frame)


def shard_nibble():
    c = own_clip("shard_nibble", 102, False, 2, "S B",
                 "A shy nibble: it takes a shard, holds it to its mouth, the other mitten tucked in; three "
                 "tiny crunches, its geode lighting up from inside a little more each time; a gulp, a happy wiggle")
    start(c)
    _take_shard(c)
    _shard_up(c, 18, 32)
    mitt_local(c, "L", 32, MOUTH_MITT + Vector((0.0, -0.01, -0.02)))
    arm_rest(c, "R", 20)
    arm(c, "R", 34, raise_=-4.0, fwd=14.0, hand=-24.0)     # the other mitten tucked shyly in front
    for k, f in enumerate((40, 52, 64)):
        mitt_local(c, "L", f - 3, MOUTH_MITT + Vector((0.0, -0.012, 0.0)))
        mitt_local(c, "L", f, MOUTH_MITT, i="snap")
        key(c, f - 3, upright(lean=-1.0))
        key(c, f, upright(lean=4.0, z=-0.004), i="snap")
        key(c, f + 4, upright(lean=1.0))
        mouth(c, f - 3, shape=5, open_=0.6, i="const")
        mouth(c, f, shape=5, open_=0.0, i="const")
        fx(c, f, light=0.25 + 0.25 * k, inner=0.3 + 0.3 * k, i="snap")
    cue(c, 64, eat=True)
    mitt_local(c, "L", 68, MOUTH_MITT + Vector((0.012, -0.012, -0.03)))
    arm_rest(c, "L", 80)
    arm_rest(c, "R", 76)
    key(c, 70, upright(lean=-3.0, z=-0.006), i="snap")   # gulp
    key(c, 74, upright())
    body(c, 0, tilt=0.0, layer="wiggle")
    body(c, 76, tilt=0.0, layer="wiggle")
    osc(c, "cog", "rot", 1, 4.0, 8, f0=76, f1=92, layer="wiggle")
    body(c, 92, tilt=0.0, layer="wiggle")
    gaze(c, 2, 0.7, -0.75)
    gaze(c, 24, 0.3, -0.3)
    gaze(c, 34, 0.15, -0.45)
    gaze(c, 66, 0.0, -0.1)
    lids(c, 2, up=0.1, brow=4.0)
    lids(c, 36, up=0.1, brow=3.0)
    lids(c, 70, up=1.0, brow=0.0)
    lids(c, 70, shape=2, i="const")
    lids(c, 76, up=0.0)
    lids(c, 76, shape=1, i="const")
    mouth(c, 72, shape=1, open_=0.2, i="const")
    mouth(c, 76, shape=3, open_=0.3, width=0.35, i="const")
    fx(c, 0, blush=0.25, light=0.12)
    fx(c, 36, blush=0.6)
    fx(c, 72, light=0.9, inner=0.9, blush=0.8)
    fx(c, 96, light=0.25, inner=0.1, blush=0.5)
    geode(c, 39, mode=CALM, i="const")
    geode(c, 40, bristle=0.15, mode=TWINKLE, i="const")
    geode(c, 72, bristle=0.4, mode=BREATHE, i="const")
    geode(c, 94, bristle=0.0, mode=CALM, i="const")
    finish(c, 102)
    c.event("tap", 40)
    c.event("tap_2", 52)
    c.event("sparkle", 64)
    limb_follow(c, 0.3)
    crystal_follow(c)
    return c


def shard_light():
    c = own_clip("shard_light", 114, False, 2, "S B",
                 "Held up to the light: it takes a shard and lifts it by its face, turning it; it sparkles, and its "
                 "own crystals twinkle back; then pop, into its mouth: crunch crunch, cheeks pink, and a delighted "
                 "shiver that flashes its crystals")
    start(c)
    _take_shard(c)
    _shard_up(c, 18, 32, spin=2.5)
    up_by = Vector((0.35, -0.06, 0.52))
    p = upright(tilt=-5.0, turn=4.0)
    key(c, 38, p)
    mitt(c, "L", 38, up_by, p)
    key(c, 60, p)
    mitt(c, "L", 60, up_by + Vector((0.0, 0.0, 0.015)), p)
    key(c, 68, upright(lean=2.0))
    mitt_local(c, "L", 68, MOUTH_MITT, i="snap")
    cue(c, 68, eat=True)
    mitt_local(c, "L", 74, MOUTH_MITT + Vector((0.02, -0.015, -0.04)))
    arm_rest(c, "L", 84)
    for k, f in enumerate(range(70, 86, 4)):
        mouth(c, f, shape=5, open_=0.55 if k % 2 == 0 else 0.05, i="const")
        key(c, f + 2, upright(lean=3.0 if k % 2 == 0 else 0.0, z=-0.004 if k % 2 == 0 else 0.0), i="smooth")
    key(c, 88, upright())
    gaze(c, 2, 0.7, -0.75)
    gaze(c, 30, 0.5, 0.0)
    gaze(c, 38, 0.65, 0.35, pupil=1.15)
    gaze(c, 60, 0.6, 0.35)
    gaze(c, 66, 0.1, -0.2, pupil=1.0, i="snap")
    gaze(c, 88, 0.0, 0.0)
    lids(c, 36, up=0.0, brow=-2.0)
    lids(c, 36, shape=5, i="const")
    lids(c, 66, shape=0, i="const")
    lids(c, 70, up=0.6)
    lids(c, 90, up=0.0)
    lids(c, 90, shape=1, i="const")
    mouth(c, 36, shape=1, open_=0.45, i="const")
    mouth(c, 64, shape=3, open_=0.7, width=0.2, i="const")
    mouth(c, 90, shape=3, open_=0.35, width=0.4, i="const")
    fx(c, 0, blush=0.25, light=0.12)
    fx(c, 40, light=0.7, blush=0.4)
    fx(c, 60, light=0.6)
    fx(c, 76, blush=0.85, inner=0.6, light=0.5)
    fx(c, 90, light=1.0, inner=0.9, i="snap")
    fx(c, 108, light=0.25, inner=0.1, blush=0.5)
    geode(c, 39, mode=CALM, i="const")
    geode(c, 40, bristle=0.3, mode=TWINKLE, i="const")
    geode(c, 62, bristle=0.0, mode=CALM, i="const")
    geode(c, 89, bristle=0.0, mode=CALM, i="const")
    geode(c, 90, bristle=0.85, flicker=0.2, mode=FLASH, i="snap")
    geode(c, 100, bristle=0.0, flicker=0.0, mode=CALM, i="const")
    rattle(c, 90, 12, amp=4.0)
    finish(c, 114)
    c.event("sparkle", 44)
    c.event("crystal_flash", 90)
    c.event("sparkle_2", 90)
    limb_follow(c, 0.3)
    crystal_follow(c)
    return c


def shard_secret():
    c = own_clip("shard_secret", 108, False, 2, "S B",
                 "A secret crunch: it takes a shard, holds it to its chest and looks round, left, right; turns away, "
                 "hunched, and crunches it; its crystals light up and give it away; a glance back at you: caught! "
                 "mittens to its cheeks, a deep blush")
    start(c)
    _take_shard(c)
    _shard_up(c, 18, 32)
    chest = Vector((0.20, front_y(0.20, 0.27) - 0.046, 0.27))
    mitt_local(c, "L", 32, chest)
    mitt_local(c, "L", 48, chest)
    key(c, 36, upright(turn=-9.0))
    key(c, 41, upright(turn=-9.0))
    key(c, 44, upright(turn=8.0), i="snap")
    key(c, 49, upright(turn=8.0))
    # its back half turned to you, hunched over it
    away = upright(turn=-55.0, lean=12.0)
    key(c, 56, away)
    mitt_local(c, "L", 56, MOUTH_MITT)
    key(c, 62, away)
    key(c, 64, upright(turn=-55.0, lean=15.0, z=-0.004), i="snap")
    mitt_local(c, "L", 62, MOUTH_MITT + Vector((0.0, -0.012, 0.0)))
    mitt_local(c, "L", 64, MOUTH_MITT, i="snap")
    cue(c, 64, eat=True)
    key(c, 72, away)
    mitt_local(c, "L", 70, MOUTH_MITT + Vector((0.012, -0.012, -0.03)))
    key(c, 76, upright(turn=-18.0, lean=0.0, z=0.006), i="snap")    # caught: round to you
    cheeks = Vector((0.19, front_y(0.19, 0.38) - 0.044, 0.38))
    mitt_local(c, "L", 80, cheeks, i="snap")
    mitt_local(c, "R", 80, cheeks, i="snap")
    arm_rest(c, "R", 72)
    mitt_local(c, "L", 94, cheeks)
    mitt_local(c, "R", 94, cheeks)
    key(c, 94, upright(turn=-4.0))
    gaze(c, 2, 0.7, -0.75)
    gaze(c, 32, 0.0, -0.3)
    gaze(c, 35, -0.85, 0.0, i="snap")
    gaze(c, 43, 0.85, 0.0, i="snap")
    gaze(c, 52, -0.4, -0.4)
    gaze(c, 74, 0.55, 0.05, i="snap")                     # over its shoulder, at you
    gaze(c, 92, 0.1, -0.3)
    lids(c, 32, up=0.25, brow=-10.0)                       # sly
    lids(c, 58, up=1.0)
    lids(c, 58, shape=2, i="const")
    lids(c, 74, up=0.0, brow=14.0, i="snap")
    lids(c, 74, shape=4, i="const")
    lids(c, 86, up=0.1, brow=8.0)
    lids(c, 86, shape=0, i="const")
    mouth(c, 32, shape=0, open_=0.0, width=0.3, i="const")
    mouth(c, 58, shape=5, open_=0.6, i="const")
    mouth(c, 64, shape=5, open_=0.0, i="const")
    mouth(c, 67, shape=5, open_=0.5, i="const")
    mouth(c, 70, shape=5, open_=0.0, i="const")
    mouth(c, 74, shape=1, open_=0.45, i="const")
    mouth(c, 86, shape=2, open_=0.1, i="const")
    fx(c, 0, blush=0.25, light=0.12)
    fx(c, 64, light=0.12)
    fx(c, 66, light=1.0, inner=0.8, i="snap")              # its crystals give it away
    fx(c, 76, blush=1.0)
    fx(c, 100, light=0.2, inner=0.1, blush=0.6)
    geode(c, 65, mode=CALM, i="const")
    geode(c, 66, bristle=0.5, mode=FLASH, i="snap")
    geode(c, 76, bristle=0.2, mode=TWINKLE, i="const")
    geode(c, 98, bristle=0.0, mode=CALM, i="const")
    finish(c, 108)
    c.event("crystal_flash", 66)
    c.event("sparkle", 66)
    limb_follow(c, 0.3)
    crystal_follow(c)
    return c


def shards_glow():
    c = own_clip("shards_glow", 72, False, 2, "S B",
                 "All eaten: it pats its belly twice, its geode glowing full from inside, its crystals breathing; a "
                 "tiny hiccup of sparkles, a mitten to its mouth, a giggle")
    start(c)
    belly = Vector((0.20, front_y(0.20, 0.25) - 0.044, 0.25))
    for f, h in ((6, 0.025), (9, 0.0), (13, 0.025), (16, 0.0), (22, 0.0)):
        mitt_local(c, "L", f, belly + Vector((0.0, -h, 0.0)), i="snap" if h else "in")
        mitt_local(c, "R", f, belly + Vector((0.0, -h, 0.0)), i="snap" if h else "in")
    key(c, 9, upright(lean=-3.0))
    key(c, 22, upright(lean=-4.0))
    key(c, 38, upright(lean=-4.0))
    key(c, 40, upright(lean=2.0, z=0.012), i="snap")      # hic
    key(c, 46, upright())
    mouth_hide = Vector((0.11, front_y(0.11, 0.37) - 0.045, 0.37))
    mitt_local(c, "L", 44, mouth_hide)
    mitt_local(c, "L", 58, mouth_hide)
    arm_rest(c, "R", 34)
    body(c, 0, tilt=0.0, layer="giggle")
    body(c, 46, tilt=0.0, layer="giggle")
    osc(c, "cog", "rot", 1, 2.5, 6, f0=46, f1=58, layer="giggle")
    body(c, 58, tilt=0.0, layer="giggle")
    gaze(c, 4, 0.0, -0.6)
    gaze(c, 24, 0.0, 0.0)
    gaze(c, 42, 0.0, 0.5, i="snap")
    gaze(c, 50, 0.0, 0.0)
    lids(c, 6, up=1.0)
    lids(c, 6, shape=1, i="const")
    lids(c, 39, up=0.0)
    lids(c, 39, shape=4, i="const")
    lids(c, 46, shape=1, i="const")
    mouth(c, 6, shape=0, open_=0.0, width=0.6, i="const")
    mouth(c, 39, shape=1, open_=0.4, i="const")
    mouth(c, 46, shape=3, open_=0.3, width=0.3, i="const")
    fx(c, 0, blush=0.25, light=0.12)
    fx(c, 10, light=0.8, inner=1.0, blush=0.5)
    fx(c, 40, light=1.0, i="snap")
    fx(c, 50, light=0.6, inner=0.7, blush=0.9)
    fx(c, 68, light=0.2, inner=0.15, blush=0.5)
    geode(c, 8, bristle=0.2, mode=BREATHE, i="const")
    geode(c, 40, bristle=0.5, mode=TWINKLE, i="snap")
    geode(c, 60, bristle=0.0, mode=CALM, i="const")
    finish(c, 72)
    c.event("pat", 9)
    c.event("pat_2", 16)
    c.event("sparkle", 40)
    limb_follow(c, 0.4)
    crystal_follow(c)
    return c


TOYS = [pebble_notice, pebble_poke, pebble_roll, pebble_polish, pebble_cuddle, pebble_bye, toy_sigh,
        shards_notice, shard_nibble, shard_light, shard_secret, shards_glow]
