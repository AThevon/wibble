"""Jelly clips (docs/creature.md), authored as sparse key poses.

Axes: see creature_anim. Clips are authored for the screen-right side (creature left, +X).
Timing follows docs/creature.md: reactions hit in 3 to 5 frames and settle over 15 to 25,
4 to 6 frames of anticipation before hops, crown lags 2 to 3 frames, antenna 4 to 6.
"""

import math

import creature_anim as CA
import jelly_spec


class Clip(CA.Clip):
    spec = jelly_spec


# nub gesture directions (authored for side L, world axes), found by a reach search that keeps the
# root on the flank, the tip and the middle of the nub outside the body
THINK_ARM, THINK_HAND = (-0.36, -0.85, 0.69), (-0.87, -0.38, 0.34)
KNOCK_ARM, KNOCK_HAND = (-0.33, -0.65, 0.35), (-0.68, -0.23, 0.19)
QUIET_ARM, QUIET_HAND = (-0.69, -1.45, 1.0), (-1.35, -0.53, 0.39)
PROUD_RAISE, PROUD_HAND = 15.0, -70.0   # elbows out, mittens bent down to the hips

HOLE_COUNTER = 0.35   # fraction of the squash the hole bone cancels (window stays >= 0.6, no fold)
EYE_COUNTER = 0.5     # eyes counter-scale 50%


# ================================================================ body helpers
def squash(c, f, s, i="ease", ground=True, layer="sq", puff=1.0):
    """Volume-preserving squash (s on Z, 1/sqrt(s) on X and Y) with the window rule."""
    assert 0.72 - 1e-9 <= s <= 1.35 + 1e-9, "%s: squash %.3f outside 0.72..1.35" % (c.name, s)
    side = 1.0 / math.sqrt(s)
    dz = -0.31 * (1.0 - s * puff) if ground else 0.0
    c.k("cog", f, scale=(side * puff, side * puff, s * puff), loc=(0, 0, dz), i=i, layer=layer)
    hx, hz = counter_scale(side, s, HOLE_COUNTER)
    c.k("hole", f, scale=(hx, 1.0, hz), i=i, layer=layer)
    ex, ez = counter_scale(side, s, EYE_COUNTER)
    for eye in ("eye_L", "eye_R"):
        c.k(eye, f, scale=(ex, ex, ez), i=i, layer=layer)


def counter_scale(sx, sz, k):
    """World x / z scale a child applies to cancel the fraction k of its parent's squash."""
    return sx ** (-k), sz ** (-k)


def squash_track(c, keys, ground=True, layer="sq"):
    for f, s, i in keys:
        squash(c, f, s, i=i, ground=ground, layer=layer)


def breath(c, period, amp, f0=0, f1=None, inhale=0.42, crown=0.004, layer="br", ground=True):
    """Breathing cycles: squash 1 -> 1+amp -> 1, crown rises with a 3 frame lag."""
    f1 = c.N if f1 is None else f1
    f = f0
    while f < f1 - 1e-6:
        squash(c, f, 1.0, ground=ground, layer=layer)
        squash(c, min(f + inhale * period, f1), 1.0 + amp, ground=ground, layer=layer)
        c.k("crown", min(f + 3, f1), loc=(0, 0, 0), layer=layer)
        c.k("crown", min(f + inhale * period + 3, f1), loc=(0, 0, crown), layer=layer)
        f += period
    squash(c, f1, 1.0, ground=ground, layer=layer)


def osc(c, bone, group, comp, amp, period, f0=0, f1=None, phase=0.0, layer="osc", env=None, base=None):
    """Sine oscillation keyed at quarter periods with Catmull-Rom (smooth) interpolation."""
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


def arm(c, side, f, raise_=0.0, fwd=0.0, roll=0.0, hand=0.0, hand_fwd=0.0, loc=None,
        i="ease", layer="main", hand_lscale=None, ls=None, hls=None):
    """Nub pose. raise_ + lifts the tip in the screen plane, fwd + swings it toward the viewer.

    ls / hls stretch the upper nub / mitten along themselves (gum stretch). The nubs are short and
    rooted in the rounded flank: a raise past about 70 deg lays them along the side where they vanish,
    so a big raise reads only with a stretch (1.3 to 1.6). Key ls on every key of a clip that uses it.
    """
    sg = 1.0 if side == "L" else -1.0
    kw = {}
    if loc is not None:
        kw["loc"] = (sg * loc[0], loc[1], loc[2])
    if ls is not None:
        kw["lscale"] = (1.0, ls, 1.0)
    if hls is not None and hand_lscale is None:
        hand_lscale = (1.0, hls, 1.0)
    c.k("arm_%s_01" % side, f, rot=(roll, -sg * raise_, -sg * fwd), i=i, layer=layer, **kw)
    c.k("hand_" + side, f, rot=(0.0, -sg * hand, -sg * hand_fwd), lscale=hand_lscale, i=i, layer=layer)


def arms(c, f, **kw):
    arm(c, "L", f, **kw)
    arm(c, "R", f, **kw)


def _nub_rest_dir(sg):
    from mathutils import Vector
    a = math.radians(35.0)
    return Vector((sg * math.cos(a), 0.0, -math.sin(a)))


def _check_slide(c, slide):
    # the root stays on the flank: at most 2 cm in the screen plane; up to 8 cm toward the viewer,
    # which does not move it on screen and only brings the nub out in front of the rounded side
    assert abs(slide[0]) <= 0.02 + 1e-9 and abs(slide[2]) <= 0.02 + 1e-9 and -0.08 - 1e-9 <= slide[1] <= 1e-9, \
        "%s: nub root slide %s leaves the flank" % (c.name, slide)


def arm_aim(c, side, f, direction, slide=(0.0, 0.0, 0.0), hand=0.0, i="ease", layer="main", hand_lscale=None):
    """Aim a nub along a world direction (authored for side L, mirrored for R)."""
    from mathutils import Vector
    _check_slide(c, slide)
    sg = 1.0 if side == "L" else -1.0
    d = Vector((sg * direction[0], direction[1], direction[2])).normalized()
    e = _nub_rest_dir(sg).rotation_difference(d).to_euler("XYZ")
    rot = tuple(math.degrees(v) for v in e)
    c.k("arm_%s_01" % side, f, rot=rot, loc=(sg * slide[0], slide[1], slide[2]), i=i, layer=layer)
    c.k("hand_" + side, f, rot=(0.0, -sg * hand, 0.0), lscale=hand_lscale, i=i, layer=layer)


def arm_reach(c, side, f, arm_dir, hand_dir, arm_ls=1.0, hand_ls=1.0, slide=(0.0, 0.0, 0.0), i="ease",
              layer="main"):
    """Gum-stretch reach (authored for side L, mirrored for R): the upper nub points along arm_dir and
    stretches arm_ls along itself, the mitten bends toward hand_dir and stretches hand_ls.

    The root stays on the flank (see _check_slide), so a reach toward the face reads as an arm
    crossing in front of the body, not as a blob sliding over it.
    """
    from mathutils import Vector
    _check_slide(c, slide)
    assert 1.0 <= arm_ls <= 1.8 + 1e-9, "%s: arm stretch %.2f outside 1..1.8" % (c.name, arm_ls)
    sg = 1.0 if side == "L" else -1.0
    rest = _nub_rest_dir(sg)
    qa = rest.rotation_difference(Vector((sg * arm_dir[0], arm_dir[1], arm_dir[2])).normalized())
    qh = qa.inverted() @ rest.rotation_difference(Vector((sg * hand_dir[0], hand_dir[1], hand_dir[2])).normalized())
    ra = tuple(math.degrees(v) for v in qa.to_euler("XYZ"))
    rh = tuple(math.degrees(v) for v in qh.to_euler("XYZ"))
    hl = hand_ls if isinstance(hand_ls, tuple) else (1.0, hand_ls, 1.0)
    c.k("arm_%s_01" % side, f, rot=ra, loc=(sg * slide[0], slide[1], slide[2]), lscale=(1.0, arm_ls, 1.0),
        i=i, layer=layer)
    c.k("hand_" + side, f, rot=rh, lscale=hl, i=i, layer=layer)


def leg(c, side, f, out=0.0, kick=0.0, lift=0.0, foot_up=0.0, foot_roll=0.0, i="ease", layer="main"):
    """Leg pose for unplanted feet. out + swings the foot outward, kick + toward the viewer."""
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


# ================================================================ face helpers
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
            tilt = -brow if s == "L" else brow
            c.k("ctrl_lid_" + s, f, lrot=(0.0, 0.0, tilt), i=i)


def blink(c, f, base=0.0, dur=5, side="both"):
    lids(c, f, up=base, side=side, i="in")
    lids(c, f + 2, up=1.0, side=side, i="out")
    lids(c, f + dur, up=base, side=side)


def mouth(c, f, shape=None, open_=None, width=None, i="ease"):
    c.ctrl("ctrl_mouth", f, (shape, open_, width), i)


def fx(c, f, blush=None, freckle=None, inner=None, i="ease"):
    c.ctrl("ctrl_fx", f, (blush, freckle, inner), i)


def film(c, f, cov=None, bulge=None, mode=None, i="ease"):
    c.ctrl("ctrl_film", f, (cov, bulge, mode), i)


def cheeks(c, f, s, i="ease"):
    for side in ("L", "R"):
        c.k("cheek_" + side, f, scale=(s, s, s), i=i)


# ================================================================ secondary motion
ROLL_SRC = [("cog", "rot", 1, 1.0), ("crown", "rot", 1, 1.0), ("cog", "loc", 0, 260.0)]
PITCH_SRC = [("cog", "rot", 0, 1.0), ("crown", "rot", 0, 1.0), ("root", "loc", 2, -320.0),
             ("cog", "loc", 2, -320.0), ("crown", "loc", 2, -320.0)]


def antenna_follow(c, gain=1.0, sim=0.55):
    """Antenna lag. Bending toward the viewer is invisible from the front and turns the loop edge-on,
    so the vertical lag mostly shows in the screen plane: an alternating S (ry) and a gum stretch of
    the middle of the stem (lscale y 0.9..1.1). Pitch (rx) keeps a small 0.15 gain."""
    c.drag("antenna_01", "rot", 1, ROLL_SRC, 3.0, 0.42, 0.9 * gain)
    c.drag("antenna_01", "rot", 0, PITCH_SRC, 3.0, 0.42, 0.15 * gain)
    for b, d, alt in (("antenna_02", 2, 1.0), ("antenna_03", 4, -1.0), ("antenna_04", 6, 1.0)):
        c.drag(b, "rot", 1, ROLL_SRC, 3.4, 0.38, sim * gain * 0.5, delay=d)
        c.drag(b, "rot", 0, PITCH_SRC, 3.4, 0.38, 0.15 * gain * sim, delay=d)
        c.drag(b, "rot", 1, PITCH_SRC, 3.4, 0.38, alt * sim * gain * 0.45, delay=d)
    for b, d in (("antenna_02", 2), ("antenna_03", 4)):
        c.drag(b, "lscale", 1, PITCH_SRC, 3.4, 0.38, -0.004 * gain, delay=d, clamp=(0.9, 1.1))


def crown_follow(c, gain=0.5):
    c.drag("crown", "rot", 1, [("cog", "rot", 1, 1.0), ("cog", "loc", 0, 150.0)], 3.6, 0.5, gain)
    c.drag("crown", "rot", 0, [("cog", "rot", 0, 1.0)], 3.6, 0.5, gain)
    c.drag("crown", "rot", 2, [("cog", "rot", 2, 1.0)], 3.6, 0.5, gain)
    c.drag("crown", "loc", 2, [("cog", "loc", 2, 1.0), ("root", "loc", 2, 1.0)], 4.0, 0.5, 0.6 * gain)


