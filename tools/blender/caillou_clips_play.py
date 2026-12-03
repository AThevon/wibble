"""Caillou's own acts in the behaviour's antic slots (same lengths, so the behaviour's timing holds; the motion
engine plays them every other time the slot comes, src/motion/director.rs `own_antic_clip`): juggling a
pebble (idle_balance's slot), rolling about for fun (idle_peek's); and the glance at its wrist when a meeting
is near (watch_glance, the MeetingSoon reaction)."""

import math

import caillou_spec as S
from caillou_clips import (BREATHE, CALM, DIM, FLASH, FLICKER, TWINKLE, anchor, arm, arm_to, arms, arms_up,  # noqa: F401
                           blink, flank_root, body, crystal_follow, decay, fx, gaze, geode, hop, jump, leg, legs, lids,
                           limb_follow, mouth, osc, own_clip, plant_both, rattle, reach, rest_face, rock, sit_z,
                           stand, thud, thud_track, tuck)

# ================================================================ the pebble
HIDE = (-0.22, 0.30, 0.27)        # behind its back, out of sight


def pebble(c, f, p, i="ease"):
    """The pebble's centre at `p` (world, at rest), keyed as a move from where it rests inside the shell."""
    r = S.PEBBLE_REST
    c.k("pebble", f, loc=(p[0] - r[0], p[1] - r[1], p[2] - r[2]), i=i)


def held(target, side):
    """Where the pebble sits on a mitten whose centre `arm_to` puts at `target` (authored for the left)."""
    sg = 1.0 if side == "L" else -1.0
    return (sg * target[0], target[1] - 0.012, target[2] + S.HAND_R + S.PEBBLE_R[2] - 0.007)


def hand(c, side, f, target, i="ease", carry=False, bend=-30.0):
    """A mitten to `target` (authored for the left side), cupped; with `carry` the pebble rides on it. The
    short arm's root slides round the flank toward it: forward for a target in front, back for one behind."""
    x, y, z = target
    if y < -0.1:
        root = flank_root(target, z)
    elif y > 0.08:
        root = (0.30, 0.06, 0.30)
    else:
        root = None
    arm_to(c, side, f, target, root=root, bend=bend, i=i)
    if carry:
        pebble(c, f, held(target, side), i=i)


def toss(c, f0, f1, p0, p1, apex, bulge=0.05):
    """The pebble flies from p0 (frame f0) to p1 (frame f1), its arc topping out at `apex` meters up: a
    parabola keyed every frame, bowed `bulge` meters toward the viewer so it clears its face."""
    n = f1 - f0
    top = max(apex, p0[2] + 0.01, p1[2] + 0.01)
    # time of the apex as a fraction: from the rise and the fall under one gravity
    a, b = math.sqrt(top - p0[2]), math.sqrt(top - p1[2])
    u_top = a / (a + b)
    for k in range(n + 1):
        u = k / float(n)
        x = p0[0] + (p1[0] - p0[0]) * u
        y = p0[1] + (p1[1] - p0[1]) * u - bulge * math.sin(math.pi * u)
        if u <= u_top:
            w = u / u_top
            z = top - (top - p0[2]) * (1.0 - w) ** 2
        else:
            w = (u - u_top) / (1.0 - u_top)
            z = top - (top - p1[2]) * w ** 2
        pebble(c, f0 + k, (x, y, z), i="linear")


