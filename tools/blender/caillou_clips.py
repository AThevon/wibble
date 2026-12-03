"""Caillou's clips, authored as sparse key poses (creature_anim conventions).

Caillou is a stone: the shell never squashes (2 to 3 percent on a hard landing at most). Its life is in
tilts and rolls about its heavy centre, in its quick little arms and legs, its face and its crystals.
Timing: the stone eases in and out and settles late (weight), the limbs snap and overshoot (light),
landings hit in 1 to 2 frames with a thud, a dust puff and a rocking settle over 15 to 25 frames.
Clips are authored for the screen-right side (creature left, +X); every channel of a one-shot clip is
keyed at frame 0 from rest.
"""

import math

from mathutils import Vector

import caillou_spec as S
import creature_anim as CA


class Clip(CA.Clip):
    spec = S
    own = False   # True for the clips only Caillou has


def own_clip(*a, **kw):
    c = Clip(*a, **kw)
    c.own = True
    return c


# ================================================================ body
def body(c, f, tilt=None, lean=None, turn=None, x=None, y=None, z=None, i="ease", layer="main"):
    """The shell about its centre. tilt + rolls the top toward screen right (clockwise), lean + toward
    the viewer, turn + turns the face toward screen right; x y z move it (meters)."""
    rot = None if tilt is None and lean is None and turn is None else (lean, tilt, turn)
    loc = None if x is None and y is None and z is None else (x, y, z)
    c.k("cog", f, rot=rot, loc=loc, i=i, layer=layer)


def hop(c, f, h, i="ease", layer="main"):
    c.k("root", f, loc=(0, 0, h), i=i, layer=layer)


def jump(c, f_off, f_top, f_land, h, layer="main"):
    """A ballistic hop of the whole creature: fast off the floor, slow at the top, fast into the landing."""
    hop(c, f_off, 0.0, i="out", layer=layer)
    hop(c, f_top, h, i="in", layer=layer)
    hop(c, f_land, 0.0, layer=layer)


def arms_up(c, f, raise_=100.0, ls=1.3, hand=-10.0, up=0.085, side="both", fwd=0.0, i="ease", layer="main"):
    """Arms up in a V: the short arms' roots climb the flanks so the mittens rise past the shoulders."""
    for s_ in (("L", "R") if side == "both" else (side,)):
        arm(c, s_, f, raise_=raise_, fwd=fwd, hand=hand, slide=(-0.012, 0.0, up), ls=ls, hls=1.0, i=i, layer=layer)


def thud(c, f, s, i="ease", layer="thud"):
    """The only squash a stone allows: s on Z, 1/sqrt(s) across, 0.97..1.03, the bottom kept down."""
    assert 0.97 - 1e-9 <= s <= 1.03 + 1e-9, "%s: a stone squashes %.3f (0.97..1.03)" % (c.name, s)
    side = 1.0 / math.sqrt(s)
    c.k("cog", f, scale=(side, side, s), loc=(0, 0, -0.27 * (1.0 - s)), i=i, layer=layer)


def thud_track(c, keys, layer="thud"):
    for f, s, i in keys:
        thud(c, f, s, i=i, layer=layer)


def osc(c, bone, group, comp, amp, period, f0=0, f1=None, phase=0.0, layer="osc", env=None, base=None):
    """Sine keyed at quarter periods, Catmull-Rom between."""
    f1 = c.N if f1 is None else f1
    q = period / 4.0
    n = int(round((f1 - f0) / q))
    for k in range(n + 1):
        f = f0 + k * q
        if f > f1 + 1e-6:
            break
        a = amp * (env(f) if env else 1.0)
        val = a * math.sin(2 * math.pi * k / 4.0 + phase)
        if base is not None:
            val += base
        if group in ("scale", "lscale"):
            val += 1.0
        vec = [None, None, None]
        vec[comp] = val
        c.k(bone, f, **{group: tuple(vec), "i": "smooth", "layer": layer})


def decay(f0, length):
    return lambda f: max(0.0, 1.0 - (f - f0) / float(length))