def nub_follow(c, gain=1.0):
    """Nubs lag vertical motion: they droop as the body rises and fling up as it lands."""
    src_l = [("root", "loc", 2, -420.0), ("cog", "loc", 2, -420.0)]
    src_r = [("root", "loc", 2, 420.0), ("cog", "loc", 2, 420.0)]
    c.drag("arm_L_01", "rot", 1, src_l, 4.0, 0.4, gain)
    c.drag("arm_R_01", "rot", 1, src_r, 4.0, 0.4, gain)
    c.drag("arm_L_01", "rot", 1, [("cog", "rot", 1, 1.0)], 4.0, 0.4, 0.6 * gain)
    c.drag("arm_R_01", "rot", 1, [("cog", "rot", 1, 1.0)], 4.0, 0.4, 0.6 * gain)


# ================================================================ shared poses
def sit_pose(c, f, tilt=0.0, i="ease", layer="main"):
    """Sitting: body settles 0.025 m, feet slide forward with toes up."""
    c.k("cog", f, loc=(0, 0, -0.025), rot=(3.0, tilt, 0.0), i=i, layer=layer)
    plant_both(c, f, w=1.0, off=(0.0, -0.045, 0.006), i=i)  # +6 mm: toes up would push the heel under
    for side in ("L", "R"):
        c.k("foot_" + side, f, rot=(-25.0, 0.0, 0.0), i=i, layer=layer)
    arms(c, f, raise_=-12.0, hand=-4.0, i=i, layer=layer)


def sleep_face(c, f, i="ease"):
    lids(c, f, up=1.0, low=0.0, shape=2, i=i)
    mouth(c, f, shape=1, open_=0.08, width=-0.2, i=i)
    film(c, f, cov=1.0, bulge=-0.4, mode=0, i=i)
    fx(c, f, freckle=0.2, i=i)


SLEEP_ANT = (("antenna_01", 5.0, 10.0), ("antenna_02", 3.0, 9.0), ("antenna_03", 2.0, 7.0))


def sleep_body(c, f, i="ease"):
    sit_pose(c, f, tilt=8.0, i=i)
    squash(c, f, 0.95, i=i, layer="sit")
    c.k("crown", f, rot=(4.0, 4.0, 0.0), i=i)
    # the stem nods sideways (a forward nod is invisible from the front)
    for b, a, r in SLEEP_ANT:
        c.k(b, f, rot=(a, r, 0.0), i=i)


def dangle_pose(c, f, i="ease"):
    """Limp keyring hang: stretched, feet and nubs hanging, antenna wilting sideways."""
    squash(c, f, 1.08, ground=False, i=i, layer="hang")
    legs(c, f, out=6.0, lift=-0.03, foot_up=-40.0, i=i)
    # as low as the nubs hang without the mittens sinking into the wide base (validation)
    arms(c, f, raise_=-20.0, hand=10.0, ls=1.25, hls=1.1, i=i)
    c.k("crown", f, rot=(0.0, 4.0, 0.0), i=i)
    for b, a in (("antenna_01", 6.0), ("antenna_02", 8.0), ("antenna_03", 6.0), ("antenna_04", 4.0)):
        c.k(b, f, rot=(2.0, a, 0.0), i=i)
    # worried, not weary: lids barely down, inner corners up
    lids(c, f, up=0.25, low=0.0, shape=0, brow=8.0, i=i)
    mouth(c, f, shape=0, open_=0.0, width=-0.5, i=i)
    gaze(c, f, 0.0, -0.25, pupil=1.0, i=i)


def cling_pose(c, f, i="ease"):
    c.k("pillar_L", f, scale=(0.85, 1.0, 1.0), i=i)
    c.k("cog", f, loc=(0.008, 0.0, 0.0), rot=(0.0, 3.0, 6.0), i=i)
    squash(c, f, 1.03, ground=False, i=i, layer="hang")
    arm(c, "L", f, raise_=55.0, hand=20.0, i=i)
    arm(c, "R", f, raise_=40.0, hand=10.0, i=i)
    leg(c, "L", f, out=30.0, lift=0.02, foot_roll=55.0, i=i)
    c.k("leg_L", f, loc=(0.03, 0.0, 0.02), i=i)
    leg(c, "R", f, out=12.0, foot_up=-10.0, i=i)
    lids(c, f, up=0.15, low=0.0, shape=0, brow=14.0, i=i)
    mouth(c, f, shape=0, open_=0.0, width=-0.5, i=i)


def hang_pose(c, f, i="ease"):
    squash(c, f, 1.04, ground=False, i=i, layer="hang")
    # nubs raised in a V toward the antenna, stretched so they clear the domed flank
    arms(c, f, raise_=95.0, hand=-15.0, ls=1.6, hls=1.2, i=i)
    c.k("crown", f, rot=(-6.0, 0.0, 0.0), i=i)
    gaze(c, f, 0.0, 0.75, i=i)
    lids(c, f, up=0.1, low=0.0, shape=0, brow=12.0, i=i)
    mouth(c, f, shape=2, open_=0.15, width=-0.1, i=i)


def fall_pose(c, f, i="ease", layer="main"):
    squash(c, f, 1.04, ground=False, i=i, layer="fall")
    legs(c, f, out=40.0, foot_up=-15.0, i=i, layer=layer)
    arms(c, f, raise_=80.0, hand=5.0, ls=1.5, hls=1.15, i=i, layer=layer)
    c.k("antenna_01", f, rot=(-3.0, 0.0, 0.0), i=i, layer=layer)
    lids(c, f, up=0.0, low=0.0, shape=4, brow=10.0, i=i)
    gaze(c, f, 0.0, 0.0, pupil=0.6, i=i)
    mouth(c, f, shape=1, open_=0.85, width=0.0, i=i)


def hiccup(c, f, size):
    squash(c, f, 1.0, layer="hic")
    squash(c, f + 1, 1.0 + 0.06 * size, i="snap", layer="hic")
    squash(c, f + 4, 1.0 - 0.03 * size, layer="hic")
    squash(c, f + 8, 1.0, layer="hic")
    c.k("cog", f, loc=(0, 0, 0), layer="hic")
    c.k("cog", f + 2, loc=(0, 0, 0.012 * size), i="out", layer="hic")
    c.k("cog", f + 6, loc=(0, 0, 0), i="in", layer="hic")
    lids(c, f + 1, shape=4)
    lids(c, f + 5, shape=0)
    mouth(c, f + 1, shape=1, open_=0.4 * size)
    mouth(c, f + 6, shape=0, open_=0.0)


# ================================================================ clips
def idle_breathe():
    c = Clip("idle_breathe", 90, True, 1, "L S B F M", "Gentle settle, crown rises 0.006 m, antenna sways")
    stand(c)
    squash_track(c, [(0, 1.0, "ease"), (38, 1.012, "ease")], layer="br")
    c.k("crown", 0, loc=(0, 0, 0.0)).k("crown", 41, loc=(0, 0, 0.006))
    c.k("belly_bar", 0, loc=(0, 0, 0.0)).k("belly_bar", 36, loc=(0, 0, -0.002))
    arm(c, "L", 0, raise_=0.0)
    arm(c, "L", 42, raise_=4.0, hand=2.0)
    arm(c, "R", 0, raise_=0.0)
    arm(c, "R", 44, raise_=4.0, hand=2.0)
    osc(c, "cog", "rot", 1, 0.6, 90, phase=0.0)
    osc(c, "crown", "rot", 1, 1.0, 90, phase=-0.5)
    osc(c, "antenna_01", "rot", 1, 2.5, 90, phase=-0.9)
    osc(c, "antenna_01", "rot", 0, 1.5, 45, phase=0.3)
    for b, ph, a in (("antenna_02", -1.2, 1.8), ("antenna_03", -1.5, 1.6), ("antenna_04", -1.8, 1.4)):
        osc(c, b, "rot", 1, a, 90, phase=ph)
    lids(c, 0, up=0.06, low=0.0, shape=0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    fx(c, 0, blush=0.25)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    return c


def idle_lookaround():
    c = Clip("idle_lookaround", 72, False, 2, "S B F", "Glances left, right, up, back, one blink")
    stand(c)
    breath(c, 72, 0.01)
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 3, -0.65, 0.05, i="snap")
    gaze(c, 18, -0.6, 0.0)
    gaze(c, 22, 0.65, 0.05, i="snap")
    gaze(c, 36, 0.6, 0.0)
    gaze(c, 40, 0.1, 0.6, i="snap")
    gaze(c, 54, 0.1, 0.6)
    gaze(c, 60, 0.0, 0.0)
    c.k("crown", 0, rot=(0, 0, 0))
    c.k("crown", 5, rot=(0, -3, -10), i="snap")
    c.k("crown", 18, rot=(0, -3, -9))
    c.k("crown", 25, rot=(0, 3, 10), i="snap")
    c.k("crown", 37, rot=(0, 3, 9))
    c.k("crown", 43, rot=(-6, 0, 2), i="snap")
    c.k("crown", 56, rot=(-6, 0, 2))
    c.k("crown", 63, rot=(0, 0, 0))
    c.k("cog", 0, rot=(0, 0, 0))
    c.k("cog", 8, rot=(0, -1, -4))
    c.k("cog", 20, rot=(0, -1, -3.5))
    c.k("cog", 28, rot=(0, 1, 4))
    c.k("cog", 39, rot=(0, 1, 3.5))
    c.k("cog", 46, rot=(-1.5, 0, 0))
    c.k("cog", 58, rot=(-1.5, 0, 0))
    c.k("cog", 66, rot=(0, 0, 0))
    blink(c, 20)
    lids(c, 0, low=0.0, shape=0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 42, shape=1, open_=0.0, i="const")
    mouth(c, 46, open_=0.2)
    mouth(c, 56, open_=0.2)
    mouth(c, 59, shape=0, open_=0.0)
    antenna_follow(c)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    return c


def walk_waddle():
    c = Clip("walk_waddle", 24, True, 1, "L S Q F B",
             "Sideways waddle toward +X, two steps of 0.10 m (0.25 m/s at 1x)")
    for f, ry, x, rz in ((0, 0, 0, 0), (6, 8, 0.012, 3), (12, 0, 0, 0), (18, -8, -0.012, -3)):
        c.k("cog", f, rot=(0, ry, rz), loc=(x, 0, None), i="smooth")
    # cog bob 0.022 m peak to peak (first set at 0.02): 0.010 of lift plus the squash rebound
    c.k("cog", 0, loc=(None, None, 0.0), i="out").k("cog", 6, loc=(None, None, 0.010), i="in")
    c.k("cog", 12, loc=(None, None, 0.0), i="out").k("cog", 18, loc=(None, None, 0.010), i="in")
    squash_track(c, [(0, 0.96, "linear"), (1, 0.95, "out"), (6, 1.03, "in"),
                     (12, 0.96, "linear"), (13, 0.95, "out"), (18, 1.03, "in")])
    # stance foot slides back, swing foot lifts 0.06 and moves ahead
    c.plant("R", 0, w=1.0, off=(-0.05, 0, 0.0), i="ease")
    c.plant("R", 6, off=(0.0, 0, 0.06), i="in")
    c.plant("R", 12, off=(0.05, 0, 0.0), i="linear")
    c.plant("L", 0, w=1.0, off=(0.05, 0, 0.0), i="linear")
    c.plant("L", 12, off=(-0.05, 0, 0.0), i="ease")
    c.plant("L", 18, off=(0.0, 0, 0.06), i="in")
    # c.plant keys at f12 for R and f0 for L use the hold value; close the cycles explicitly
    c.plant("R", 6, off=(0.0, 0, 0.06), i="in")
    c.k("foot_R", 0, rot=(0, 0, 0), i="smooth").k("foot_R", 6, rot=(-8, 10, 0), i="smooth")
    c.k("foot_R", 12, rot=(0, 0, 0), i="smooth")
    c.k("foot_L", 12, rot=(0, 0, 0), i="smooth").k("foot_L", 18, rot=(-8, -10, 0), i="smooth")
    c.k("foot_L", 0, rot=(0, 0, 0), i="smooth")
    arm(c, "L", 2, raise_=0.0, i="smooth")
    arm(c, "L", 8, raise_=12.0, hand=4.0, i="smooth")
    arm(c, "L", 14, raise_=0.0, i="smooth")
    arm(c, "L", 20, raise_=-6.0, hand=-2.0, i="smooth")
    arm(c, "R", 2, raise_=0.0, i="smooth")
    arm(c, "R", 8, raise_=-6.0, hand=-2.0, i="smooth")
    arm(c, "R", 14, raise_=0.0, i="smooth")
    arm(c, "R", 20, raise_=12.0, hand=4.0, i="smooth")
    crown_follow(c, 0.6)
    antenna_follow(c, 1.0)
    gaze(c, 0, 0.25, 0.0)
    lids(c, 0, up=0.05, low=0.0, shape=0)
    mouth(c, 0, shape=0, open_=0.0, width=0.2)
    fx(c, 0, blush=0.25)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    return c