def idle_juggle():
    c = own_clip("idle_juggle", 90, False, 2, "S B",
                 "A sly look round, and from behind its back it brings out a little pebble; shows it off, tosses it "
                 "from mitten to mitten, its eyes following it; throws it too high, shuffles under it and clonk, it "
                 "lands on its crystals (they flash); dazed, it rubs its crystals while the pebble bounces off behind "
                 "it; looks at you, sheepish, a blush")
    stand(c)
    rest_face(c)
    r = S.PEBBLE_REST
    pebble(c, 0, r)
    body(c, 0, tilt=0.0, turn=0.0, lean=0.0, z=0.0, x=0.0)
    arms(c, 0, raise_=0.0, hand=0.0)
    # a sly look round, a mitten behind its back
    body(c, 6, turn=-8.0, tilt=-3.0)
    body(c, 11, turn=6.0, tilt=2.0)
    body(c, 16, turn=0.0, tilt=0.0)
    pebble(c, 4, r)
    pebble(c, 9, HIDE)
    hand(c, "R", 6, (0.40, 0.04, 0.26))
    hand(c, "R", 10, (0.36, 0.14, 0.27), carry=True)
    hand(c, "R", 13, (0.42, 0.00, 0.30), carry=True)
    hand(c, "R", 16, (0.30, -0.22, 0.31), carry=True)
    hand(c, "R", 19, (0.22, -0.255, 0.33), carry=True)              # there it is
    arm(c, "L", 14, raise_=0.0, hand=0.0)
    hand(c, "L", 19, (0.22, -0.25, 0.30))
    # toss 1: right mitten to left, a small arc
    hand(c, "R", 22, (0.22, -0.25, 0.28), carry=True)              # the wind-up
    hand(c, "R", 24, (0.21, -0.255, 0.35), carry=True, i="snap")
    toss(c, 24, 33, held((0.21, -0.255, 0.35), "R"), held((0.22, -0.255, 0.33), "L"), 0.86)
    hand(c, "R", 28, (0.22, -0.25, 0.30))
    hand(c, "L", 31, (0.22, -0.255, 0.33))
    hand(c, "L", 33, (0.22, -0.255, 0.33), carry=True, i="linear")
    hand(c, "L", 36, (0.22, -0.245, 0.27), carry=True)              # the catch gives
    # toss 2: back, a bit higher
    hand(c, "L", 38, (0.21, -0.255, 0.35), carry=True, i="snap")
    toss(c, 38, 46, held((0.21, -0.255, 0.35), "L"), held((0.22, -0.255, 0.33), "R"), 0.95)
    hand(c, "R", 43, (0.22, -0.255, 0.33))
    hand(c, "R", 46, (0.22, -0.255, 0.33), carry=True, i="linear")
    hand(c, "L", 41, (0.22, -0.25, 0.30))
    # toss 3: too high; it shuffles under it, mittens up, and clonk on its crystals
    hand(c, "R", 48, (0.22, -0.245, 0.27), carry=True)
    hand(c, "R", 50, (0.19, -0.26, 0.38), carry=True, i="snap")
    tip = (0.0, 0.02, 0.84)
    toss(c, 50, 62, held((0.19, -0.26, 0.38), "R"), tip, 1.10)
    arms_up(c, 54, raise_=96.0, hand=20.0, ls=1.3, up=0.08, side="R")
    arms_up(c, 54, raise_=90.0, hand=20.0, ls=1.3, up=0.08, side="L")
    arms_up(c, 60, raise_=110.0, hand=26.0, ls=1.4, up=0.10)
    body(c, 50, tilt=0.0, lean=0.0, x=0.0)
    body(c, 55, tilt=6.0, lean=-6.0, x=0.012)
    body(c, 58, tilt=-5.0, lean=-8.0, x=-0.010)
    body(c, 61, tilt=2.0, lean=-8.0, x=0.0)
    c.plant("L", 50, off=(0, 0, 0))
    c.plant("L", 53, off=(0.015, 0, 0.02), i="out")
    c.plant("L", 55, off=(0.012, 0, 0.0), i="in")
    c.plant("R", 55, off=(0, 0, 0))
    c.plant("R", 57, off=(-0.012, 0, 0.02), i="out")
    c.plant("R", 59, off=(-0.010, 0, 0.0), i="in")
    # CLONK (f62): the shell takes it, the crystals flash, the pebble bounces off behind
    thud_track(c, [(0, 1.0, "ease"), (61, 1.0, "in"), (62, 0.975, "out"), (66, 1.0, "ease")])
    body(c, 63, tilt=0.0, lean=4.0, x=0.0, z=-0.008, i="snap")
    rattle(c, 62, 14, amp=4.5)
    toss(c, 62, 76, tip, (-0.10, 0.34, 0.03), 0.98, bulge=0.0)
    pebble(c, 82, r)
    # dazed: rubs its crystals, wobbles
    arm(c, "L", 64, raise_=20.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0, i="snap")
    arms_up(c, 64, raise_=116.0, hand=-36.0, ls=1.45, up=0.11, side="R")
    for f in (66, 70, 74):
        arms_up(c, f, raise_=124.0, hand=-56.0, ls=1.5, up=0.11, side="R", i="smooth")
        arms_up(c, f + 2, raise_=114.0, hand=-22.0, ls=1.45, up=0.11, side="R", i="smooth")
    arm(c, "R", 82, raise_=0.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    arm(c, "L", 72, raise_=0.0, hand=0.0)
    body(c, 0, turn=0.0, layer="woozy")
    body(c, 62, turn=0.0, layer="woozy")
    osc(c, "cog", "rot", 1, 4.0, 10, f0=64, f1=76, layer="woozy", env=decay(64, 14))
    body(c, 76, turn=0.0, layer="woozy")
    body(c, 70, tilt=-6.0, lean=2.0, z=0.0)
    body(c, 78, tilt=0.0, lean=0.0, turn=-4.0)
    body(c, 86, tilt=2.0, turn=4.0)
    body(c, 90, tilt=0.0, turn=0.0)
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 5, -0.7, 0.0, i="snap")
    gaze(c, 10, 0.7, 0.0, i="snap")
    gaze(c, 17, -0.3, -0.3)
    gaze(c, 20, 0.0, 0.05, i="snap")                  # look what I have
    gaze(c, 24, -0.2, -0.1)
    gaze(c, 28, 0.0, 0.55)
    gaze(c, 33, 0.25, -0.15)
    gaze(c, 38, 0.2, -0.1)
    gaze(c, 42, 0.0, 0.6)
    gaze(c, 46, -0.25, -0.15)
    gaze(c, 50, -0.2, 0.0)
    gaze(c, 55, 0.0, 0.95, pupil=0.85)
    gaze(c, 61, 0.0, 0.9)
    gaze(c, 63, 0.0, 0.0, pupil=1.0, i="snap")
    gaze(c, 80, 0.0, 0.0)
    gaze(c, 82, 0.1, -0.4)
    gaze(c, 86, 0.0, 0.0)
    lids(c, 4, up=0.35, low=0.15, brow=-8.0)                 # sly
    lids(c, 18, up=0.0, low=0.0, brow=0.0)
    lids(c, 20, shape=5, i="const")
    lids(c, 24, shape=0, i="const")
    lids(c, 55, up=0.0, shape=4, brow=12.0, i="const")
    lids(c, 62, up=1.0, shape=2, brow=14.0, i="const")       # clonk
    lids(c, 65, up=0.0, shape=3, brow=0.0, i="const")        # stars
    lids(c, 78, up=0.25, shape=0, brow=10.0, i="const")
    lids(c, 88, up=0.1, brow=6.0)
    mouth(c, 4, shape=0, open_=0.0, width=0.35, i="const")
    mouth(c, 20, shape=3, open_=0.4, width=0.4, i="const")
    mouth(c, 26, shape=0, open_=0.0, width=0.3, i="const")
    mouth(c, 55, shape=1, open_=0.6, i="const")
    mouth(c, 62, shape=6, open_=0.0, width=-0.3, i="const")
    mouth(c, 65, shape=2, open_=0.15, i="const")
    mouth(c, 80, shape=0, open_=0.0, width=0.15, i="const")
    fx(c, 0, light=0.12, blush=0.25)
    fx(c, 20, light=0.5)
    fx(c, 26, light=0.25)
    fx(c, 61, light=0.15)
    fx(c, 62, light=1.0, i="snap")
    fx(c, 70, light=0.3)
    fx(c, 80, blush=0.4)
    fx(c, 84, blush=1.0, light=0.2)
    fx(c, 90, blush=0.7, light=0.15)
    geode(c, 61, bristle=0.0, flicker=0.0, mode=CALM, i="const")
    geode(c, 62, bristle=0.8, flicker=0.7, mode=FLASH, i="snap")
    geode(c, 66, bristle=0.2, mode=FLICKER, i="const")
    geode(c, 74, bristle=0.0, flicker=0.0, mode=CALM, i="const")
    c.event("sparkle", 20)
    c.event("clunk", 62)
    c.event("crystal_flash", 62)
    c.event("sparkle_2", 62)
    c.event("clunk_2", 76)
    limb_follow(c, 0.4)
    crystal_follow(c)
    return c