def rock(c, f0, amp, period, n, comp=1, layer="rock", bottom=False):
    """A stone settling on its round bottom: from rest at f0, n half swings of `amp` degrees, each 0.55 of
    the last, back to rest."""
    def key(f, v):
        val = [None, None, None]
        val[comp] = v
        c.k("cog", f, rot=tuple(val), i="ease", layer=layer)
        if bottom and comp == 1:
            c.k("cog", f, loc=(0.0045 * v, None, None), i="ease", layer=layer)
    key(f0, 0.0)
    f = f0 + period / 4.0
    a = amp
    for k in range(n):
        key(f, a if k % 2 == 0 else -a)
        f += period / 2.0
        a *= 0.55
    key(f - period / 4.0, 0.0)


# ================================================================ sitting on its bottom
_SHELL_SAMPLES = None


def _shell_samples():
    global _SHELL_SAMPLES
    if _SHELL_SAMPLES is None:
        pts = []
        for a in range(0, 360, 6):
            for b in range(96, 180, 4):
                th, ph = math.radians(a), math.radians(b)
                d = (math.sin(ph) * math.cos(th), math.sin(ph) * math.sin(th), math.cos(ph))
                p = S.shell_point(d)
                pts.append(Vector((p[0], p[1], p[2] - S.ZC)))
        _SHELL_SAMPLES = pts
    return _SHELL_SAMPLES


def sit_z(lean=0.0, tilt=0.0):
    """cog z offset that puts the shell's lowest point 3 mm over the floor, for a lean and tilt (deg)."""
    R = CA.world_rot_matrix((lean, tilt, 0.0))
    low = min((R @ p).z for p in _shell_samples())
    return (0.003 - low) - S.ZC


def sit(c, f, lean=0.0, tilt=0.0, turn=0.0, i="ease", feet=(0.03, -0.12), toes=-30.0, layer="main"):
    """Sitting on its bottom: the shell down on the floor, the little feet stuck out in front."""
    body(c, f, tilt=tilt, lean=lean, turn=turn, x=0.0045 * tilt, y=0.0, z=sit_z(lean, tilt), i=i, layer=layer)
    plant_both(c, f, w=1.0, off=(feet[0], feet[1], 0.012), i=i)
    for side in ("L", "R"):
        c.k("foot_" + side, f, rot=(toes, 0.0, 0.0), i=i, layer=layer)


# ================================================================ limbs
def _arm_rest(sg):
    return Vector(S.arm_dir(sg))


def arm(c, side, f, raise_=0.0, fwd=0.0, roll=0.0, hand=0.0, hand_fwd=0.0, slide=None, ls=None, hls=None,
        i="ease", layer="main"):
    """raise_ + lifts the mitten in the screen plane, fwd + swings it toward the viewer; slide moves the
    root over the flank (meters, authored for the left side)."""
    sg = 1.0 if side == "L" else -1.0
    kw = {}
    if slide is None and layer == "main":
        # a raised arm climbs its flank: rooted on a rounded stone, it would swing into it otherwise
        t = min(1.0, max(0.0, (raise_ - 45.0) / 65.0))
        up = 0.075 * t * t * (3.0 - 2.0 * t)
        slide = (-0.012 * up / 0.075, 0.0, up)
    if slide is not None:
        kw["loc"] = (sg * slide[0], slide[1], slide[2])
    if ls is not None:
        kw["lscale"] = (1.0, ls, 1.0)
    c.k("arm_%s_01" % side, f, rot=(roll, -sg * raise_, -sg * fwd), i=i, layer=layer, **kw)
    c.k("hand_" + side, f, rot=(0.0, -sg * hand, -sg * hand_fwd),
        lscale=None if hls is None else (1.0, hls, 1.0), i=i, layer=layer)


def arms(c, f, **kw):
    arm(c, "L", f, **kw)
    arm(c, "R", f, **kw)


def anchor(x, z, inset=0.022):
    """A root point under the shell's front surface at (x, z) (authored for the left side)."""
    p = Vector(S.front_point(x, z))
    centre = Vector((0.0, 0.0, S.ZC))
    return p + (centre - p).normalized() * inset


def front_normal(x, z):
    """The plain shell's outward normal at its front point (x, z)."""
    p = Vector(S.front_point(x, z))
    dx = Vector(S.front_point(x + 0.004, z)) - p
    dz = Vector(S.front_point(x, z + 0.004)) - p
    n = dz.cross(dx).normalized()
    return -n if n.y > 0 else n