def roll_loop():
    c = Clip("roll_loop", 16, True, 1, "S Q", "Tucked wheel pose; the runtime spins root (angle = distance / 0.33)")
    # a round wheel: the dome lowered, the sides filled out, so nothing angular turns past
    for side in ("L", "R"):
        c.k("pillar_" + side, 0, scale=(1.08, 1.0, 1.0))
    c.k("crown", 0, scale=(1.03, 1.03, 0.92))
    # feet tucked: small and sunk into the body, no knobs sticking out of the wheel
    for side, sg in (("L", 1), ("R", -1)):
        c.k("leg_" + side, 0, loc=(-sg * 0.045, -0.01, 0.07))
        c.k("foot_" + side, 0, rot=(-30, 0, 0), scale=(0.6, 0.6, 0.6))
    # nubs hugging the flanks
    arms(c, 0, raise_=-12.0, hand=-5.0)
    c.k("antenna_01", 0, rot=(-6, 0, 0))
    c.k("antenna_02", 0, rot=(-4, 0, 0))
    c.k("antenna_03", 0, rot=(-3, 0, 0))
    osc(c, "cog", "scale", 2, 0.025, 8)
    osc(c, "cog", "scale", 0, -0.012, 8)
    osc(c, "crown", "loc", 2, 0.004, 8, phase=-0.8)
    osc(c, "antenna_01", "rot", 1, 5.0, 8, phase=-1.2)
    # eyes shut tight as arcs (a closed "^" read as two goggles)
    lids(c, 0, up=0.0, low=0.0, shape=2)
    mouth(c, 0, shape=3, open_=0.55, width=0.1)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    return c


def dizzy():
    c = Clip("dizzy", 45, False, 2, "S Q B", "Wobble circle, spiral eyes, then a shake")
    stand(c)
    q = 28.0 / 6.0
    for k in range(7):
        f = 2 + k * q
        a = 6.0 * (1.0 - k / 9.0)
        th = 2 * math.pi * k / 4.0
        c.k("cog", f, rot=(a * math.cos(th), a * math.sin(th), 0), loc=(0.008 * math.sin(th) * a / 6, 0, None),
            i="smooth")
    c.k("cog", 0, rot=(0, 0, 0), loc=(0, 0, None))
    c.k("cog", 34, rot=(0, 0, 0), loc=(0, 0, None))
    for f, a in ((0, 0), (32, 12), (34, -10), (36, 7), (38, -4), (40, 2), (42, 0)):
        c.k("crown", f, rot=(0, 0, a), i="smooth" if f > 0 else "ease")
    for f, a in ((0, 0), (33, 5), (35, -4), (37, 3), (39, -1.5), (42, 0)):
        c.k("cog", f, rot=(None, None, a), i="smooth" if f > 0 else "ease")
    crown_follow(c, 0.7)
    antenna_follow(c, 1.3)
    nub_follow(c, 0.6)
    lids(c, 0, up=0.0, low=0.0, shape=0)
    lids(c, 2, shape=3, i="const")
    lids(c, 31, up=0.0, low=0.0)
    lids(c, 33, up=1.0, shape=0, i="out")
    lids(c, 37, up=0.1)
    lids(c, 45, up=0.05)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 2, shape=2, open_=0.15, width=0.2)
    mouth(c, 36, shape=0, open_=0.0, width=-0.2)
    breath(c, 45, 0.008)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    return c


def sleep_enter():
    c = Clip("sleep_enter", 60, False, 1, "S B M",
             "Sits, tucks feet, tilts 8 deg, eyes close, film forms. Reverse at 1.5x to wake.")
    stand(c)
    c.k("cog", 0, loc=(0, 0, 0), rot=(0, 0, 0))
    c.k("cog", 10, loc=(0, 0, 0.004), rot=(0, 0, 0))
    c.k("cog", 28, loc=(0, 0, -0.028), rot=(1.0, 0.0, 0.0))
    c.k("cog", 34, loc=(0, 0, -0.025), rot=(2.0, 0.0, 0.0))
    c.k("cog", 54, rot=(3.0, 8.5, 0.0), i="in")
    c.k("cog", 60, loc=(0, 0, -0.025), rot=(3.0, 8.0, 0.0))
    squash(c, 0, 1.0, layer="sit")
    squash(c, 8, 1.02, layer="sit")
    squash(c, 28, 0.94, layer="sit")
    squash(c, 34, 0.95, layer="sit")
    # the feet tuck forward one after the other, lifted, so they never skate on the floor
    for side, f0 in (("L", 12), ("R", 19)):
        c.plant(side, f0, w=1.0, off=(0, 0, 0))
        c.plant(side, f0 + 4, off=(0, -0.022, 0.016))
        c.plant(side, f0 + 8, off=(0.0, -0.045, 0.006))
    plant_both(c, 28, w=1.0, off=(0.0, -0.045, 0.006))
    for side in ("L", "R"):
        c.k("foot_" + side, 12, rot=(0, 0, 0)).k("foot_" + side, 28, rot=(-25, 0, 0))
    arms(c, 10, raise_=0.0)
    arms(c, 34, raise_=-12.0, hand=-4.0)
    c.k("crown", 0, rot=(0, 0, 0))
    c.k("crown", 32, rot=(0, 0, 0))
    c.k("crown", 57, rot=(4.0, 4.5, 0.0), i="in")
    c.k("crown", 60, rot=(4.0, 4.0, 0.0))
    for b, a, r in SLEEP_ANT:
        c.k(b, 0, rot=(0, 0, 0)).k(b, 38, rot=(0, 0, 0)).k(b, 60, rot=(a, r, 0))
    lids(c, 0, up=0.0, low=0.0, shape=0)
    lids(c, 10, up=0.35)
    lids(c, 24, up=0.75)
    lids(c, 30, up=0.55)
    lids(c, 37, up=0.62)
    lids(c, 48, up=1.0, i="in")
    lids(c, 48, shape=2, i="const")
    lids(c, 60, up=1.0, low=0.0, shape=2)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 40, width=-0.2)
    mouth(c, 48, shape=1, open_=0.0, i="const")
    mouth(c, 60, shape=1, open_=0.08, width=-0.2)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    film(c, 38, cov=0.0, bulge=0.0)
    film(c, 58, cov=1.0)
    film(c, 45, bulge=0.0)
    film(c, 60, cov=1.0, bulge=-0.4, mode=0)
    fx(c, 0, freckle=0.0)
    fx(c, 40, freckle=0.0)
    fx(c, 60, freckle=0.2)
    antenna_follow(c, 0.6)
    return c


def sleep_loop():
    c = Clip("sleep_loop", 120, True, 1, "B M", "Slow breath, film bulge follows the breath, freckles pulse")
    sleep_body(c, 0)
    sleep_face(c, 0)
    squash_track(c, [(0, 1.0, "ease"), (50, 1.015, "ease")], layer="br")
    c.k("crown", 0, rot=(0, 0, 0), layer="br").k("crown", 55, rot=(1.5, 0.5, 0), layer="br")
    film(c, 0, bulge=-0.4)
    film(c, 52, bulge=0.4)
    fx(c, 0, freckle=0.2)
    fx(c, 50, freckle=0.4)
    mouth(c, 0, open_=0.08)
    mouth(c, 50, open_=0.2)
    osc(c, "antenna_02", "rot", 1, 1.0, 120, phase=-0.6)
    osc(c, "antenna_03", "rot", 1, 1.2, 120, phase=-0.9)
    return c


def sleepy_yawn():
    c = Clip("sleepy_yawn", 60, False, 2, "S B M", "Big yawn, eyes half closed, sinks 0.02")
    stand(c)
    squash(c, 0, 1.0, layer="y")
    squash(c, 12, 1.06, layer="y")
    squash(c, 30, 1.05, layer="y")
    squash(c, 44, 0.97, layer="y")
    squash(c, 52, 0.975, layer="y")
    squash(c, 60, 0.98, layer="y")
    c.k("cog", 0, loc=(0, 0, 0)).k("cog", 30, loc=(0, 0, 0)).k("cog", 46, loc=(0, 0, -0.02))
    c.k("cog", 60, loc=(0, 0, -0.02))
    for f, a in ((32, 0), (34, 2.0), (36, -2.0), (38, 1.2), (40, 0)):
        c.k("cog", f, rot=(0, a, 0), i="smooth")
    c.k("crown", 0, rot=(0, 0, 0)).k("crown", 14, rot=(-7, 0, 0)).k("crown", 30, rot=(-6, 0, 0))
    c.k("crown", 48, rot=(3, 1, 0)).k("crown", 60, rot=(2.5, 1, 0))
    arms(c, 0, raise_=0.0)
    arms(c, 16, raise_=60.0, hand=20.0)
    arms(c, 28, raise_=56.0, hand=16.0)
    arms(c, 44, raise_=-8.0, hand=-3.0)
    arms(c, 60, raise_=-6.0, hand=-2.0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 4, shape=4, open_=0.0, i="const")
    mouth(c, 16, open_=1.0)
    mouth(c, 30, open_=0.95)
    mouth(c, 40, shape=0, open_=0.0)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    film(c, 4, cov=0.0)
    film(c, 16, cov=0.8, bulge=0.3)
    film(c, 30, cov=0.8, bulge=0.25)
    film(c, 44, cov=0.0, bulge=0.0)
    lids(c, 0, up=0.0, low=0.0, shape=0, brow=0.0)
    lids(c, 14, up=0.85, low=0.35, brow=6.0)
    lids(c, 30, up=0.85, low=0.35)
    lids(c, 40, up=0.5, low=0.1, brow=3.0)
    lids(c, 60, up=0.5, low=0.08, brow=2.0)
    antenna_follow(c, 0.9)
    nub_follow(c, 0.4)
    return c


def pet_loop():
    c = Clip("pet_loop", 40, True, 1, "L S Q R B", "Squish toward the pointer, ^^ eyes, blush, lean into the hand")
    stand(c)
    for f, a in ((0, 3.0), (10, 6.0), (20, 3.0), (30, 6.0)):
        c.k("cog", f, rot=(0, a, 0), i="smooth")
    c.k("crown", 0, rot=(-4, 3, 0))
    squash_track(c, [(0, 1.0, "snap"), (5, 0.94, "ease"), (18, 1.0, "ease"),
                     (20, 1.0, "snap"), (25, 0.945, "ease"), (38, 1.0, "ease")])
    arms(c, 0, raise_=15.0, hand=6.0)
    osc(c, "arm_L_01", "rot", 1, -6.0, 20)
    osc(c, "arm_R_01", "rot", 1, 6.0, 20, phase=math.pi)
    osc(c, "foot_L", "rot", 1, -6.0, 20)
    osc(c, "foot_R", "rot", 1, 6.0, 20, phase=math.pi)
    c.k("antenna_01", 0, rot=(0, 8, 0))
    cheeks(c, 0, 1.08)
    crown_follow(c, 0.5)
    antenna_follow(c)
    lids(c, 0, up=0.0, low=0.0, shape=1)
    mouth(c, 0, shape=3, open_=0.35, width=0.2)
    fx(c, 0, blush=1.0)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    return c