R_ROLL = 0.30


def _rolled(c, f, x, i="ease", lean=0.0):
    """Tucked in, rolled on its shell to `x` (meters, screen right +): its tilt is the distance over its
    radius, its height the floor under the turned shell."""
    tilt = math.degrees(x / R_ROLL)
    body(c, f, tilt=tilt, lean=lean, x=x, z=sit_z(lean, tilt), i=i)


def idle_roll_fun():
    c = own_clip("idle_roll_fun", 84, False, 2, "S B",
                 "For fun: a gleeful wiggle, it tucks into a pebble and rolls off one way, back the other way and "
                 "back again, faster and faster; pops out onto its feet with a clunk and a puff of dust, way too "
                 "dizzy: eyes spinning, it staggers, wobbles round in circles, shakes its head, grins")
    stand(c)
    rest_face(c)
    body(c, 0, tilt=0.0, lean=0.0, x=0.0, z=0.0)
    body(c, 4, tilt=-4.0, z=0.004)
    body(c, 7, tilt=4.0, z=-0.016)
    plant_both(c, 0, w=1.0, off=(0, 0, 0))
    body(c, 9, tilt=2.0, z=0.0, i="out")
    plant_both(c, 9, w=1.0)
    plant_both(c, 11, w=0.0)
    tuck(c, 0, 0.0)
    tuck(c, 9, 0.0)
    tuck(c, 11, 1.0, i="snap")
    _rolled(c, 12, 0.0, i="in")
    _rolled(c, 22, 0.21)
    _rolled(c, 33, -0.21)
    _rolled(c, 41, 0.10)
    _rolled(c, 44, 0.0, i="in")
    # pops out onto its feet
    tuck(c, 41, 1.0)
    tuck(c, 44, 0.0, i="snap")
    plant_both(c, 41, w=0.0)
    plant_both(c, 44, w=1.0, off=(0, 0, 0), i="in")
    body(c, 44, tilt=0.0, x=0.0, z=0.0, lean=0.0, i="in")
    thud_track(c, [(0, 1.0, "ease"), (44, 1.0, "in"), (45, 0.975, "out"), (49, 1.0, "ease")])
    rattle(c, 45, 10, amp=3.5)
    # dizzy: the stone wobbles round in circles, the feet stagger
    body(c, 0, tilt=0.0, lean=0.0, layer="dizzy")
    body(c, 44, tilt=0.0, lean=0.0, layer="dizzy")
    for k, f in enumerate(range(47, 72, 3)):
        a = 13.0 * (1.0 - (f - 47) / 30.0)
        ang = k * math.pi / 2.0
        body(c, f, tilt=a * math.cos(ang), lean=0.6 * a * math.sin(ang), layer="dizzy", i="smooth")
    body(c, 74, tilt=0.0, lean=0.0, layer="dizzy")
    c.plant("L", 50, off=(0, 0, 0))
    c.plant("L", 53, off=(0.02, 0, 0.02), i="out")
    c.plant("L", 55, off=(0.035, 0, 0.0), i="in")
    c.plant("R", 57, off=(0, 0, 0))
    c.plant("R", 60, off=(0.01, 0, 0.02), i="out")
    c.plant("R", 62, off=(0.02, 0, 0.0), i="in")
    c.plant("L", 64, off=(0.035, 0, 0.0))
    c.plant("L", 67, off=(0.015, 0, 0.02), i="out")
    c.plant("L", 69, off=(0.0, 0, 0.0), i="in")
    c.plant("R", 70, off=(0.02, 0, 0.0))
    c.plant("R", 73, off=(0.01, 0, 0.02), i="out")
    c.plant("R", 75, off=(0.0, 0, 0.0), i="in")
    body(c, 52, x=0.0)
    body(c, 58, x=0.022)
    body(c, 64, x=0.028)
    body(c, 70, x=0.012)
    body(c, 76, x=0.0)
    # a shake of the head
    body(c, 0, turn=0.0, layer="shake")
    body(c, 72, turn=0.0, layer="shake")
    for f, t in ((74, 14.0), (76, -12.0), (78, 7.0), (80, 0.0)):
        body(c, f, turn=t, layer="shake")
    arms(c, 0, raise_=0.0, hand=0.0)
    arms(c, 4, raise_=30.0, hand=20.0)
    arms(c, 7, raise_=-12.0, hand=-8.0)
    arms(c, 46, raise_=70.0, hand=20.0, i="snap")
    arms(c, 52, raise_=40.0, hand=10.0)
    arm(c, "L", 58, raise_=58.0, hand=16.0)
    arm(c, "R", 58, raise_=24.0, hand=4.0)
    arm(c, "L", 64, raise_=22.0, hand=4.0)
    arm(c, "R", 64, raise_=60.0, hand=16.0)
    arms(c, 72, raise_=12.0, hand=0.0)
    arms(c, 82, raise_=0.0, hand=0.0)
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 3, 0.4, 0.1, i="snap")
    gaze(c, 44, 0.0, 0.0)
    lids(c, 2, up=0.0, shape=1, i="const")                  # glee
    lids(c, 10, up=1.0, shape=2, i="const")
    lids(c, 45, up=0.0, shape=3, brow=0.0, i="const")       # spinning eyes
    lids(c, 72, up=1.0, shape=2, brow=8.0, i="const")
    lids(c, 79, up=0.15, shape=0, brow=4.0, i="const")
    lids(c, 84, up=0.0, brow=0.0)
    mouth(c, 2, shape=3, open_=0.5, width=0.4, i="const")
    mouth(c, 12, shape=3, open_=0.7, width=0.3, i="const")  # wheee
    mouth(c, 45, shape=2, open_=0.2, i="const")
    mouth(c, 79, shape=0, open_=0.0, width=0.5, i="const")
    fx(c, 0, light=0.12, blush=0.25)
    fx(c, 3, light=0.4, blush=0.5)
    fx(c, 14, light=0.6)
    fx(c, 44, light=0.3)
    fx(c, 60, light=0.15, blush=0.4)
    geode(c, 3, bristle=0.4, mode=TWINKLE, i="const")
    geode(c, 9, bristle=0.0)
    geode(c, 12, bristle=-1.0, i="snap")
    geode(c, 41, bristle=-1.0)
    geode(c, 46, bristle=0.3, mode=FLICKER, flicker=0.3, i="snap")
    geode(c, 70, bristle=0.0, flicker=0.0, mode=CALM, i="const")
    c.event("push_off", 10)
    c.event("clunk", 44)
    c.event("dust_puff", 44)
    limb_follow(c, 0.7)
    crystal_follow(c)
    return c