def flank_root(target, z, out=0.016, max_ls=1.65):
    """Where a short arm's root slides to reach `target` (authored for the left side) with its upper arm
    showing: on the stone's front-side flank, just proud of the shell (a shoulder brought forward), as far
    out to the side as the arm's stretch allows, so the arm runs over the stone to the mitten instead of
    coming out of the face under it."""
    t = Vector(target)
    hand_part = S.HAND_C - S.ARM_LEN
    rest = Vector(S.ARM_ROOT)
    z = min(max(z, 0.26), 0.44)
    x = 0.29
    while x >= 0.15:
        root = Vector(S.front_point(x, z)) + front_normal(x, z) * out
        ls = ((t - root).length - hand_part) / S.ARM_LEN
        if 0.8 <= ls <= max_ls and (root - rest).length <= 0.25:
            return tuple(root)
        x -= 0.01
    # out of reach from the flank: under the shell as before
    return tuple(anchor(min(0.27, max(0.18, t.x + 0.10)), min(max(t.z - 0.02, 0.28), 0.42)))


def arm_to(c, side, f, target, root=None, bend=0.0, i="ease", layer="main", max_ls=1.8):
    """Puts the mitten's centre at `target` (world, authored for the left side): the root slides to `root`
    (a point under the shell, default its rest), the arm aims and stretches, the mitten bends `bend` deg."""
    sg = 1.0 if side == "L" else -1.0
    rest_root = Vector((S.ARM_ROOT[0], S.ARM_ROOT[1], S.ARM_ROOT[2]))
    root = rest_root if root is None else Vector(root)
    slide = root - rest_root
    if slide.length > 0.25 + 1e-9:
        ARM_WARN.append("%s f%d %s: arm root slides %.3f m" % (c.name, f, side, slide.length))
    t = Vector(target)
    d = t - root
    hand_part = S.HAND_C - S.ARM_LEN
    ls = (d.length - hand_part) / S.ARM_LEN
    if not 0.6 <= ls <= max_ls + 1e-9:
        ARM_WARN.append("%s f%d %s: arm stretch %.2f to reach %s from %s" % (
            c.name, f, side, ls, tuple(round(v, 3) for v in target), tuple(round(v, 3) for v in root)))
        ls = min(max(ls, 0.6), max_ls)
    rest = _arm_rest(1.0)
    q = rest.rotation_difference(d.normalized())
    e = q.to_euler("XYZ")
    rot = tuple(math.degrees(v) for v in e)
    rot = (rot[0], sg * rot[1], sg * rot[2])
    c.k("arm_%s_01" % side, f, rot=rot, loc=(sg * slide.x, slide.y, slide.z), lscale=(1.0, ls, 1.0), i=i,
        layer=layer)
    c.k("hand_" + side, f, rot=(0.0, -sg * bend, 0.0), lscale=(1.0, 1.0, 1.0), i=i, layer=layer)


ARM_WARN = []


def on_front(x, z, out=0.056):
    """A point `out` meters in front of the shell's front surface at (x, z)."""
    p = S.front_point(x, z)
    return (p[0], p[1] - out, p[2])


def reach(c, side, f, x, z, out=0.056, root=None, bend=-15.0, i="ease", layer="main"):
    """The mitten (authored for the left side) to the front of the stone at (x, z): its root slides round
    the flank toward it, so a short arm can reach the face or the belly."""
    target = on_front(x, z, out)
    if root is None:
        root = flank_root(target, z + 0.03)
    arm_to(c, side, f, target, root=root, bend=bend, i=i, layer=layer)


def arm_rest(c, side, f, i="ease", layer="main"):
    c.k("arm_%s_01" % side, f, rot=(0, 0, 0), loc=(0, 0, 0), lscale=(1, 1, 1), i=i, layer=layer)
    c.k("hand_" + side, f, rot=(0, 0, 0), lscale=(1, 1, 1), i=i, layer=layer)


def leg(c, side, f, out=0.0, kick=0.0, lift=0.0, foot_up=0.0, foot_roll=0.0, i="ease", layer="main"):
    """Unplanted leg: out + swings the foot outward, kick + toward the viewer, lift raises it."""
    sg = 1.0 if side == "L" else -1.0
    c.k("leg_" + side, f, rot=(-kick, -sg * out, 0.0), loc=(0, 0, lift), i=i, layer=layer)
    c.k("foot_" + side, f, rot=(-foot_up, -sg * foot_roll, 0.0), i=i, layer=layer)