def grabbed_kick():
    c = Clip("grabbed_kick", 30, False, 1, "P S", "Feet and nubs kick, eyes wide, then a sigh")
    squash(c, 0, 1.0, ground=False, layer="hang")
    squash(c, 3, 1.06, ground=False, i="snap", layer="hang")
    squash(c, 16, 1.07, ground=False, layer="hang")
    squash(c, 24, 1.035, ground=False, layer="hang")
    # scissor kicks and windmill nubs in the screen plane (kicks toward the viewer do not read)
    legs(c, 0, out=0.0, lift=0.0)
    for f, lo, ro in ((2, 40, -40), (5, -40, 40), (8, 40, -40), (11, -30, 30), (14, 12, -6)):
        leg(c, "L", f, out=lo, lift=-0.02, foot_up=-15.0, i="smooth")
        leg(c, "R", f, out=ro, lift=-0.02, foot_up=-15.0, i="smooth")
    arms(c, 0, raise_=0.0, ls=1.0, hls=1.0)

    def kick_ls(a):   # the raised nub stretches so it clears the flank
        return 1.0 + 0.55 * max(0.0, a - 15.0) / 70.0

    for f, la, ra in ((2, 85, 15), (5, 15, 85), (8, 85, 15), (11, 20, 70), (14, 30, 30)):
        for sd, a in (("L", la), ("R", ra)):
            e = kick_ls(a)
            arm(c, sd, f, raise_=a, hand=15, ls=e, hls=1.0 + 0.27 * (e - 1.0), i="smooth")
    for f, a in ((0, 0), (2, 8), (5, -8), (8, 8), (11, -6), (14, 2), (18, 0)):
        c.k("cog", f, rot=(0, a, 0), i="smooth" if f else "ease")
    c.k("crown", 0, rot=(0, 0, 0)).k("crown", 16, rot=(0, 0, 0))
    lids(c, 0, up=0.0, low=0.0, shape=0, brow=0.0)
    lids(c, 1, shape=4, brow=10.0, i="const")
    lids(c, 16, up=0.0)
    lids(c, 18, shape=0, i="const")
    gaze(c, 0, 0.0, 0.0, pupil=1.0)
    gaze(c, 2, pupil=0.6, i="snap")
    gaze(c, 18, pupil=1.0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 1, shape=1, open_=0.7, i="snap")
    mouth(c, 16, open_=0.6)
    mouth(c, 19, shape=6, open_=0.0, width=-0.3)
    for b in ("antenna_01", "antenna_02", "antenna_03", "antenna_04"):
        c.k(b, 0, rot=(0, 0, 0)).k(b, 16, rot=(0, 0, 0))
    dangle_pose(c, 30)
    antenna_follow(c, 1.4)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    return c


def grabbed_dangle():
    c = Clip("grabbed_dangle", 60, True, 1, "P S", "Hangs limp from socket_grab, feet dangle, slow blink")
    dangle_pose(c, 0)
    osc(c, "leg_L", "rot", 1, -5.0, 60)
    osc(c, "leg_R", "rot", 1, 5.0, 60, phase=1.0)
    osc(c, "foot_L", "rot", 0, 6.0, 30)
    osc(c, "foot_R", "rot", 0, 6.0, 30, phase=1.4)
    osc(c, "cog", "rot", 1, 2.5, 60, phase=0.5)
    osc(c, "arm_L_01", "rot", 1, 3.0, 60, phase=-0.2)
    osc(c, "arm_R_01", "rot", 1, 3.0, 60, phase=-0.2)
    breath(c, 60, 0.01, ground=False)
    lids(c, 28, up=0.45, i="in")
    lids(c, 34, up=1.0)
    lids(c, 40, up=1.0, i="out")
    lids(c, 47, up=0.45)
    gaze(c, 20, -0.3, -0.3)
    gaze(c, 45, 0.2, -0.2)
    antenna_follow(c, 1.0)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    return c


def fall_tumble():
    c = Clip("fall_tumble", 20, True, 1, "S Q M", "Limbs out, mouth o, eyes wide; the runtime spins root")
    fall_pose(c, 0)
    osc(c, "arm_L_01", "rot", 1, -12.0, 10)
    osc(c, "arm_R_01", "rot", 1, -12.0, 10, phase=math.pi)
    osc(c, "leg_L", "rot", 1, -10.0, 10, phase=math.pi)
    osc(c, "leg_R", "rot", 1, -10.0, 10)
    osc(c, "cog", "scale", 2, 0.02, 10)
    osc(c, "crown", "rot", 1, 2.0, 20)
    osc(c, "antenna_01", "rot", 1, 8.0, 10, phase=-1.0)
    osc(c, "antenna_02", "rot", 1, 6.0, 10, phase=-1.6)
    osc(c, "antenna_03", "rot", 1, 5.0, 10, phase=-2.2)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    return c