def watch_glance():
    c = own_clip("watch_glance", 45, False, 1, "S B",
                 "A meeting soon: it lifts its mitten and glances at its wrist as at a watch, eyes wide, oh!; the "
                 "crystals blink twice like a little clock; a quick nod to you")
    stand(c)
    rest_face(c)
    body(c, 0, tilt=0.0, lean=0.0)
    hand(c, "L", 7, (0.21, -0.285, 0.36), bend=-50.0, i="out")
    hand(c, "L", 26, (0.21, -0.285, 0.36), bend=-50.0)
    arm(c, "L", 36, raise_=0.0, hand=0.0, slide=(0, 0, 0), ls=1.0, hls=1.0)
    body(c, 7, tilt=5.0, lean=5.0)
    body(c, 18, tilt=6.0, lean=6.0)
    body(c, 20, tilt=0.0, lean=-4.0, i="snap")              # oh!
    body(c, 28, tilt=0.0, lean=0.0)
    for f in (30, 35):
        body(c, f, lean=0.0, layer="nod")
        body(c, f + 2, lean=7.0, layer="nod")
    body(c, 0, lean=0.0, layer="nod")
    body(c, 40, lean=0.0, layer="nod")
    gaze(c, 0, 0.0, 0.0)
    gaze(c, 6, 0.45, -0.6, i="snap")
    gaze(c, 19, 0.45, -0.55)
    gaze(c, 21, 0.0, 0.0, i="snap")
    lids(c, 6, up=0.25, low=0.0, brow=-4.0)
    lids(c, 20, up=0.0, shape=4, brow=12.0, i="const")
    lids(c, 30, up=0.05, shape=0, brow=4.0, i="const")
    lids(c, 42, up=0.0, brow=0.0)
    mouth(c, 6, shape=7, i="const")
    mouth(c, 20, shape=1, open_=0.5, i="const")
    mouth(c, 30, shape=0, open_=0.0, width=0.25, i="const")
    fx(c, 0, light=0.12, blush=0.25)
    for f in (10, 15):
        fx(c, f, light=0.12)
        fx(c, f + 1, light=0.8, i="snap")
        fx(c, f + 3, light=0.15)
    fx(c, 20, light=0.6, i="snap")
    fx(c, 40, light=0.15)
    geode(c, 9, mode=CALM, i="const")
    geode(c, 10, mode=FLASH, i="const")
    geode(c, 19, mode=TWINKLE, i="const")
    geode(c, 40, mode=CALM, i="const")
    rattle(c, 20, 8, amp=2.0)
    limb_follow(c, 0.5)
    return c


PLAY = [idle_juggle, idle_roll_fun, watch_glance]