def legs(c, f, **kw):
    leg(c, "L", f, **kw)
    leg(c, "R", f, **kw)


def stand(c, f=0, w=1.0):
    c.plant("L", f, w=w, off=(0, 0, 0))
    c.plant("R", f, w=w, off=(0, 0, 0))


def plant_both(c, f, w=None, off=None, i="ease"):
    for side in ("L", "R"):
        o = None
        if off is not None:
            o = (off[0] * (1 if side == "L" else -1), off[1], off[2])
        c.plant(side, f, w=w, off=o, i=i)


def tiptoe(c, f, deg, i="ease"):
    """Up on its toes: the feet tip about their toes (the heels rise), still planted."""
    lift = 0.08 * math.sin(math.radians(deg))
    for side in ("L", "R"):
        c.k("foot_" + side, f, rot=(deg, 0.0, 0.0), i=i)
    plant_both(c, f, off=(0.0, 0.0, lift), i=i)


def tuck(c, f, amount=1.0, i="ease"):
    """Limbs pulled into the shell (a roll, a dive): legs up inside, arms in against the flanks."""
    for side, sg in (("L", 1.0), ("R", -1.0)):
        c.k("leg_" + side, f, loc=(-sg * 0.02 * amount, 0.0, 0.085 * amount), rot=(0.0, 0.0, 0.0),
            scale=(1.0 - 0.45 * amount,) * 3, i=i)
        c.k("foot_" + side, f, rot=(-20.0 * amount, 0.0, 0.0), i=i)
        c.k("arm_%s_01" % side, f, loc=(-sg * 0.055 * amount, 0.0, 0.0), rot=(0.0, sg * 10.0 * amount, 0.0),
            scale=(1.0 - 0.35 * amount,) * 3, lscale=(1, 1, 1), i=i)
        c.k("hand_" + side, f, rot=(0, 0, 0), lscale=(1, 1, 1), i=i)


# ================================================================ face
def gaze(c, f, x=None, y=None, pupil=None, wet=None, i="ease"):
    if x is not None or y is not None or wet is not None:
        c.ctrl("ctrl_gaze", f, (x, y, wet), i)
    if pupil is not None:
        c.k("ctrl_gaze", f, lscale=(pupil, None, None), i=i)


def lids(c, f, up=None, low=None, shape=None, brow=None, side="both", i="ease"):
    """brow + = worried (inner corners up), brow - = determined."""
    for s in (("L", "R") if side == "both" else (side,)):
        if up is not None or low is not None or shape is not None:
            c.ctrl("ctrl_lid_" + s, f, (up, low, shape), i)
        if brow is not None:
            c.k("ctrl_lid_" + s, f, lrot=(0.0, 0.0, -brow if s == "L" else brow), i=i)


def blink(c, f, base=0.0, dur=5, side="both"):
    lids(c, f, up=base, side=side, i="in")
    lids(c, f + 2, up=1.0, side=side, i="out")
    lids(c, f + dur, up=base, side=side)


def mouth(c, f, shape=None, open_=None, width=None, i="ease"):
    c.ctrl("ctrl_mouth", f, (shape, open_, width), i)


def fx(c, f, blush=None, light=None, inner=None, i="ease"):
    """blush (cheeks), light (the crystals; >= 1 a chase over their ids), inner (the bowl's glow)."""
    c.ctrl("ctrl_fx", f, (blush, light, inner), i)


CALM, TWINKLE, FLICKER, BREATHE, FLASH, DIM = range(6)


def geode(c, f, bristle=None, flicker=None, mode=None, i="ease"):
    """ctrl_geode, and with `bristle` the crystal bones' matching pose (caillou_spec.BRISTLE / FOLD)."""
    c.ctrl("ctrl_geode", f, (bristle, flicker, mode), i)
    if bristle is not None:
        crystals(c, f, bristle, i=i)


def crystals(c, f, amount, i="ease", layer="geo"):
    for b in S.CRYSTAL_BONES:
        pose = S.BRISTLE[b] if amount >= 0 else S.FOLD[b]
        a = abs(amount)
        axis = S.CLUSTERS[b][2]
        rot = tuple(r * a for r in pose["rot"])
        ls = 1.0 + (pose["lscale"] - 1.0) * a
        loc = tuple(axis[k] * pose["loc_along_axis"] * a for k in range(3))
        c.k(b, f, rot=rot, loc=loc, lscale=(1.0, ls, 1.0), i=i, layer=layer)