def land_bounce():
    c = Clip("land_bounce", 24, False, 1, "S Q R F", "Squash from impact, rebound, jelly wobble")
    # frame 0 is the contact pose (still stretched from the fall, toes down); the squash peaks at
    # frame 3 so the runtime crossfade into the clip does not dilute the impact
    squash_track(c, [(0, 1.08, "out"), (3, 0.76, "smooth"), (8, 1.10, "smooth"), (13, 0.92, "smooth"),
                     (17, 1.04, "smooth"), (21, 0.985, "smooth"), (24, 1.0, "ease")])
    c.k("root", 0, loc=(0, 0, 0)).k("root", 6, loc=(0, 0, 0), i="out")
    c.k("root", 10, loc=(0, 0, 0.025), i="in").k("root", 14, loc=(0, 0, 0))
    plant_both(c, 0, w=1.0, off=(0, 0, 0.012), i="out")
    plant_both(c, 2, off=(0, 0, 0))
    plant_both(c, 6, w=1.0)
    plant_both(c, 8, w=0.0)
    plant_both(c, 12, w=0.0)
    plant_both(c, 14, w=1.0, off=(0, 0, 0))
    for side in ("L", "R"):
        c.k("foot_" + side, 0, rot=(10.0, 0, 0), i="out").k("foot_" + side, 2, rot=(0, 0, 0))
    arms(c, 0, raise_=60.0, hand=15.0, ls=1.3, hls=1.1)
    arms(c, 3, raise_=45.0, hand=20.0, ls=1.15, hls=1.05, i="smooth")
    arms(c, 8, raise_=-10.0, hand=-5.0, ls=1.0, hls=1.0, i="smooth")
    arms(c, 13, raise_=8.0, hand=3.0, ls=1.0, hls=1.0, i="smooth")
    arms(c, 20, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    cheeks(c, 0, 1.0)
    cheeks(c, 3, 1.15, i="snap")
    cheeks(c, 10, 1.0)
    crown_follow(c, 0.8)
    antenna_follow(c, 1.4)
    lids(c, 0, up=0.0, low=0.0, shape=0)
    lids(c, 2, up=0.75, low=0.5, i="snap")
    lids(c, 6, up=0.0, low=0.0, i="snap")
    gaze(c, 0, 0.0, 0.0, pupil=1.0)
    gaze(c, 7, pupil=0.8, i="snap")
    gaze(c, 16, pupil=1.0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 2, shape=6, width=0.6, i="const")
    mouth(c, 7, shape=1, open_=0.4, width=0.0)
    mouth(c, 16, shape=0, open_=0.0)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    c.event("impact", 0)
    return c


def cling_wall_loop():
    c = Clip("cling_wall_loop", 60, True, 1, "S B",
             "Clings to the screen-right wall on socket_cling_L, worried glances down")
    cling_pose(c, 0)
    osc(c, "cog", "scale", 2, 0.012, 30, layer="br")
    osc(c, "hand_L", "rot", 1, -5.0, 30, phase=-0.6)
    c.k("cog", 50, loc=(0, 0, 0), layer="slip").k("cog", 51, loc=(0, 0, -0.008), i="snap", layer="slip")
    c.k("cog", 57, loc=(0, 0, 0), layer="slip")
    gaze(c, 0, 0.35, 0.05)
    gaze(c, 12, 0.3, 0.05, i="snap")
    gaze(c, 16, 0.0, -0.7)
    gaze(c, 30, 0.05, -0.65, i="snap")
    gaze(c, 34, 0.4, 0.1)
    gaze(c, 48, 0.35, 0.05)
    gaze(c, 50, pupil=1.0, i="snap")
    gaze(c, 51, pupil=0.7)
    gaze(c, 58, pupil=1.0)
    blink(c, 40, base=0.15)
    antenna_follow(c, 0.8)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    return c


def wall_hop_down():
    c = Clip("wall_hop_down", 24, False, 1, "S Q F", "Pushes off the wall, half turn back to the user, lands")
    cling_pose(c, 0)
    c.k("pillar_L", 4, scale=(0.85, 1, 1)).k("pillar_L", 8, scale=(1, 1, 1))
    squash(c, 0, 1.0, ground=False, layer="hop")
    squash(c, 4, 0.9, ground=False, layer="hop")
    squash(c, 7, 1.12, ground=False, i="snap", layer="hop")
    squash(c, 14, 1.04, ground=False, layer="hop")
    squash(c, 15, 1.0, ground=True, layer="hop")
    c.k("cog", 4, loc=(0.012, 0, 0), rot=(0, 4, 6))
    c.k("cog", 8, loc=(0.0, 0, 0), rot=(0, -8, 3), i="out")
    c.k("cog", 13, rot=(0, 0, 0))
    c.k("cog", 24, loc=(0, 0, 0), rot=(0, 0, 0))
    # the hang squash layer from the cling pose eases away
    squash(c, 6, 1.03, ground=False, layer="hang")
    squash(c, 15, 1.0, ground=True, layer="hang")
    squash(c, 0, 1.0, layer="land")
    squash(c, 12, 1.0, layer="land")
    squash(c, 15, 1.04, i="out", layer="land")
    squash(c, 18, 0.84, layer="land")
    squash(c, 21, 1.05, layer="land")
    squash(c, 24, 1.0, layer="land")
    c.k("root", 4, loc=(0, 0, 0), i="out").k("root", 9, loc=(0, 0, 0.05), i="in").k("root", 15, loc=(0, 0, 0))
    arm(c, "L", 4, raise_=70.0, hand=25.0)
    arm(c, "L", 8, raise_=30.0, hand=10.0, i="smooth")
    arm(c, "R", 4, raise_=40.0, hand=10.0)
    arm(c, "R", 8, raise_=60.0, hand=15.0, i="smooth")
    arms(c, 14, raise_=35.0, hand=10.0, i="smooth")
    arms(c, 18, raise_=-10.0, hand=-4.0, i="smooth")
    arms(c, 24, raise_=0.0, hand=0.0)
    leg(c, "L", 4, out=35.0, lift=0.025, foot_roll=55.0)
    c.k("leg_L", 4, loc=(0.035, 0, 0.025))
    leg(c, "L", 9, out=20.0, lift=0.0, foot_roll=0.0)
    c.k("leg_L", 9, loc=(0.0, 0, 0.0))
    leg(c, "R", 9, out=20.0, foot_up=0.0)
    legs(c, 14, out=0.0, lift=0.0, foot_up=0.0, foot_roll=0.0)
    plant_both(c, 14, w=0.0, off=(0, 0, 0))
    plant_both(c, 15, w=1.0)
    lids(c, 3, up=0.25, brow=-8.0)
    lids(c, 15, up=0.25, low=0.0)
    lids(c, 16, up=0.5, low=0.35, i="snap")
    lids(c, 19, up=0.0, low=0.0, brow=0.0)
    gaze(c, 0, 0.3, 0.0)
    gaze(c, 3, 0.0, -0.6, i="snap")
    gaze(c, 9, 0.0, -0.3)
    gaze(c, 22, 0.0, 0.0)
    mouth(c, 3, shape=6, open_=0.0, width=-0.4, i="const")
    mouth(c, 8, shape=1, open_=0.5, width=0.0, i="const")
    mouth(c, 16, shape=6, open_=0.0, width=0.3, i="const")
    mouth(c, 20, shape=0, open_=0.0, width=0.0)
    crown_follow(c, 0.7)
    antenna_follow(c, 1.3)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    c.event("push_off", 5)
    c.event("land", 15)
    return c


def hang_top_loop():
    c = Clip("hang_top_loop", 60, True, 1, "S P",
             "Hangs from the antenna loop over the top edge, feet paddle; the runtime stretches the chain")
    hang_pose(c, 0)
    # feet paddle in the screen plane, out +-25 deg every 10 frames, alternating
    osc(c, "leg_L", "rot", 1, -25.0, 10)
    osc(c, "leg_R", "rot", 1, 25.0, 10, phase=math.pi)
    osc(c, "leg_L", "loc", 2, 0.010, 10, phase=0.6)
    osc(c, "leg_R", "loc", 2, 0.010, 10, phase=0.6 + math.pi)
    osc(c, "foot_L", "rot", 0, 8.0, 10, phase=-0.8)
    osc(c, "foot_R", "rot", 0, 8.0, 10, phase=-0.8 + math.pi)
    osc(c, "arm_L_01", "rot", 1, -6.0, 30)
    osc(c, "arm_R_01", "rot", 1, 6.0, 30, phase=0.7)
    osc(c, "cog", "rot", 1, 3.0, 60)
    osc(c, "cog", "scale", 2, 0.01, 30, layer="br")
    blink(c, 44, base=0.1)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    return c


def hang_snap_drop():
    c = Clip("hang_snap_drop", 30, False, 1, "S Q", "The stem snaps back like gum, the jelly drops, the antenna boings")
    hang_pose(c, 0)
    squash(c, 0, 1.0, ground=False, layer="drop")
    squash(c, 2, 0.9, ground=False, i="snap", layer="drop")
    squash(c, 6, 1.04, ground=False, layer="drop")
    squash(c, 30, 1.02, ground=False, layer="drop")
    for f, s in ((0, 1.0), (2, 0.7), (5, 1.25), (8, 0.88), (11, 1.08), (14, 0.96), (18, 1.0)):
        c.k("antenna_01", f, lscale=(1.0, s, 1.0), i="smooth" if f else "ease")
    # the boing wobbles in the screen plane (an S along the stem), not toward the viewer
    for f, a in ((0, 0), (2, -12), (5, 10), (8, -6), (11, 4), (14, -1.5), (18, 0)):
        c.k("antenna_01", f, rot=(0, a, 0), i="smooth" if f else "ease")
    for b, d, g in (("antenna_02", 2, -0.8), ("antenna_03", 4, 0.7), ("antenna_04", 6, -0.6)):
        for f, a in ((0, 0), (2, -10), (5, 9), (8, -6), (11, 3), (14, 0)):
            c.k(b, min(30, f + d), rot=(0, a * g, 0), i="smooth" if f else "ease")
    arms(c, 2, raise_=102.0, hand=-20.0, ls=1.7, hls=1.2, i="snap")
    arms(c, 6, raise_=100.0, hand=-20.0, ls=1.6, hls=1.2)
    arms(c, 18, raise_=80.0, hand=-10.0, ls=1.35, hls=1.1)
    arms(c, 30, raise_=45.0, hand=0.0, ls=1.0, hls=1.0)
    legs(c, 0, out=0.0)
    leg(c, "L", 2, out=30.0, i="snap")
    leg(c, "R", 2, out=-12.0, i="snap")
    legs(c, 8, out=25.0, foot_up=-10.0)
    legs(c, 30, out=0.0, foot_up=0.0)
    c.k("crown", 8, rot=(0, 0, 0))
    lids(c, 2, up=0.0, shape=4, brow=12.0, i="const")
    lids(c, 24, shape=0, brow=4.0, i="const")
    lids(c, 30, up=0.0, low=0.0, brow=2.0)
    gaze(c, 0, pupil=1.0)
    gaze(c, 1, pupil=1.0)
    gaze(c, 2, 0.0, 0.2, pupil=0.55, i="snap")
    gaze(c, 12, 0.0, -0.5, pupil=0.7)
    gaze(c, 30, 0.0, -0.3, pupil=1.0)
    mouth(c, 2, shape=1, open_=0.8, width=0.0, i="const")
    mouth(c, 30, shape=1, open_=0.4)
    # flutter while falling (the runtime moves root)
    osc(c, "arm_L_01", "rot", 1, -10.0, 8, f0=8, f1=30, env=lambda f: min(1.0, (f - 8) / 6.0))
    osc(c, "arm_R_01", "rot", 1, -10.0, 8, f0=8, f1=30, phase=math.pi, env=lambda f: min(1.0, (f - 8) / 6.0))
    osc(c, "leg_L", "rot", 1, -10.0, 10, f0=8, f1=30, env=lambda f: min(1.0, (f - 8) / 6.0))
    osc(c, "leg_R", "rot", 1, -10.0, 10, f0=8, f1=30, phase=math.pi, env=lambda f: min(1.0, (f - 8) / 6.0))
    nub_follow(c, 0.5)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    c.event("snap", 1)
    return c


def chase_hoop_jump():
    c = Clip("chase_hoop_jump", 36, False, 1, "L S Q M",
             "Crouch, ring-toss leap through the pointer, land, film forms, peek; runtime branches at the end")
    squash_track(c, [(0, 1.0, "ease"), (6, 0.84, "out"), (9, 1.22, "ease"), (13, 1.04, "ease"),
                     (19, 1.08, "in"), (21, 1.0, "out"), (24, 0.8, "ease"), (27, 1.05, "ease"),
                     (31, 0.98, "ease"), (35, 1.0, "ease")])
    c.k("crown", 0, scale=(1, 1, 1)).k("crown", 6, scale=(1.05, 1.05, 0.9))
    c.k("crown", 9, scale=(1, 1, 1), i="snap")
    c.k("root", 6, loc=(0, 0, 0), i="out").k("root", 14, loc=(0, 0, 0.26), i="in")
    c.k("root", 21, loc=(0, 0, 0))
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 6, w=1.0)
    plant_both(c, 8, w=0.0)
    plant_both(c, 20, w=0.0)
    plant_both(c, 21, w=1.0)
    legs(c, 8, out=0.0, lift=0.0)
    legs(c, 13, out=22.0, lift=0.02, foot_up=-10.0)
    legs(c, 19, out=6.0, lift=-0.005, foot_up=0.0)
    legs(c, 22, out=0.0, lift=0.0)
    arms(c, 0, raise_=0.0, ls=1.0, hls=1.0)
    arms(c, 6, raise_=-15.0, hand=-8.0, ls=1.0, hls=1.0)
    arms(c, 10, raise_=60.0, hand=20.0, ls=1.3, hls=1.1, i="snap")
    arms(c, 18, raise_=40.0, hand=10.0, ls=1.15, hls=1.05)
    arms(c, 23, raise_=50.0, hand=18.0, ls=1.2, hls=1.05, i="smooth")
    arms(c, 28, raise_=-5.0, hand=-2.0, ls=1.0, hls=1.0)
    arms(c, 36, raise_=0.0, ls=1.0, hls=1.0)
    c.k("cog", 0, rot=(0, 0, 0)).k("cog", 6, rot=(3, 0, 0)).k("cog", 10, rot=(-4, 0, 0))
    c.k("cog", 24, rot=(0, 0, 0)).k("cog", 32, rot=(6, 0, 0)).k("cog", 36, rot=(6, -1, 0))
    c.k("crown", 24, rot=(0, 0, 0)).k("crown", 33, rot=(6, -3, 0)).k("crown", 36, rot=(6, -4, 0))
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    film(c, 22, cov=0.0)
    film(c, 30, cov=1.0, bulge=0.2)
    film(c, 36, cov=1.0, bulge=0.0)
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 2, 0.15, 0.7, i="snap")
    # at the top the pointer is in the hole, under the eyes: it looks down at it
    gaze(c, 10, 0.0, -0.45)
    gaze(c, 16, 0.0, -0.6)
    gaze(c, 19, 0.0, 0.0)
    gaze(c, 30, 0.0, -0.55)
    gaze(c, 36, 0.05, -0.6)
    lids(c, 0, up=0.0, low=0.0, shape=0, brow=0.0)
    lids(c, 2, up=0.2, brow=-8.0)
    lids(c, 9, up=0.0, brow=0.0)
    lids(c, 21, up=0.0)
    lids(c, 22, up=0.55, low=0.3, i="snap")
    lids(c, 26, up=0.0, low=0.0)
    lids(c, 31, brow=6.0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 2, shape=6, width=-0.4, i="const")
    mouth(c, 8, shape=3, open_=0.6, width=0.1, i="const")
    mouth(c, 22, shape=1, open_=0.3, width=0.0, i="const")
    mouth(c, 30, open_=0.2)
    crown_follow(c, 0.5)
    antenna_follow(c, 1.2)
    c.event("launch", 7)
    c.event("through_hoop", 14)
    c.event("land", 21)
    c.event("film_formed", 30)
    c.event("branch", 36)
    return c


def eat_berry():
    c = Clip("eat_berry", 84, False, 1, "L S M",
             "Takes a berry with hand_R, tosses it in, cheeks puff, three chews, swallow, film flash, burp")
    stand(c)
    gaze(c, 0, 0.0, 0.0, pupil=1.0)
    gaze(c, 3, -0.55, -0.55, pupil=1.2, i="snap")
    gaze(c, 18, -0.5, -0.5)
    gaze(c, 21, -0.1, 0.6, i="snap")
    gaze(c, 27, 0.0, 0.1)
    gaze(c, 54, 0.0, 0.0, pupil=1.0)
    gaze(c, 57, 0.0, -0.6)
    gaze(c, 68, 0.0, -0.5)
    gaze(c, 73, 0.0, 0.0, pupil=0.8)
    gaze(c, 78, 0.35, -0.2, pupil=1.0)
    c.k("crown", 0, rot=(0, 0, 0))
    c.k("crown", 5, rot=(5, 0, -6), i="snap")
    c.k("crown", 18, rot=(6, 0, -5))
    c.k("crown", 24, rot=(-8, 0, 0), i="snap")
    c.k("crown", 27, rot=(-8, 0, 0))
    c.k("crown", 30, rot=(2, 0, 0), i="snap")
    c.k("crown", 52, rot=(1, 0, 0))
    c.k("crown", 80, rot=(0, 4, 0))
    c.k("crown", 84, rot=(0, 4, 0))
    for f, z in ((32, 0), (34, -0.006), (37, 0), (41, -0.006), (44, 0), (48, -0.006), (51, 0),
                 (54, 0), (56, -0.01), (60, 0), (72, 0), (73, 0.005), (77, 0)):
        c.k("crown", f, loc=(0, 0, z), i="smooth" if 32 < f < 52 else "ease")
    for f, a in ((32, 0), (34, 2), (41, -2), (48, 2), (52, 0)):
        c.k("crown", f, rot=(None, a, None), layer="chew", i="smooth")
    c.k("cog", 0, rot=(0, 0, 0))
    c.k("cog", 8, rot=(0, -3, 0))
    c.k("cog", 14, rot=(4, -6, 0))
    c.k("cog", 18, rot=(4, -6, 0))
    c.k("cog", 24, rot=(0, 2, 0), i="snap")
    c.k("cog", 34, rot=(0, 0, 0))
    c.k("cog", 58, rot=(3, 0, 0))
    c.k("cog", 70, rot=(0, 0, 0))
    squash(c, 27, 1.0)
    squash(c, 29, 0.95, i="snap")
    squash(c, 34, 1.0)
    squash(c, 55, 1.0)
    squash(c, 57, 0.96, i="snap")
    squash(c, 62, 1.0)
    squash(c, 72, 1.0)
    squash(c, 73, 1.03, i="snap")
    squash(c, 78, 1.0)
    arm(c, "R", 0, raise_=0.0)
    arm(c, "R", 6, raise_=0.0)
    arm(c, "R", 14, raise_=-12.0, hand=-4.0)
    arm(c, "R", 18, raise_=-14.0, hand=-5.0)
    # the toss spreads over 5 frames (at most about 38 deg per frame)
    arm(c, "R", 20, raise_=-15.0, hand=-8.0)
    arm(c, "R", 25, raise_=92.0, hand=-5.0)
    arm(c, "R", 28, raise_=85.0, hand=0.0)
    arm(c, "R", 35, raise_=0.0, hand=0.0)
    arm(c, "L", 0, raise_=0.0)
    arm(c, "L", 22, raise_=10.0, hand=5.0)
    arm(c, "L", 34, raise_=0.0)
    cheeks(c, 27, 1.0)
    cheeks(c, 29, 1.25, i="snap")
    for f, s in ((34, 1.18), (37, 1.25), (41, 1.18), (44, 1.22), (48, 1.14), (51, 1.15)):
        cheeks(c, f, s, i="smooth")
    cheeks(c, 54, 1.12)
    cheeks(c, 57, 1.0)
    lids(c, 0, up=0.0, low=0.0, shape=0)
    lids(c, 33, shape=1, i="const")
    lids(c, 54, shape=0, i="const")
    lids(c, 73, shape=4, i="const")
    lids(c, 77, shape=0, i="const")
    lids(c, 0, brow=0.0)
    lids(c, 76, brow=0.0)
    lids(c, 78, up=0.0)
    lids(c, 82, up=0.2, brow=6.0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 3, shape=1, open_=0.2, i="const")
    mouth(c, 16, open_=0.2)
    mouth(c, 21, open_=0.9)
    mouth(c, 26, open_=0.9)
    mouth(c, 27, shape=0, open_=0.0, i="const")
    mouth(c, 32, shape=5, open_=0.3, i="const")
    mouth(c, 54, shape=0, open_=0.0, i="const")
    mouth(c, 73, shape=1, open_=0.35, i="const")
    mouth(c, 78, shape=0, open_=0.0, width=-0.3, i="const")
    fx(c, 0, blush=0.0, freckle=0.0, inner=0.0)
    fx(c, 30, blush=0.0)
    fx(c, 36, blush=0.5)
    fx(c, 52, blush=0.4)
    fx(c, 54, inner=0.0)
    fx(c, 57, inner=1.0, i="snap")
    fx(c, 64, inner=1.0)
    fx(c, 72, inner=0.0)
    fx(c, 76, blush=0.45)
    fx(c, 80, blush=0.6)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    # the flash film forms over 4 frames and stays while the berry's colour shows (the tint itself
    # is timed at runtime: 4 up, 10 held, 15 fading), then pops as the clip ends
    film(c, 62, cov=0.0, mode=5, i="const")
    film(c, 66, cov=1.0)
    film(c, 83, cov=1.0)
    film(c, 84, cov=0.0, mode=0, i="const")
    antenna_follow(c, 1.0)
    for name, f in (("berry_grab", 16), ("berry_toss", 23), ("berry_in_mouth", 27), ("swallow", 56),
                    ("film_flash", 62), ("burp_bubble", 73)):
        c.event(name, f)
    return c