def rattle(c, f0, length, amp=3.0, period=3, layer="rattle"):
    """The crystals buzz after a knock: quick small turns dying out."""
    env = decay(f0, length)
    for k, b in enumerate(S.CRYSTAL_BONES):
        c.k(b, f0, rot=(0, 0, 0), layer=layer)
        osc(c, b, "rot", 1 if k % 2 == 0 else 0, amp * (1.0 if k % 2 == 0 else 0.8), period, f0=f0,
            f1=f0 + length, phase=0.6 * k, layer=layer, env=env)
        c.k(b, f0 + length, rot=(0, 0, 0), layer=layer)


def rest_pose(c, f=0):
    """Every bone at rest on the main layer (a one-shot starts from rest; later keys at f win)."""
    for name, parent, head, tail, deform in S.BONES:
        if name == "root":
            c.k("root", f, loc=(0, 0, 0))
        elif not name.startswith("ctrl_"):
            c.k(name, f, loc=(0, 0, 0), rot=(0, 0, 0), scale=(1, 1, 1), lscale=(1, 1, 1))


def rest_face(c, f=0, i="ease", blush=0.25, light=0.12):
    if f == 0 and not c.loop:
        rest_pose(c, 0)
    lids(c, f, up=0.0, low=0.0, shape=0, brow=0.0, i=i)
    mouth(c, f, shape=0, open_=0.0, width=0.0, i=i)
    gaze(c, f, 0.0, 0.0, pupil=1.0, wet=0.0, i=i)
    fx(c, f, blush=blush, light=light, inner=0.0, i=i)
    geode(c, f, bristle=0.0, flicker=0.0, mode=CALM, i=i)


# ================================================================ gestures
EYE_TARGET = (S.EYE_X + 0.014, -0.300, S.EYE_Z - 0.006)   # a mitten's centre in front of the left eye


def cover_eyes(c, f, side="both", peek=0.0, i="ease", layer="main"):
    """Mittens over the eyes; peek 0..1 lowers one away from its eye (a peek between the mitts)."""
    for s_ in (("L", "R") if side == "both" else (side,)):
        tgt = (EYE_TARGET[0] + 0.030 * peek, EYE_TARGET[1] + 0.012 * peek, EYE_TARGET[2] - 0.072 * peek)
        # the shoulder brought forward on the flank, the arm over the cheek to the eye (never out of the face)
        arm_to(c, s_, f, tgt, root=flank_root(tgt, 0.40), bend=-8.0, i=i, layer=layer)


def _layer_osc(c, bone, comp, amp, period, f0, f1, ph, layer, base, ramp, loop, group="rot"):
    if loop:
        osc(c, bone, group, comp, amp, period, f0=0, f1=c.N, phase=ph, layer=layer, base=base)
        return
    c.k(bone, f0, **{group: (0.0, 0.0, 0.0), "layer": layer})
    osc(c, bone, group, comp, amp, period, f0=f0 + ramp, f1=f1 - ramp, phase=ph, layer=layer, base=base)
    if f1 < c.N:
        c.k(bone, f1, **{group: (0.0, 0.0, 0.0), "layer": layer})


def flail(c, f0, f1, period=6.0, amp=34.0, base=62.0, layer="flail", ramp=3, loop=False):
    """Panic: both arms windmilling up high, the mittens flapping (a layer over the main pose); the roots
    climb the flanks as the arms go up, so they swing clear of the stone."""
    for side, sg, ph in (("L", 1.0, 0.0), ("R", -1.0, math.pi)):
        _layer_osc(c, "arm_%s_01" % side, 1, -sg * amp, period, f0, f1, ph, layer, -sg * base, ramp, loop)
        _layer_osc(c, "arm_%s_01" % side, 2, 0.0011 * amp, period, f0, f1, ph, layer, 0.0011 * base, ramp, loop,
                   group="loc")
        _layer_osc(c, "hand_" + side, 1, -sg * 30.0, period / 2.0, f0, f1, ph, layer, 0.0, ramp, loop)