def play_marble():
    c = Clip("play_marble", 120, False, 2, "L S M",
             "Bats the marble, threads it through the hole, balances it on the loop, drops it, goes after it")
    stand(c)
    gaze(c, 0, 0.0, 0.0, pupil=1.0)
    gaze(c, 3, -0.6, -0.5, pupil=1.25, i="snap")
    gaze(c, 16, -0.4, -0.6)
    gaze(c, 24, 0.0, -0.8)
    gaze(c, 30, 0.5, -0.5)
    gaze(c, 46, 0.0, 0.85, i="snap")
    gaze(c, 74, 0.0, 0.85)
    gaze(c, 76, pupil=0.6, i="snap")
    gaze(c, 80, -0.5, -0.7)
    gaze(c, 88, -0.7, -0.5, pupil=1.0)
    gaze(c, 120, -0.7, -0.3)
    c.k("crown", 0, rot=(0, 0, 0))
    c.k("crown", 6, rot=(6, 0, -8), i="snap")
    c.k("crown", 22, rot=(8, 0, -2))
    c.k("crown", 32, rot=(-2, 3, 4))
    c.k("crown", 50, rot=(-9, 0, 0))
    c.k("crown", 74, rot=(-9, 0, 0))
    c.k("crown", 80, rot=(4, 0, -6), i="snap")
    c.k("crown", 95, rot=(2, -3, -6))
    c.k("crown", 120, rot=(0, -2, -6))
    squash(c, 0, 1.0)
    squash(c, 10, 0.92)
    squash(c, 16, 1.0)
    squash(c, 24, 0.95)
    squash(c, 30, 1.0)
    squash(c, 33, 1.06, i="snap")
    squash(c, 37, 0.96)
    squash(c, 41, 1.02)
    squash(c, 45, 1.0)
    squash(c, 76, 1.0)
    squash(c, 77, 1.04, i="snap")
    squash(c, 82, 1.0)
    squash(c, 98, 0.9)
    squash(c, 102, 1.08, i="snap")
    squash(c, 108, 1.03)
    squash(c, 111, 0.92, i="snap")
    squash(c, 116, 1.0)
    c.k("root", 100, loc=(0, 0, 0), i="out").k("root", 106, loc=(0, 0, 0.04), i="in")
    c.k("root", 111, loc=(0, 0, 0))
    # the hop keeps the feet on the plant track: they leave the floor with the body and land on the
    # footprint turned by the cog yaw (-12 deg), so they never slide on the floor
    yaw = math.radians(-12.0)
    for side, sx in (("L", 0.165), ("R", -0.165)):
        turned = (sx * math.cos(yaw) - sx, sx * math.sin(yaw))
        c.plant(side, 100, w=1.0, off=(0.0, 0.0, 0.0), i="out")
        c.plant(side, 106, off=(turned[0], turned[1], 0.03), i="in")
        c.plant(side, 111, off=(turned[0], turned[1], 0.0))
    c.k("cog", 0, rot=(0, 0, 0))
    c.k("cog", 10, rot=(2, -4, 0))
    c.k("cog", 14, rot=(3, -8, 0), i="snap")
    c.k("cog", 20, rot=(2, -3, 0))
    c.k("cog", 24, rot=(6, 0, 0))
    c.k("cog", 30, rot=(0, 0, 0))
    for f, a in ((50, 0), (54, 3), (59, -2.5), (63, 2), (67, -3), (71, 1.5), (75, 0)):
        c.k("cog", f, rot=(0, a, 0), i="smooth")
    c.k("cog", 88, rot=(0, 0, 0))
    c.k("cog", 96, rot=(2, -4, -12))
    c.k("cog", 120, rot=(2, -4, -12))
    arm(c, "R", 0, raise_=0.0)
    arm(c, "R", 10, raise_=-10.0)
    arm(c, "R", 14, raise_=-25.0, hand=30.0, i="snap")
    arm(c, "R", 20, raise_=0.0, hand=0.0)
    arms(c, 30, raise_=0.0)
    arms(c, 33, raise_=40.0, hand=15.0, i="snap")
    arms(c, 45, raise_=10.0, hand=5.0)
    arms(c, 50, raise_=35.0, hand=10.0)
    arms(c, 74, raise_=35.0, hand=10.0)
    arms(c, 78, raise_=60.0, hand=25.0, i="snap")
    arms(c, 90, raise_=0.0)
    arms(c, 100, raise_=-15.0, hand=-6.0)
    arms(c, 104, raise_=30.0, hand=12.0, i="snap")
    arms(c, 116, raise_=0.0, hand=0.0)
    lids(c, 0, up=0.0, low=0.0, shape=0, brow=0.0)
    lids(c, 10, up=0.05, brow=2.0)
    lids(c, 30, shape=1, up=0.0, brow=0.0, i="const")
    lids(c, 46, shape=0, up=0.1, i="const")
    lids(c, 76, shape=4, up=0.0, brow=10.0, i="const")
    lids(c, 82, shape=0, i="const")
    lids(c, 90, brow=3.0, up=0.0)
    gaze(c, 90, pupil=1.15)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 3, shape=1, open_=0.25, i="const")
    mouth(c, 12, shape=6, open_=0.0, width=-0.3, i="const")
    mouth(c, 30, shape=3, open_=0.6, width=0.2, i="const")
    mouth(c, 46, shape=7, open_=0.0, width=-0.2, i="const")
    mouth(c, 76, shape=1, open_=0.7, width=0.0, i="const")
    mouth(c, 90, shape=6, open_=0.0, width=-0.3, i="const")
    fx(c, 0, blush=0.0)
    fx(c, 30, blush=0.0)
    fx(c, 33, blush=0.8)
    fx(c, 50, blush=0.2)
    fx(c, 76, blush=0.0)
    antenna_follow(c, 1.0)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    for name, f in (("bat", 13), ("through_hole", 24), ("on_loop", 50), ("drop", 76), ("chase", 106)):
        c.event(name, f)
    return c


def suds_hiccup():
    c = Clip("suds_hiccup", 48, False, 1, "S Q",
             "Two small hiccups, a big one drops a foam clump from socket_mouth, sheepish look")
    stand(c)
    lids(c, 0, up=0.0, low=0.0, shape=0, brow=0.0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    hiccup(c, 6, 0.9)
    hiccup(c, 17, 1.0)
    squash(c, 26, 1.0, layer="big")
    squash(c, 30, 0.93, layer="big")
    squash(c, 32, 0.93, i="out", layer="big")
    squash(c, 34, 1.12, layer="big")
    squash(c, 37, 0.97, layer="big")
    squash(c, 42, 1.0, layer="big")
    c.k("cog", 31, loc=(0, 0, 0), layer="big").k("cog", 34, loc=(0, 0, 0.022), i="out", layer="big")
    c.k("cog", 39, loc=(0, 0, 0), i="in", layer="big")
    cheeks(c, 26, 1.0)
    cheeks(c, 30, 1.2)
    cheeks(c, 32, 1.22)
    cheeks(c, 34, 1.0, i="snap")
    lids(c, 26, up=0.0, low=0.0)
    lids(c, 30, up=0.4, low=0.3)
    lids(c, 32, up=0.4, low=0.3)
    lids(c, 33, up=0.0, low=0.0, shape=4, i="snap")
    lids(c, 37, shape=0, i="const")
    lids(c, 40, up=0.25, brow=8.0)
    mouth(c, 27, shape=6, open_=0.0, width=-0.6, i="const")
    mouth(c, 33, shape=1, open_=1.0, width=0.0, i="const")
    mouth(c, 38, shape=2, open_=0.05, width=-0.4, i="const")
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 34, 0.0, 0.0)
    gaze(c, 38, -0.3, -0.65)
    gaze(c, 48, -0.25, -0.6)
    fx(c, 0, blush=0.0)
    fx(c, 36, blush=0.0)
    fx(c, 40, blush=0.7)
    c.k("crown", 36, rot=(0, 0, 0)).k("crown", 42, rot=(5, -6, 0)).k("crown", 48, rot=(5, -6, 0))
    c.k("cog", 36, rot=(0, 0, 0)).k("cog", 43, rot=(0, 0, -5))
    arm(c, "L", 36, raise_=0.0)
    arm(c, "L", 41, raise_=35.0, hand=25.0)
    arm(c, "L", 44, raise_=42.0, hand=35.0, i="smooth")
    arm(c, "L", 46, raise_=35.0, hand=25.0, i="smooth")
    arm(c, "L", 48, raise_=40.0, hand=32.0)
    antenna_follow(c, 1.3)
    nub_follow(c, 0.5)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    c.event("hiccup_1", 7)
    c.event("hiccup_2", 18)
    c.event("foam_drop", 33)
    return c


def think_loop():
    c = Clip("think_loop", 90, True, 1, "S B M",
             "Eyes up to the side, nub on cheek, film mode 1, freckle chase at 1 rev/s, antenna loop turns")
    stand(c)
    breath(c, 90, 0.01)
    # nub under the cheek: the upper nub reaches forward and in, the mitten bends toward the face
    arm_reach(c, "L", 0, THINK_ARM, THINK_HAND, arm_ls=1.8, hand_ls=1.3, slide=(0.0, -0.08, 0.02))
    c.k("crown", 0, rot=(-3, 6, 4))
    osc(c, "crown", "rot", 1, 1.2, 45)
    osc(c, "antenna_loop", "rot", 2, 19.0, 90)
    osc(c, "antenna_01", "rot", 1, 2.0, 90, base=5.0, phase=-0.5)
    for f, a in ((54, 0), (57, 14), (60, 0), (63, 14), (66, 0)):
        c.k("foot_R", f, rot=(-a, 0, 0), i="smooth" if 54 < f < 66 else "ease")
        c.plant("R", f, off=(0.0, 0.0, 0.004 * a / 14.0), i="smooth" if 54 < f < 66 else "ease")
    gaze(c, 0, 0.55, 0.6)
    osc(c, "ctrl_gaze", "lscale", 0, 0.03, 45)
    lids(c, 0, up=0.12, low=0.05, shape=0, brow=4.0)
    blink(c, 70, base=0.12)
    mouth(c, 0, shape=2, open_=0.0, width=-0.2)
    film(c, 0, cov=1.0, bulge=0.0, mode=1)
    for k in range(3):
        fx(c, 30 * k, freckle=1.0, i="linear")
        fx(c, 30 * k + 29, freckle=1.0 + 29.0 / 30.0, i="const")
    fx(c, 0, blush=0.0, inner=0.0)
    return c


def proud_bubble():
    c = Clip("proud_bubble", 54, False, 1, "S Q M",
             "Puffs up 1.08, blows one perfect bubble, sparkle eyes, nubs on hips")
    stand(c)
    for f, p, i in ((0, 1.0, "ease"), (4, 0.97, "ease"), (9, 1.10, "snap"), (14, 1.08, "ease"),
                    (44, 1.085, "ease"), (50, 1.06, "ease"), (54, 1.05, "ease")):
        c.k("cog", f, scale=(1 + (p - 1) * 0.6, 1 + (p - 1) * 0.6, p), loc=(0, 0, -0.31 * (1 - p)), i=i,
            layer="puff")
    squash(c, 32, 1.0, layer="proud")
    squash(c, 35, 1.05, i="snap", layer="proud")
    squash(c, 40, 0.98, layer="proud")
    squash(c, 45, 1.01, layer="proud")
    squash(c, 50, 1.0, layer="proud")
    arms(c, 0, raise_=0.0)
    # fists on the hips: elbows out, mittens bent back in toward the body
    arms(c, 10, raise_=PROUD_RAISE + 4.0, hand=PROUD_HAND - 5.0, i="snap")
    arms(c, 13, raise_=PROUD_RAISE, hand=PROUD_HAND)
    arms(c, 54, raise_=PROUD_RAISE, hand=PROUD_HAND)
    c.k("crown", 0, rot=(0, 0, 0)).k("crown", 12, rot=(-6, 0, 0)).k("crown", 20, rot=(2, 0, 0))
    c.k("crown", 30, rot=(2, 0, 0)).k("crown", 36, rot=(-8, 0, 0), i="snap")
    c.k("crown", 44, rot=(-8, 0, 0)).k("crown", 47, rot=(-2, 0, 0)).k("crown", 51, rot=(-6, 0, 0))
    # pleased with itself, never vexed (second art review): no frown, the lower lids pushed up
    # by the smile, then the sparkle eyes
    lids(c, 0, up=0.0, low=0.0, shape=0, brow=0.0)
    lids(c, 5, up=0.1, low=0.3, brow=1.0)
    lids(c, 16, up=0.1, low=0.35)
    lids(c, 30, up=0.1, low=0.35)
    lids(c, 32, up=0.15, low=0.2, shape=5, i="snap")
    lids(c, 54, up=0.15, low=0.2, brow=1.0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 14, shape=1, open_=0.15, width=-0.2, i="const")
    mouth(c, 32, shape=3, open_=0.5, width=0.3, i="const")
    cheeks(c, 0, 1.0)
    cheeks(c, 14, 1.0)
    cheeks(c, 18, 1.25)
    cheeks(c, 30, 1.25)
    cheeks(c, 34, 1.0, i="snap")
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    film(c, 13, cov=0.0)
    film(c, 19, cov=1.0, bulge=0.0)
    film(c, 30, cov=1.0, bulge=1.0, i="const")
    film(c, 31, cov=0.0, bulge=-0.3)
    film(c, 36, bulge=0.0)
    fx(c, 0, blush=0.0, freckle=0.0)
    fx(c, 32, blush=0.0, freckle=0.0)
    fx(c, 34, freckle=0.5, i="snap")
    fx(c, 38, blush=0.5)
    fx(c, 44, freckle=0.0)
    antenna_follow(c, 1.1)
    c.event("bubble_grow", 19)
    c.event("proud_bubble_spawn", 31)
    return c


def sad_droop():
    c = Clip("sad_droop", 45, False, 1, "S B M",
             "Slumps (crown 0.92, 6 deg forward), antenna wilts, wet big eyes, film mode 2; holds the last frame",
             hold_last=True)
    stand(c)
    c.k("cog", 0, rot=(0, 0, 0), loc=(0, 0, 0))
    c.k("cog", 34, rot=(6.5, 0, 0), loc=(0, 0, -0.013), i="in")
    c.k("cog", 44, rot=(6.0, 0, 0), loc=(0, 0, -0.012), i="out")
    squash(c, 0, 1.0)
    squash(c, 34, 0.97, i="in")
    squash(c, 44, 0.965)
    c.k("crown", 0, scale=(1, 1, 1), rot=(0, 0, 0))
    c.k("crown", 36, scale=(1.025, 1.025, 0.92), i="in")
    c.k("crown", 40, rot=(4, 2, 0), i="in")
    c.k("crown", 44, scale=(1.025, 1.025, 0.92), rot=(4, 2, 0))
    # wilts mostly sideways: a forward droop foreshortens to nothing from the front
    for b, f, a, r in (("antenna_01", 40, 8, 12), ("antenna_02", 42, 6, 14), ("antenna_03", 44, 5, 13),
                       ("antenna_04", 44, 4, 10)):
        c.k(b, 0, rot=(0, 0, 0)).k(b, 8, rot=(0, 0, 0)).k(b, f, rot=(a, r, 0), i="in")
    arms(c, 0, raise_=0.0)
    arms(c, 36, raise_=-14.0, hand=-6.0, i="in")
    arms(c, 40, hand=-10.0)
    lids(c, 0, up=0.0, low=0.0, shape=0, brow=0.0)
    lids(c, 26, brow=16.0, i="in")
    lids(c, 30, up=0.3, low=0.18, i="in")
    lids(c, 44, up=0.3, low=0.18, brow=16.0)
    gaze(c, 0, 0.0, 0.0, pupil=1.0, wet=0.0)
    gaze(c, 24, wet=0.0)
    gaze(c, 30, pupil=1.35, wet=1.0, i="in")
    gaze(c, 34, 0.05, -0.45, i="in")
    gaze(c, 44, 0.05, -0.45, pupil=1.35, wet=1.0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 14, shape=2, open_=0.05, i="const")
    mouth(c, 26, width=-0.3)
    mouth(c, 30, shape=0, open_=0.0, width=-0.8, i="in")
    mouth(c, 44, width=-0.8)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    film(c, 8, mode=2, cov=0.0, i="const")
    film(c, 36, cov=1.0, bulge=-0.2)
    film(c, 44, cov=1.0, bulge=-0.25)
    antenna_follow(c, 0.4)
    c.event("drip", 40)
    return c


def nudge_knock():
    c = Clip("nudge_knock", 30, False, 1, "L S R",
             "Hops toward the user (scale 1.06), knocks twice on the glass with hand_R, antenna jingles")
    # 5 frames of anticipation, takeoff at 6, apex at 8, landing at 11
    squash(c, 0, 1.0)
    squash(c, 5, 0.9)
    squash(c, 7, 1.1, i="snap")
    squash(c, 11, 0.9, i="snap")
    squash(c, 14, 1.02)
    squash(c, 17, 1.0)
    c.k("crown", 0, scale=(1, 1, 1)).k("crown", 5, scale=(1.04, 1.04, 0.9)).k("crown", 7, scale=(1, 1, 1), i="snap")
    # "toward the user" reads in an orthographic view as growing and leaning in, not as a Y move
    for f, p, rx in ((0, 1.0, 0.0), (6, 1.0, 0.0), (10, 1.06, 5.0), (25, 1.06, 5.0), (29, 1.0, 0.0)):
        c.k("cog", f, scale=(p, p, p), loc=(0, 0, -0.31 * (1 - p)), rot=(rx, 0, 0), layer="near")
    c.k("crown", 0, rot=(0, 0, 0)).k("crown", 12, rot=(4, 0, 0)).k("crown", 25, rot=(4, 0, 0))
    c.k("crown", 30, rot=(0, 0, 0))
    c.k("root", 6, loc=(0, 0, 0), i="out").k("root", 8, loc=(0, 0, 0.04), i="in").k("root", 11, loc=(0, 0, 0))
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 5, w=1.0)
    plant_both(c, 7, w=0.0)
    plant_both(c, 10, w=0.0)
    plant_both(c, 11, w=1.0)
    arm(c, "R", 0, raise_=0.0)
    arm(c, "R", 5, raise_=-10.0)
    c.k("hand_R", 0, lscale=(1.0, 1.0, 1.0))
    back = dict(arm_dir=KNOCK_ARM, hand_dir=KNOCK_HAND, arm_ls=1.7, hand_ls=1.0, slide=(0.0, -0.08, 0.012))
    hit = dict(arm_dir=KNOCK_ARM, hand_dir=KNOCK_HAND, arm_ls=1.8, slide=(0.0, -0.08, 0.012))
    arm_reach(c, "R", 12, **back)
    arm_reach(c, "R", 14, i="in", **back)
    arm_reach(c, "R", 16, hand_ls=(1.25, 1.0, 1.25), i="out", **hit)   # mitten tip flattens on the glass
    arm_reach(c, "R", 18, i="in", **back)
    arm_reach(c, "R", 20, hand_ls=(1.25, 1.0, 1.25), i="out", **hit)
    arm_reach(c, "R", 22, **back)
    arm(c, "R", 28, raise_=0.0)
    c.k("arm_R_01", 28, loc=(0, 0, 0), lscale=(1, 1, 1)).k("hand_R", 28, lscale=(1, 1, 1))
    c.k("arm_R_01", 0, loc=(0, 0, 0), lscale=(1, 1, 1))
    arm(c, "L", 0, raise_=0.0)
    arm(c, "L", 12, raise_=10.0, hand=5.0)
    arm(c, "L", 26, raise_=0.0)
    # each knock leans the body into the glass a little
    for f, a, p in ((14, 0, -1.0), (16, -2.0, 3.5), (18, 0, -0.5), (20, -2.0, 3.5), (22, 0, 0.0), (25, 0, 0.0)):
        c.k("cog", f, rot=(p, a, 0), i="smooth")
    c.k("cog", 0, rot=(0, 0, 0)).k("cog", 13, rot=(0, 0, 0))
    osc(c, "antenna_01", "rot", 1, 6.0, 4, f0=16, f1=28, env=lambda f: max(0.0, 1 - (f - 16) / 12.0))
    osc(c, "antenna_02", "rot", 1, 5.0, 4, f0=17, f1=29, env=lambda f: max(0.0, 1 - (f - 17) / 12.0))
    gaze(c, 0, 0.0, 0.0, pupil=1.0)
    gaze(c, 10, pupil=1.3)
    gaze(c, 27, pupil=1.0)
    lids(c, 0, up=0.0, low=0.0, shape=0, brow=0.0)
    lids(c, 5, up=0.2, low=0.1)
    lids(c, 10, up=0.0, low=0.0, brow=10.0)
    lids(c, 26, brow=10.0)
    lids(c, 30, brow=4.0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 11, width=0.4)
    mouth(c, 15, shape=3, open_=0.3, i="const")
    mouth(c, 24, shape=0, open_=0.0, width=0.3, i="const")
    mouth(c, 30, width=0.0)
    crown_follow(c, 0.6)
    antenna_follow(c, 1.4)
    film(c, 0, cov=0.0, bulge=0.0, mode=0)
    c.event("hop", 6)
    c.event("knock_1", 16)
    c.event("knock_2", 20)
    return c