def paddle(c, f0, f1, period=8.0, amp=26.0, layer="paddle", ramp=2, loop=False):
    """Legs running in the air (unplanted)."""
    for side, ph in (("L", 0.0), ("R", math.pi)):
        _layer_osc(c, "leg_" + side, 0, amp, period, f0, f1, ph, layer, 0.0, ramp, loop)
        _layer_osc(c, "foot_" + side, 0, 0.8 * amp, period, f0, f1, ph - 1.0, layer, 0.0, ramp, loop)


def look(c, f, x, y, turn=None, tilt=None, i="ease", lag=4):
    """The eyes lead, the heavy stone follows `lag` frames later (turn and tilt in degrees)."""
    gaze(c, f, x, y, i="snap" if i == "ease" else i)
    if turn is not None or tilt is not None:
        body(c, f + lag, turn=turn, tilt=tilt, i=i, layer="look")


# ================================================================ secondary motion
def limb_follow(c, gain=1.0):
    """The little arms lag the heavy body: they droop as it rises, fling up as it lands, swing after a tilt."""
    up_l = [("root", "loc", 2, -520.0), ("cog", "loc", 2, -520.0)]
    up_r = [("root", "loc", 2, 520.0), ("cog", "loc", 2, 520.0)]
    c.drag("arm_L_01", "rot", 1, up_l, 5.0, 0.35, gain)
    c.drag("arm_R_01", "rot", 1, up_r, 5.0, 0.35, gain)
    c.drag("arm_L_01", "rot", 1, [("cog", "rot", 1, 1.0)], 4.5, 0.35, 0.8 * gain)
    c.drag("arm_R_01", "rot", 1, [("cog", "rot", 1, 1.0)], 4.5, 0.35, 0.8 * gain)
    c.drag("hand_L", "rot", 1, [("arm_L_01", "rot", 1, 1.0)], 6.0, 0.4, 0.5 * gain)
    c.drag("hand_R", "rot", 1, [("arm_R_01", "rot", 1, 1.0)], 6.0, 0.4, 0.5 * gain)


def crystal_follow(c, gain=1.0):
    """The crystals are stone too: only a hint of lag on big moves (they ring, they do not wobble)."""
    for b, k in (("crystal_mid", 1.0), ("crystal_L", 1.2), ("crystal_R", 1.2), ("crystal_back", 0.8)):
        c.drag(b, "rot", 1, [("cog", "rot", 1, 1.0), ("cog", "loc", 0, 120.0)], 7.0, 0.3, 0.12 * gain * k)
        c.drag(b, "rot", 0, [("cog", "rot", 0, 1.0), ("root", "loc", 2, -120.0)], 7.0, 0.3, 0.10 * gain * k)


# ================================================================ registry
# the jelly's 45 clips (src/motion/meta.rs DEFAULTS): Caillou keeps their names, frames, loops and layers so
# the behaviour's timings (antics, the ta-da) and the motion engine's table hold for it too
SHARED_FRAMES = {
    "idle_breathe": 90, "idle_lookaround": 72, "walk_waddle": 24, "roll_loop": 16, "dizzy": 45, "sleep_enter": 60,
    "sleep_loop": 120, "sleepy_yawn": 60, "pet_loop": 40, "grabbed_kick": 30, "grabbed_dangle": 60,
    "fall_tumble": 20, "land_bounce": 24, "cling_wall_loop": 60, "wall_hop_down": 24, "hang_top_loop": 60,
    "hang_snap_drop": 30, "chase_hoop_jump": 36, "eat_berry": 84, "play_marble": 120, "suds_hiccup": 48,
    "think_loop": 90, "proud_bubble": 54, "sad_droop": 45, "nudge_knock": 30, "surprised_pop": 24,
    "dance_loop": 240, "quiet_call_loop": 120, "focus_loop": 180, "recolor_wash": 48, "idle_stretch": 75,
    "idle_wave": 60, "idle_sneeze": 66, "idle_peek": 84, "idle_hop": 36, "idle_hum": 120, "idle_trip": 78,
    "idle_balance": 90, "idle_slow_blink": 54, "idle_check_time": 72, "come_back_tada": 40, "hide_burrow": 30,
    "hide_dive": 24, "peek_loop": 120, "peek_side_loop": 90,
}
# off the floor for part of the clip: feet may leave it, the shell may go under it (the runtime places it)
AIRBORNE = {"roll_loop", "grabbed_kick", "grabbed_dangle", "fall_tumble", "cling_wall_loop", "wall_hop_down",
            "hang_top_loop", "hang_snap_drop", "hide_burrow", "hide_dive", "peek_side_loop", "roll_start",
            "grabbed_panic_loop", "fall_brace"}
NO_SKATE = AIRBORNE | {"walk_waddle", "stumble_catch", "roll_stop", "idle_rock_back", "idle_roll_fun",
                       "idle_trip"}

# the events the jelly's engine knows keep their names; these are new (the runtime ignores what it does not know)
EVENTS = {
    "known": ["impact", "push_off", "land", "snap", "launch", "through_hoop", "film_formed", "branch",
              "berry_grab", "berry_toss", "berry_in_mouth", "swallow", "film_flash", "burp_bubble", "hiccup",
              "foam_drop", "bubble_grow", "proud_bubble_spawn", "drip", "knock", "film_pop", "jump", "beat",
              "wipe_start", "shake", "bat", "through_hole", "on_loop", "drop", "chase", "sneeze", "tada"],
    "new": {
        "dust_puff": "a small cloud of dust at its feet (a thud, a landing, a pat): at the ground under the cog",
        "sparkle": "a few sparkles off the crystals (socket_bubble)",
        "crystal_flash": "the crystals flash once (the shader can also read ctrl_geode.z = flash)",
        "tap": "its mitten touches the pointer (dare_touch): socket_hand_L",
        "pat": "a mitten pats the stone: a tiny dust puff at socket_hand_L or _R",
        "clunk": "a step or a rock lands heavy enough to sound",
        "sneeze_dust": "a sneeze blows a puff of dust out of its mouth (socket_mouth)",
    },
    "film_events": "the jelly's film_* events keep their frames so the engine's timing holds; Caillou has no "
                   "film: film_flash is a crystal flash, film_pop a pop of light, film_formed nothing",
}

ROLES = {}

PARTIAL = False


def build_all():
    import caillou_clips_antics as AT
    import caillou_clips_core as CO
    import caillou_clips_idle as ID
    import caillou_clips_own as OW
    import caillou_clips_play as PL
    import caillou_clips_toys as TY
    fns = CO.CORE + AT.ANTICS + OW.OWN + PL.PLAY + TY.TOYS + ID.IDLE
    clips = [fn() for fn in fns]
    names = [c.name for c in clips]
    assert len(set(names)) == len(names), "a clip name twice"
    shared = [c for c in clips if not c.own]
    if not PARTIAL:
        missing = set(SHARED_FRAMES) - {c.name for c in shared}
        assert not missing, "the jelly's clips Caillou lacks: %s" % sorted(missing)
    print("\n".join(ARM_WARN))
    assert not ARM_WARN, "arms that cannot reach:\n  " + "\n  ".join(ARM_WARN)
    for c in clips:
        lint_first_keys(c)
        if not c.own:
            assert c.name in SHARED_FRAMES, "%s is not one of the jelly's clips: mark it own" % c.name
            assert c.N == SHARED_FRAMES[c.name], (c.name, c.N)
        else:
            assert c.name not in SHARED_FRAMES, c.name
        if c.hold_last:
            last = max(k[0] for lst in c.tracks.values() for k in lst)
            assert last <= c.N - 1, "%s: hold clip keys must stop at N-1" % c.name
        ROLES[c.name] = "caillou" if c.own else "shared"
    return [c for c in clips if c.priority == 1] + [c for c in clips if c.priority == 2]


def lint_first_keys(c):
    """One-shots: a channel first keyed after frame 0 must start from rest."""
    if c.loop:
        return
    for (bone, layer, group), keys in c.tracks.items():
        for comp in range(3):
            kk = sorted((f, v[comp]) for f, v, _ in keys if v[comp] is not None)
            if kk and kk[0][0] > 0:
                assert abs(kk[0][1] - CA.GROUP_DEFAULT[group]) < 1e-6, \
                    "%s: %s %s %s[%d] first keyed at frame %g with %.3f; key frame 0 explicitly" % (
                        c.name, bone, layer, group, comp, kk[0][0], kk[0][1])