def surprised_pop():
    c = Clip("surprised_pop", 24, False, 1, "S Q M",
             "Film flashes and pops, 0.08 m jump, wide eyes with small pupils, freckles flash, antenna boing")
    squash_track(c, [(0, 1.0, "out"), (2, 0.92, "out"), (5, 1.16, "ease"), (8, 1.02, "ease"),
                     (11, 1.06, "in"), (12, 1.0, "out"), (15, 0.86, "ease"), (18, 1.04, "ease"),
                     (21, 0.99, "ease"), (24, 1.0, "ease")])
    c.k("root", 2, loc=(0, 0, 0), i="out").k("root", 7, loc=(0, 0, 0.08), i="in").k("root", 12, loc=(0, 0, 0))
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    plant_both(c, 2, w=1.0)
    plant_both(c, 4, w=0.0)
    plant_both(c, 11, w=0.0)
    plant_both(c, 12, w=1.0)
    legs(c, 3, out=0.0)
    legs(c, 7, out=18.0, foot_up=-10.0)
    legs(c, 12, out=0.0, foot_up=0.0)
    arms(c, 0, raise_=0.0, ls=1.0, hls=1.0)
    arms(c, 4, raise_=70.0, hand=25.0, ls=1.4, hls=1.12, i="snap")
    arms(c, 10, raise_=40.0, hand=10.0, ls=1.15, hls=1.05)
    arms(c, 13, raise_=-10.0, hand=-5.0, ls=1.0, hls=1.0, i="snap")
    arms(c, 17, raise_=5.0, hand=2.0, ls=1.0, hls=1.0)
    arms(c, 22, raise_=0.0, hand=0.0, ls=1.0, hls=1.0)
    for f, s in ((0, 1.0), (3, 1.0), (5, 1.18), (9, 0.9), (13, 1.06), (17, 0.98), (21, 1.0)):
        c.k("antenna_01", f, lscale=(1.0, s, 1.0), i="smooth" if 3 <= f < 21 else "ease")
    lids(c, 0, up=0.0, low=0.0, shape=0, brow=0.0)
    lids(c, 2, shape=4, i="const")
    lids(c, 3, brow=12.0, i="snap")
    lids(c, 16, shape=0, i="const")
    lids(c, 20, brow=0.0)
    gaze(c, 0, 0.0, 0.0, pupil=1.0)
    gaze(c, 3, pupil=0.55, i="snap")
    gaze(c, 14, pupil=0.7)
    gaze(c, 20, pupil=1.0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 2, shape=1, open_=0.75, i="const")
    mouth(c, 18, shape=0, open_=0.0, i="const")
    fx(c, 0, freckle=0.0)
    fx(c, 1, freckle=0.0)
    fx(c, 3, freckle=1.0, i="snap")
    fx(c, 12, freckle=0.0)
    film(c, 0, cov=1.0, bulge=0.0, mode=5, i="const")
    film(c, 2, cov=1.0, bulge=0.3, i="const")
    film(c, 3, cov=0.0, bulge=0.0, mode=0, i="const")
    crown_follow(c, 0.8)
    antenna_follow(c, 1.4)
    c.event("film_pop", 2)
    c.event("jump", 3)
    c.event("land", 12)
    return c


def quiet_call_loop():
    c = Clip("quiet_call_loop", 120, True, 2, "L B", "Sits, nub over the mouth, film mode 3, minimal breath")
    sit_pose(c, 0)
    squash(c, 0, 0.96, layer="sit")
    breath(c, 60, 0.006, crown=0.002)
    # "shh": the R nub reaches up in front of the mouth corner, the head nods into it
    arm_reach(c, "R", 0, QUIET_ARM, QUIET_HAND, arm_ls=1.8, hand_ls=1.3, slide=(0.02, -0.08, 0.02))
    c.k("crown", 0, rot=(8, -5, 0))
    osc(c, "antenna_01", "rot", 1, 0.8, 120)
    gaze(c, 0, 0.0, -0.06)
    gaze(c, 60, 0.15, -0.02)
    # open, soft eyes: listening, not sulking (second art review)
    lids(c, 0, up=0.12, low=0.12, shape=0, brow=0.0)
    blink(c, 90, base=0.12)
    mouth(c, 0, shape=6, open_=0.0, width=-0.4)
    film(c, 0, cov=1.0, bulge=0.0, mode=3)
    return c


def focus_loop():
    c = Clip("focus_loop", 180, True, 1, "B", "Sits calm, half lids, 6 s breath, film mode 4, antenna still")
    sit_pose(c, 0)
    squash(c, 0, 0.96, layer="sit")
    squash_track(c, [(0, 1.0, "ease"), (80, 1.01, "ease")], layer="br")
    c.k("crown", 3, loc=(0, 0, 0), layer="br").k("crown", 84, loc=(0, 0, 0.003), layer="br")
    c.k("crown", 0, rot=(2, 0, 0))
    arms(c, 0, raise_=0.0, hand=0.0, layer="br")
    arms(c, 84, raise_=2.0, hand=1.0, layer="br")
    gaze(c, 0, 0.0, -0.12)
    # content, not stoned (second art review): lids a quarter down, the lower lid up, a soft smile
    # and two slow blinks
    lids(c, 0, up=0.25, low=0.2, shape=0, brow=0.0)
    blink(c, 70, base=0.25, dur=9)
    blink(c, 150, base=0.25, dur=9)
    mouth(c, 0, shape=0, open_=0.0, width=0.15)
    fx(c, 0, blush=0.35)
    film(c, 0, cov=1.0, bulge=0.0, mode=4)
    film(c, 80, bulge=0.15)
    return c


def recolor_wash():
    c = Clip("recolor_wash", 48, False, 2, "S M",
             "Film previews the new colours, pops, the wipe runs, a wet-dog shake")
    stand(c)
    squash(c, 0, 1.0)
    squash(c, 10, 1.03)
    squash(c, 14, 1.03)
    squash(c, 15, 0.95, i="snap")
    squash(c, 20, 1.0)
    cheeks(c, 0, 1.0)
    cheeks(c, 10, 1.1)
    cheeks(c, 15, 1.0)
    for f, a, r in ((22, 0, 0), (23, 10, 5), (25, -10, -6), (27, 10, 6), (29, -9, -5), (31, 8, 5), (33, -7, -4),
                    (35, 5, 3), (37, -4, -2), (39, 2, 1), (42, 0, 0)):
        c.k("cog", f, rot=(0, r, a), i="smooth")
    c.k("cog", 0, rot=(0, 0, 0))
    osc(c, "arm_L_01", "rot", 1, -22.0, 4, f0=23, f1=41, env=lambda f: max(0.0, 1 - (f - 23) / 20.0))
    osc(c, "arm_R_01", "rot", 1, 22.0, 4, f0=23, f1=41, env=lambda f: max(0.0, 1 - (f - 23) / 20.0))
    arms(c, 0, raise_=0.0, hand=0.0, layer="shake")
    arms(c, 22, raise_=0.0, hand=0.0, layer="shake")
    arms(c, 24, raise_=8.0, hand=8.0, layer="shake")
    arms(c, 38, raise_=8.0, hand=8.0, layer="shake")
    arms(c, 44, raise_=0.0, hand=0.0, layer="shake")
    crown_follow(c, 0.9)
    antenna_follow(c, 1.5)
    film(c, 0, cov=0.0, bulge=0.0, mode=5, i="const")
    film(c, 12, cov=1.0, bulge=0.2)
    film(c, 14, cov=1.0, i="const")
    film(c, 15, cov=0.0, bulge=0.0, mode=0, i="const")
    gaze(c, 0, 0.0, 0.0, pupil=1.0)
    gaze(c, 4, 0.0, -0.5, pupil=1.2)
    gaze(c, 15, 0.0, 0.0, pupil=0.7, i="snap")
    gaze(c, 22, pupil=1.0)
    lids(c, 0, up=0.0, low=0.0, shape=0, brow=0.0)
    lids(c, 4, brow=4.0)
    lids(c, 15, shape=4, brow=8.0, i="const")
    lids(c, 20, shape=0, i="const")
    lids(c, 21, up=0.0, low=0.0)
    lids(c, 23, up=0.9, low=0.5, i="snap")
    lids(c, 38, up=0.9, low=0.5)
    lids(c, 42, up=0.0, low=0.0, brow=0.0)
    mouth(c, 0, shape=0, open_=0.0, width=0.0)
    mouth(c, 4, shape=1, open_=0.2, i="const")
    mouth(c, 22, shape=6, open_=0.0, width=-0.3, i="const")
    mouth(c, 42, shape=3, open_=0.4, width=0.2, i="const")
    fx(c, 0, blush=0.0)
    fx(c, 42, blush=0.0)
    fx(c, 46, blush=0.3)
    c.event("film_pop", 14)
    c.event("wipe_start", 15)
    c.event("shake", 22)
    return c


import jelly_clips_antics as AN  # noqa: E402  (its clips use the helpers above)
import jelly_clips_idle as ID  # noqa: E402  (its idle scenes, the same)
from jelly_clips_dance import dance_loop  # noqa: E402  (its own file, as the other kinds')

ALL = [idle_breathe, idle_lookaround, walk_waddle, roll_loop, dizzy, sleep_enter, sleep_loop, sleepy_yawn,
       pet_loop, grabbed_kick, grabbed_dangle, fall_tumble, land_bounce, cling_wall_loop, wall_hop_down,
       hang_top_loop, hang_snap_drop, chase_hoop_jump, eat_berry, play_marble, suds_hiccup, think_loop,
       proud_bubble, sad_droop, nudge_knock, surprised_pop, dance_loop, quiet_call_loop, focus_loop,
       recolor_wash] + AN.ANTICS + ID.SCENES

CLIP_NAMES = ["idle_breathe", "idle_lookaround", "walk_waddle", "roll_loop", "dizzy", "sleep_enter",
              "sleep_loop", "sleepy_yawn", "pet_loop", "grabbed_kick", "grabbed_dangle", "fall_tumble",
              "land_bounce", "cling_wall_loop", "wall_hop_down", "hang_top_loop", "hang_snap_drop",
              "chase_hoop_jump", "eat_berry", "play_marble", "suds_hiccup", "think_loop", "proud_bubble",
              "sad_droop", "nudge_knock", "surprised_pop", "dance_loop", "quiet_call_loop", "focus_loop",
              "recolor_wash"] + AN.ANTIC_NAMES + ID.SCENE_NAMES
FRAMES = dict(zip(CLIP_NAMES, [90, 72, 24, 16, 45, 60, 120, 60, 40, 30, 60, 20, 24, 60, 24, 60, 30, 36, 84,
                               120, 48, 90, 54, 45, 30, 24, 240, 120, 180, 48] + AN.ANTIC_FRAMES
                               + ID.SCENE_FRAMES))
P2 = {"idle_lookaround", "dizzy", "sleepy_yawn", "play_marble", "quiet_call_loop", "recolor_wash",
      "idle_stretch", "idle_wave", "idle_sneeze", "idle_peek", "idle_hop", "idle_hum", "idle_trip", "idle_balance",
      "idle_slow_blink", "idle_check_time", "come_back_tada"} | set(ID.SCENE_NAMES)


def lint_first_keys(c):
    """One-shots: a channel first keyed after frame 0 must start from rest (docs/creature.md),
    otherwise its first value would silently hold back to frame 0."""
    from creature_anim import GROUP_DEFAULT
    if c.loop:
        return
    for (bone, layer, group), keys in c.tracks.items():
        for comp in range(3):
            kk = sorted((f, v[comp]) for f, v, _ in keys if v[comp] is not None)
            if kk and kk[0][0] > 0:
                assert abs(kk[0][1] - GROUP_DEFAULT[group]) < 1e-6, \
                    "%s: %s %s %s[%d] first keyed at frame %g with %.3f; key frame 0 explicitly" % (
                        c.name, bone, layer, group, comp, kk[0][0], kk[0][1])


def build_all():
    clips = [fn() for fn in ALL]
    names = [c.name for c in clips]
    assert names == CLIP_NAMES, names
    for c in clips:
        lint_first_keys(c)
        assert c.N == FRAMES[c.name], (c.name, c.N)
        assert (c.priority == 2) == (c.name in P2), c.name
        if c.hold_last:
            last = max(k[0] for lst in c.tracks.values() for k in lst)
            assert last <= c.N - 1, "%s: hold clip keys must stop at N-1" % c.name
    # P1 first, then P2 (authoring and export order); table order inside each group
    return [c for c in clips if c.priority == 1] + [c for c in clips if c.priority == 2]
