# Melow

Melow is the fourth kind of wibble: a cool melon in sunglasses ("Super
chill", "Très cool"). One round melon that is its head and body at once, a
curly little stem with a leaf on top (its hair, it flicks it), big
flat-top wayfarers it always wears, about two thirds of its face across, a
retro sunset in their mirror lenses (it lowers them to look over them and
pushes them back up with one finger), eyebrows over the frame so it stays
expressive, a
small relaxed smile, little chunky arms with elbows and four-fingered hands
(finger guns, a shaka, a snap), little legs and long flat feet it strolls
on. This page describes its asset: what the build makes, and the contract
the motion engine and the shaders read. The build is
`tools/blender/build_melow.py` (`tools/blender/README.md`), its constants
`tools/blender/melow_spec.py`, and everything below is also in
`assets/creatures/melow/melow.meta.json`.

## A soft, slow melon

The melon is soft and slow, rounder and smoother than the tiggy: the clips
squash and stretch the cog within 0.88 to 1.12 (`squash.limits`), the feet
kept on the floor. Its upper half rides the crown bone over its middle
(z 0.415): the lower half of `melow_body` rides the cog, the upper half the
crown, blended from z 0.33 to 0.53, so a lean or a tilt of the crown bends
the one round melon, and the runtime's look turns the crown as the jelly's.
Its timing is laid back: long eases in and out, a body that drifts rather
than moves, with crisp little accents on the beat (a snap, a nod, the kick
of a finger gun) so it never looks sluggish. The stem and the leaf follow
through after everything (the clips bake a spring lag down the stem and on
the leaf), and the arms lag the body.

## Its walk

It strolls, nonchalant: the walk of someone super chill and a bit cocky in
no hurry at all (`tools/blender/melow_clips_walk.py`). Its stroll
(`walk_waddle`) is unhurried, a step every 0.67 s at its 0.18 m/s (90 to
the minute, the beat its head nods to): turned a little more into its
travel than the runtime's yaw, laid back, chin up, its face turned back to
you a touch; each shoe lands on its heel, rolls flat and peels off its toe,
toes a little out, planted on the floor while it carries the weight; the
hips sway over the planted foot along its own side to side (across the
screen once turned: about 6 pt from side to side at the desktop's size,
where a sway across its travel would go into the screen's depth and never
show), the top rolled back the other way, with a soft dip after each step
and a lazy rise; the arms hang loose and low and swing lazily against the
steps a beat late along its travel (across the screen), the near one
across in front of the melon, the far one in close by it, showing past it
as it swings ahead, the hands trailing on the way back; the head rides the
step with a small nod, the glasses steady, the stem and the leaf bob after.
It sets off with a little shrug (`walk_start`), stops with its feet coming
together as it turns back square to you, the weight dropping onto its
right hip (the hip out over that foot, the top rolled back, the other leg
loose, its foot flat as the idle that follows has it) and its right hand flat on that hip, the
elbow out (`walk_stop`, or `walk_stop_right` from its other foot: it
settles from wherever it is in its step), turns round with an easy pivot and a look its new
way over its glasses slid down its nose, a brow up, held a beat
(`walk_turn`), and in a hurry jogs easy (`jog`): a light bounding lope, a
float between steps, elbows bent, still cool. It never rolls.

Its feet are placed by a footstep planner: each step is a foothold on the
ground, and while a foot carries the weight its ankle is solved so the shoe
rolls on its sole without slipping (the same sole the floor keeper
samples), while the ground goes by under the clip at the speed the engine
moves it, along its travel as the runtime's 25 degree yaw turns it (25
degrees toward the viewer from +X in the clip). So the stride is the
ground's: the meta's speed at 1x is the speed a planted foot goes back at
(the meta's `gaits` are written from the numbers the clips are planned
with, and `tests/melow_asset.rs` checks a planted foot of the built clips
against them).

## Numbers

- 0.815 m tall with its stem and leaf (the melon 0.71 m), 0.66 m wide,
  0.62 m deep: the jelly's footprint, so its window and pocket fit. No clip
  reaches farther than 0.56 m sideways with the body turned as the runtime
  turns it (25 degrees into a gait's travel and the look's 10): its window
  is 1.2 m wide (the build checks every frame; only the clips at a screen
  edge, the side peek, the wall cling and the top hang, are let off).
- Origin on the ground between its feet; glTF space as the jelly's: Y up,
  facing +Z, its left (`_L`) toward +X.
- Travel (`walk_waddle`): two steps of 0.12 m a 24-frame loop, 0.30 m/s at
  1x (its 0.18 m/s stroll plays it at 0.6x). Its jog is in the meta's
  `gaits` (`jog`, two steps of a third of a metre a 20-frame loop, 1 m/s).

## Parts and materials

| Object | Material | What |
|---|---|---|
| `melow_body` | `M_body` | the melon: masks, COLOR_0, the mouth decal on TEXCOORD_1; shallow ribs (its sutures) in the geometry, a dimple under the stem |
| `melow_arms`, `melow_hands`, `melow_legs` | `M_feet` | the little arms (0.098 m to the elbow, 0.088 m to the wrist, the hands about the melon's lower third), the hands (a palm and four fingers), the legs and the long flat feet (little shoes); the mask atlas for the soles |
| `melow_eye_L`, `melow_eye_R` | `M_eye_L`, `M_eye_R` | lenses the shader draws the eyes on, as the jelly's, behind the sunglasses |
| `melow_brows` | `M_brow` | two little bars over the frame, on `brow_L` and `brow_R` |
| `melow_stem` | `M_stem` | the curly stem, on `stem_01` to `stem_03` |
| `melow_leaf` | `M_leaf` | the leaf, a quiff up and over toward screen left, both faces, on `leaf` |
| `melow_glasses_frame` | `M_glasses_frame` | the frame, in relief: chunky flat-top wayfarers, a rim round each lens with a flat back, a rounded outer edge and a round bevel from its front down into the lens (a deep brow bar on top, 3 cm wide and 2.2 cm deep, swept up at the outer corners; 1.7 cm wide and 1.7 cm deep below), a saddle bridge between the brow bars, a hinge behind each outer top corner and short temples, thin rods 1.2 by 0.7 cm tapering to a rounded tip, from the hinges a little way round the melon's sides, on `glasses` |
| `melow_glasses_lens` | `M_glasses_lens` | the two lenses (17.6 x 11.8 cm, their centres 10.8 cm out), thin and closed, on `glasses` |
| `melow_juice` | `M_prop` | the juice box it sips from (`sip_juice`, and off its tray in `eat_berry`), about its hand's size (6 x 4.4 x 8.6 cm), on the `juice` bone: inside the melon, out of sight, in every other clip |

`M_brow`, `M_stem`, `M_leaf`, `M_glasses_frame`, `M_glasses_lens` and
`M_prop` are read by the asset loader as `MaterialKind::Other`.

## Masks and vertex data

`melow_masks.png` (1024 x 1024, RGBA, non-colour) is one atlas sampled with
TEXCOORD_0: the body in the lower half (its UV0 wraps it round its vertical
axis from (0, 0, 0.42), the seam down its back, the poles under the stem and
the blossom end), the leaf, stem, arms, hands, legs, feet and brows in tiles
of the upper half (`masks.tiles`). Every variant has every channel painted:
its colours decide what shows (a stripe or a net the colour of the rind is
not there).

| Channel | Body | Palette slot |
|---|---|---|
| R | the stripes: 16 dark wavy bands from the stem to the blossom end with ragged edges and a dark cap round each end (a watermelon's); faint on a variant whose stripe is close to its rind | `stripe` |
| G | the cheeks: the blush, times `ctrl_fx.x` | `cheek` |
| B | the netting: a cantaloupe's net of small raised cells, thinned over the face by a long soft gradient (a faint net stays: no patch with an edge) and faded in the dimples (the shader may lift it a little, a ridge) | `net` |
| A | the speckles: tiny pale flecks off the face, the rind mixed 0.32 toward `fixed.speckle` | (derived) |

On the other tiles: the leaf's R is its veins (a darker tone of the leaf),
the feet's B their soles (a lighter tone of the limbs). Where R, B and A are
0 the rind takes its base colour (`rind`). COLOR_0 of the body: R ambient
occlusion, G convexity (the ribs show as creases), B height over the body,
A the face (the rind kept smooth there). COLOR_0 of the limbs, stem, leaf
and brows: (AO, thickness, part id, along): part id 0.125 arms, 0.25 hands,
0.375 legs and feet, 0.625 stem, 0.75 leaf, 0.875 brows; along 0 at the
stem's or the leaf's root to 1 at its tip, and on the hands the finger
(0 the palm, 0.25 thumb, 0.5 index, 0.75 middle, 1 pinky). The frame's
COLOR_0.b tells its parts apart (0 the rims, 0.5 the bridge, 1 the hinges and the temples);
the juice box's G is its straw and B its label band.

## The sunglasses and the eyes

The glasses are real geometry on their own bone, `glasses`, a child of the
crown. They are big: about two thirds of the face across (0.43 m on a
0.66 m melon), so they read at desktop size as a pair of shades and not
two dark dots. The lenses' back is a smooth bowl fitted to the rind
behind them (a little flatter than it), at least 20 mm in front of it,
so they wrap round the round face; the lenses sit in the frame, 5 to 10 mm
behind its front and 8 mm in front of its back (the frame's back 12 mm
off the rind at its nearest), so it reads as a frame in relief, set off
the face, with a shadow under it, and not as a sticker on the rind. Its
section is a flat back, a rounded outer edge and a round bevel down to
each lens that catches the light round it; the bridge is a saddle of the
same section between the brow bars. From a hinge behind each outer top
corner (a little barrel no taller than the temple) a temple, a thin rod
(1.2 by 0.7 cm, tapering to 58 percent, its tip rounded), runs a little way
back round the melon's side in one easy curve, no elbow at the hinge,
dropping 1.8 cm, and stops at 61 degrees round from the front: short of
the melon's outline from the front, so it never sticks out of it (they
once ran to 79 degrees, flat bars 1.7 cm tall 4 cm off the rind, and read
as a spider's legs). It keeps to the rind's smooth curve (its ribs left
out, they would kink it), as near it as it can be: 4 mm at least, and as
far off as it must be that the glasses pushed up, lowered all the way and
cocked never put it in the rind (the build shapes it for that,
`melow_geo.temple_path`): 2 to 2.7 cm, about what the frame's back stands
off at the hinge. The bone's head is mid-melon
(0, 0.03, 0.548 in Blender space). Lowering them is a small turn round a
point inside the melon, `slide_centre` (0, 0.15, 0.47), so the frame
follows the face down rather than swinging into it (down 1 = 4.5 degrees
about world X), and a slide straight down that takes the brow bar as low
as 9 degrees of turn alone would (about 7 cm in all, `down_m`), with a
slide of 26 mm toward the viewer (`forward_m`: 21 mm before the frame
grew its temples and hinges, 32 mm while its long temples and tall hinges
set it) that keeps every part of them, the hinges and the temples too,
3.5 mm off the rind, cocked or not (the build computes both slides: the
rims set it, and the temples are shaped round it, `melow_geo.rims_fwd`). Cocked (a sneeze, a jolt, dizzy) they turn at
most 6 degrees about world Y (`GLASSES_TILT_MAX`): the temples and the
slide are made to clear the rind that far too, on or lowered (they were
cocked up to 14 degrees; a temple on the low side then went into the
rind). The frame wraps round the round face, so a big
turn would drop its middle well below its ends and fold it into a V at
the bridge; turned this little it stays one rigid piece, its ends a few
millimetres higher than its middle. The
clips key it on the bone as that turn about its head and a loc, eased
out (`glasses_down`: half way is two thirds of the way, so a little
lowering already shows the eyes over the deep brow bar). Lowered all the
way the brow bar crosses the middle of the eyes and the eyes look over
it; half way the tops of the eyes show. Its sneeze jolts them down with a
short bow (6 degrees and the head 3, the squash doing the jolt), not one that tips the wrapped
frame far over. Clips that take the glasses off key the bone frame by frame
to follow a hand (`idle_trip`, `shades_polish`). Their temples are rigid
and open (all of the frame rides the one bone), so off its face the
glasses turn over forward, the temples swung up over its head, where they
clear it, never down through its face
or round through its sides: `idle_trip` sends them up in one full flip
(down in front of it and back up) to come down upright just over its face,
where a hand catches them by the bridge and slides them back on;
`shades_polish` turns them on round in its hand until the temples point at
you, upside down, and back the same way to go on
(`melow_clips.glasses_at` keys them off its face by the bridge).
A sneeze only jolts them down its nose, crooked, and a finger pushes them
back up (`idle_sneeze`).

The eyes are the jelly's lenses with the jelly's face channels, sitting
behind the lenses, high behind them (their middle 3.4 cm over the lenses'):
hidden while the glasses are on (the lenses are opaque at
`ctrl_glasses.y` 0), seen over the frame when they are lowered, or faintly
through the lenses as `ctrl_glasses.y` rises. The lenses' UV0 runs 0..1
over each lens (u toward screen right, v up) for the sunset's horizon and
the bars of light; UV1 is (x, z - 0.526) meters across both, so a sweep of
light runs along x over both lenses at once (from 0.28 m out on one side
to 0.28 m on the other: `LENS_REACH` in `melow.metal`, a test keeps it the
lenses' reach in `melow_spec.py`).

The lenses are mirror shades with a retro sunset in them (`lens_fragment`):
over a crisp horizon a little under each lens's middle, the sky runs from
gold through the sunset's colour (`fixed.lens_sky`), coral and pink up into
the deep glass (`fixed.lens`) under the brow bar; under it the sea, the
deep glass with three ripples of the sun thinning down; a thin line of gold
on the horizon; two crisp bars of light across each lens's upper corner
toward the light. The reflection follows the head's normal, so the horizon
slides as it nods and turns. At desktop size that reads as a warm band
across a pair of dark shades, the same sunset as its welcome egg.

Back from hiding, its "coucou" (docs/creature.md, "Back") would hide
behind the glasses, so the engine lowers them for it (`motion::shades`,
from the meta's `glasses.lowered` and `brows`, as the clips key them): from
0.12 s they slide all the way down its nose in 0.3 s and the brows go up
(12 mm), so its "^ ^" shows over the frame as it comes up, then its eyes
open on you over it; at 1.32 s they go back up in 0.2 s, the head tossed
back a touch (5 degrees) as they reach the top, a ting there, the brows
down after them. Its grin is wider meanwhile (`ctrl_mouth.z` 0.7). A ta-da
or a new hide sooner sends them up at once. Its "^" is drawn high on the
lens and bold, in its brows' tone (deep on a pale rind, cream on a dark
one), so it reads over the lowered frame.

## Data bones

The jelly's names and meanings, so the face and the gaze work unchanged:
`ctrl_gaze`, `ctrl_lid_L`, `ctrl_lid_R`, `ctrl_mouth` and `ctrl_fx`. There is
no `ctrl_film`. What changes:

- `ctrl_mouth.x` keeps the jelly's eight shapes (0 to 7, no 8). Melow's
  smile (0) is small and relaxed, a touch higher at its left corner (screen
  right); the pout (7) is its lips round a straw.
- `ctrl_fx.y`, the jelly's freckles, is a cool glossy sheen over the rind
  (0..1 a level, 1.x a sweep of light across it, the fraction its phase);
  `ctrl_fx.z` is unused.

One bone is new, `ctrl_glasses`: x the lenses' glint, 0..1 (the sunset
in them brightens; the clips key no more than 1: the "ting", a streak of
light sweeping across both lenses, is the motion engine's, played on a
clip's `ting` event, since a value past 1 blended between two clips or two
frames would stop it half way), y see-through, 0..1
(0 the lenses dark and the eyes hidden; toward 1 the eyes show faintly
through them: a surprise, a wink, a happy pat), z unused.

The brows, the stem, the leaf and the fingers are real bones the clips key
(no ctrl): `brow_L`, `brow_R` move up the face (`brows.raise_m`, 12 mm) and
tilt about world Y (the inner end up, worried; down, cool or cross); the
stem's three bones bow and wind its curl; the leaf lifts, swings and rolls.

## Bones and sockets

`root`, `cog` (the lower half), `crown` (the upper half) with `stem_01`
to `stem_03` (connected), `leaf` (off `stem_01`), `eye_L`, `eye_R`,
`brow_L`, `brow_R` and `glasses`; `arm_L_01` (shoulder to elbow),
`arm_L_02` (elbow to wrist), `hand_L` with `thumb_L`, `index_L`,
`middle_L`, `pinky_L`, and the same on the right; `leg_L`, `foot_L`,
`leg_R`, `foot_R`; `juice` (under the cog); `toy` (under the root, no
mesh: where its own play has its toy, "Its play"); and the six data bones. No
belly bar, pillars, hole, film, antenna, ears or tail: the layers that move
them have nothing to move.

The arms are aimed by two-bone IK in the build (`melow_clips.arm_to`, an
elbow toward a pole), their shoulders sliding round the rind (the root of
each arm is under it), so the hands reach the glasses, the back of its head
and the juice box ("Its arms"). A build pass keeps the arms out of the rind
(`melow_clips.keep_hands_out`: a turn of the upper arm about the shoulder
wherever a palm, a finger, the forearm or the elbow end of the upper arm
would go into it, composed into the baked keys, and wherever a palm or a
finger would go into a lens; never swinging an arm out past 0.52 m, its
window, nor farther than its keys had it). The meta's `fingers.poses` lists the hand shapes the
clips key (open, spread, relaxed, rest, fist, gun, shaka, point, snap_ready,
snap, peace, hold, pinch, rock) as each finger's curl and spread.

## Its arms

Little arms on a big round melon read only where they show: from the
front and in three quarters, at the desktop's size.

- **The shoulders** sit on its sides 15 degrees forward of the melon's
  widest line, 16 mm under the rind at z 0.43 (`ARM_ROOT`), so the root
  of each arm rounds out of the rind as a little shoulder and a swing reads
  in front of the melon and beside it. At rest the arm hangs out and a
  little forward (`ARM_DIR`), its upper half clear of the rind from the
  front. (They were on the widest line, 3 cm under the rind, the arm
  hanging along it: its upper half hidden, each arm seemed to come out
  from behind the melon, and a swing back slid behind it.)
- **The elbows** bend toward a pole out to its side and down, a little
  back (`arm_to`'s default), never behind the melon where they would
  vanish; the far arm in three quarters shows past it as it swings.
- **A hand on its hip** (its rest pose's right hand, `hand_on_hip`) rests
  flat on the rind low on its side, 20 degrees toward the front at 30 cm
  up, the back of the hand out, the fingers on along the forearm's way (no
  bend at the wrist), down and forward round the melon, nearly flat
  (`rest`: curled 8 to 16 degrees, as the rind curves away), the elbow out
  and back: an arm akimbo, its weight on that hip. (The hand used to hang
  7 cm off the rind under a straight arm, cocked up at the wrist: it read
  as a broken wrist.)
- **To its glasses** (`push_glasses`) the shoulder slides round onto its
  cheek, 60 degrees toward the front, the elbow drops in front of it (not
  out to its side: the arm lay along its face, the forearm sunk in the
  cheek) and the hand comes up from in front, the fingers turned back to
  the bridge, the palm well off the lenses (it lay on a lens).
- **Between two keys** the arm moves as an arm (`melow_clips.arm_bake`):
  each key pose of the main layer is read as the shoulder, the wrist's way
  and reach round the shoulder, the elbow's pole, each bone's roll off the
  bend, the hand's twist about the forearm and the bend of its wrist; those
  are eased between the keys as the keys say (round the shoulder on a great
  circle, by way of out to its side when two ways are far apart; the pole
  carried along with the wrist's way and turned about it the same way round
  all along; the twist as an angle; an arm swung quickly more than a
  quarter turn round folds at the elbow on the way, never swept round at
  full stretch), and the arm is solved again every frame. Eased euler by euler, an in-between was no pose an arm takes: the
  upper arm rolled about itself, the elbow swung round through the melon,
  the hand whirled.
- **In the engine** two clips' arms blend the same way
  (`src/motion/arms.rs`, the meta's `arms`: its chains and the melon as an
  ellipsoid): bone by bone, a short fade between a hand behind its head and
  one on its hip flipped the elbow and twisted the forearm in a frame or
  two; as arms, the wrist swings round the shoulder, kept out of the melon
  (no deeper than the deeper of the two poses has it). Two ways of the
  wrist far apart (more than about 110 degrees: a hand behind its head and
  one by its side) swing by way of a pose in front of the shoulder and out
  to its side, at the height between the two, the elbow bent a little more
  and dropped: a hand behind its head comes down over its shoulder (on the
  great circle it went round behind the melon, the far arm vanishing, the
  near one flung out). It fades into its brace and into clamping its
  glasses on over 0.3 s (its arms come from behind its head when it is
  held; in 0.2 s it read as a pop), and a hand at its glasses holds on
  there: the springs that let the jelly's nubs lag let it go over 0.3 s as
  the hand comes within 16 cm of the bridge (they swung the clamping hand
  down onto its cheek when it was yanked up). A melow never plays
  the jelly's procedural scratch (a nub swung up to its side: on a real arm,
  an arm flung out for nothing); it shifts its weight instead.
- **A hand behind it** is meant only round the frames a clip keys one there
  (`melow_clips.BEHIND`: behind its head as it lounges, held or asleep,
  behind its back with a juice box, any IK target behind the melon); a hand
  on its hip is from the side.

Its build checks every frame of every clip (`melow_preview.motion_check`):
its arms against the posed melon, as spheres along its bones (the palm,
three along each finger, seven along the forearm, the outer quarter of the
upper arm, whose root is under the rind on purpose): a palm may press 12 mm
into the rind and a finger 10 mm (a hand resting on its hip, a slap on its
belly), a forearm or an elbow 4 mm (the tube's facets), no more; its
glasses (the frame, the hinges, the temples and the lenses) never nearer
the rind than 2 mm, on its face, lowered, flying or in its hand; and no
palm or finger in a lens (one may touch it, 6 mm into its sphere at most:
a finger's middle stays out of the glass; a fingertip on the bridge,
fingers on the frame are meant, the frame is not checked against the
hands). Each failure names the clip, the frame, the part and how deep.
Also:
no palm deeper than 3 cm into the rind (the engine's measure: its centre
and its thickness), no palm more than 10 cm behind the melon's middle away from those
frames, no elbow whose bend turns more than 60 degrees from one frame to the
next (bent at least 25 degrees) and no hand that turns more than 75 degrees
in a frame; `tests/melow_arms.rs` drives the engine through its walk, jog,
turns and stops, held, thrown, asleep and woken, its antics, the pointer's
play, the music, a petting, a remark and a long rest, and checks the same
on every frame, across its blends.

The jelly's nine sockets in Melow's places, and two more: `socket_grab` on
`stem_01` just over the melon (it is picked up by its stem),
`socket_cling_top` at the top of the stem's curl on `stem_03` (it hangs
from the top edge by its stem hooked over it: `hang_top_loop` keeps the
curl there, and the runtime raises it until that point is on the edge),
`socket_bubble` over the stem, the cling sockets on its sides at its widest,
the hands at the palms, the mouth and the speech point as the jelly's,
`socket_glasses` at the bridge (where a ting's star shines),
`socket_leaf_tip` on `leaf` and `socket_toy` on `toy` (the toy's centre in
its play's clips, at the origin in every other).

The meta's `stem` gives the spring the clips bake the stem's and the leaf's
follow-through with (3.4 Hz and 0.30, the leaf 2.7 Hz and 0.28), for a
runtime sway to match.

## Clips

All 45 of the jelly's clips, with the same names, lengths, loops, layers and
events (the behaviour times the antics and the swap by them), acted as a
cool melon, 31 of its own, and the 11 of its play with its toys ("Its
play"). `fall_brace`, `wake_up` and `watch_glance`
keep the names the engine already plays where an asset has them, so it
braces for the floor, wakes and glances at its wrist with no engine change;
it has none of the other kinds' own clips. The others want the engine to
learn their names (the meta's `director_slots` proposes where each plays):

| Clip | Frames | What |
|---|---|---|
| `walk_start` | 36 | Sets off from a standstill as the behaviour eases into its stroll (the ground under it going by as fast): square to you, a little shrug (the shoulders up, the hand off its hip, the head down a touch), the near foot steps out as the melon turns into its travel, the far foot swings through, and it lands in the stroll's first frame |
| `jog` | 20 loop | In a hurry, an easy jog toward +X, still cool (two bounding steps of a third of a metre, 1 m/s at 1x): a light lope off each foot, a float between, the feet planted while they push; laid back a little and turned into its travel, the elbows bent and the arms swinging loose against the legs, the head riding the bounce, the leaf flapping after |
| `walk_stop` | 36 | Out of the stroll's first frame, standing: the back foot comes through and sets down by the other, the front one shifts in beside it as the melon turns back square to you; the weight drops onto its right hip with a little dip, the hip out over that foot and the top rolled back, the other leg loose, its foot flat as its idle has it, the right hand flat on its hip, the elbow out, a slow nod |
| `walk_stop_right` | 36 | The same stop out of the stroll's frame 12 (its right foot just down): the left foot comes through and sets down loose, the right shifts in square under it and takes the weight |
| `walk_turn` | 30 | Turns round under way with an easy pivot: up on the balls of its feet it swivels square to you (the runtime flips its facing there, so the flip never shows), then a look its new way over its glasses slid down its nose (the chin dipped, a brow up, the eyes over the frame, held a beat), the near foot steps out into the stroll as the melon turns into its travel, the glasses pushed back up, and it lands in the stroll's first frame |
| `grabbed_chill` | 60 loop | Held and fine with it: hands behind its head, legs crossed and swinging, then one hand comes out for a lazy 'carry on' flick of the fingers, a nod, and back behind its head |
| `grabbed_spin_grab_glasses` | 36 loop | Spun round fast: one hand clamps its glasses on, the other arm and the legs fly out, the leaf flapping, the brows up over a stiff little smile |
| `land_cool` | 48 | A hard landing (impact) taken cool, like a skater off a ramp, out of fall_brace's hand on its glasses: a deep squash, turned three quarters, one hand low ahead and the other arm out level behind, the glasses slip all the way down its nose with a little bounce, its eyes over them; a beat; the hand comes up beside its face, one finger finds the bridge from the side and pushes them back up (glasses_push), a ting, a nod |
| `fall_brace` | 8 | The floor rushing up: a hand holds its glasses on, the other arm out, the feet reaching down, the brows up (holds its last frame) |
| `wake_up` | 84 | Wakes from sleep_loop's lounge: a snort that jolts it, its eyes open over the slipped glasses, a blink; a yawning stretch, both arms up out of behind its head, legs out and toes pointed; still lying back, a finger pushes the glasses up (glasses_push), the other hand back behind its head; it rocks up onto its feet with a little hop and a cool nod, into the idle's arms |
| `finger_guns` | 40 | Double finger guns at the pointer: a lean in, both hands up, fire (pew) twice with a kick of the wrists, a ting across the lenses; it blows on a fingertip and holsters them |
| `shaka` | 60 | A lazy shaka at the pointer: it turns to it easy, the hand comes up slow, thumb and pinky out, a few loose wiggles of the wrist, a slow nod, an easy grin and a brow up; the hand drifts back down |
| `lazy_high_five` | 40 | A lazy high five with the pointer up toward +X: the hand floats up, palm out; the pointer meets it (high_five), a little bounce of the hand; it shakes it out |
| `snap_nod` | 66 | Nods along to a beat only it hears, snapping with one hand then the other (finger_snap), eyes shut behind the shades, a shoulder roll and a toe tap; it opens its eyes, a slow 'yeah' nod and a smile |
| `watch_glance` | 45 | A meeting soon: a finger draws its glasses down its nose, it lifts its wrist and checks it as a watch, its eyes over the frame, a brow going up; unbothered, it lowers the wrist slowly and pushes the glasses back up with one finger (glasses_push) |
| `hands_behind_head` | 90 | Kicks back where it stands: hands behind its head, leaning back, one foot crossed over the other, a long contented sigh, a lazy brow, a slow look round |
| `sleep_lounge` | 90 | Stirs in its lounge: a hand scratches its rind lazily, a mumble, the legs cross the other way, a snore (starts and ends in sleep_loop's pose) |
| `glasses_peek` | 54 | Hooks a finger on the bridge and lowers its glasses to give you a long look over the frame, one brow up, a slow smirk; a wink, and it slides them back up (glasses_push) |
| `leaf_flick` | 36 | A hair flick: a toss of its head and the leaf flips up and over, then it smooths it back with its palm: still got it |
| `yawn_stretch_cool` | 75 | A big yawn that turns into a stretch, both arms up and wide; it lets them fall into hands behind its head with a satisfied smirk |
| `sunbathe` | 120 | Catches some rays: sits back on its hands, face up, the legs stretched out and crossed; the lenses glint and the rind gleams, a long sigh; then it sits up |
| `slow_dance` | 120 | A slow groove, eyes shut: the hips sway wide, the arms roll in a slow wave, a lazy turn one way and back, five times; it ends with a little snap (finger_snap) and a smile |
| `air_guitar` | 78 | Air guitar: the left hand up on the neck, the right strumming at its belly (strum), the head banging slow; a quick windmill strum up high, a ting, and it holds the pose |
| `sip_juice` | 90 | Pulls a little juice box from behind its back, sips from the straw (sip), an 'ahh', an approving nod at the box; one more sip: empty, a long slurp with the cheeks sucked in (sip_2); it holds the box out and peers at it over its glasses, a little shake, a shrug, tucks it away and pushes the glasses back up with its other hand (glasses_push) |
| `moonwalk_lap` | 84 | A moonwalk lap: a pop of the shoulders and it turns its side to you, its face still yours; it slides back four steps, one foot up on its toe while the other slides flat behind it, swapping on the beat, the head nodding it, the arms loose; a smooth spin on the spot, a glide home leaning into it; square to you again it slides its glasses up a touch with one finger (glasses_push), a ting, and leans back |
| `remark_cool` | 36 | A remark said: chin up to glance at its bubble over the frame of its glasses, a brow up; a lazy nod at you and a little point of the finger: 'you know it' |
| `shades_polish` | 152 | Takes its shades off by the bridge, turning them over in its hand as they come off (the temples swing up over its head and round to point at you), its eyes bare and blinking at the light; a huff on the lenses, wiped clean in slow circles by the fingertips of its other hand, held out at arm's length and looked over (a glint, ting): spotless; turned back over in front of its face and slid back on, a finger pushes them home (glasses_push), a smug nod |
| `belly_bongos` | 120 | Bongos on its own belly, eyes shut, lips pursed: lazy slaps one hand then the other, the melon jiggling under each, the head bobbing, a toe tapping; a quick fill, ba-dum, and a cymbal flick of the right hand up by its head (finger_snap): tss; one eye opens on you |
| `doze_catch` | 150 | Nods off standing: the lids sink, the head dips and comes back, then lolls to its side for good, the hands slide off its hip, the glasses slip down its nose, the leaf droops, a snore; it jolts awake, eyes wide over the frame, the leaf flicked up; a look one way and the other (nobody saw), a finger pushes the glasses home (glasses_push, a ting), a slow nod: meant that |
| `air_coin_flip` | 126 | A coin trick with nothing: a coin rolled over its knuckles on its palm out to its side, cocked on its thumb and flicked up (tap); its eyes follow it up, then it looks at you instead and catches it blind, slaps it onto the back of its other hand (tap), peeks under: heads, a brow up, a slow nod |
| `nail_buff` | 114 | Blows on its fingertips, buffs them on its rind with a few lazy strokes, whistling, looking away; holds the hand out beside it, the fingers curled, to admire them: they gleam (tap) and the gleam crosses its lenses, a brow up, a pleased smirk |
| `cloud_gaze` | 165 | Draws its glasses down and looks up at the sky over them, following a cloud drifting across; a brow up, it sees a shape and traces it in the air with a lazy finger, a round and a little curl on top: a melon; a chuckle, the glasses pushed back up (glasses_push) |

### The jelly's clips, as Melow

Every one of them is re-acted, a few worth naming: its everyday travel
(`walk_waddle`) is its nonchalant stroll ("Its walk"); it sleeps lounging back as on a deck
chair, reclined toward screen left in the screen plane (a silhouette that
reads at any size), its face turned a little to you, hands behind its head
with the elbows out, legs stretched out to screen right and crossed at the
ankles, the glasses slid down a little over its shut eyes (`sleep_enter`,
`sleep_loop`, a tiny snore at each breath); held (`grabbed_kick`,
`grabbed_dangle`) it hangs by its stem, settles its hands behind its head
and crosses its legs at the ankles, swinging them together: carry on; falling (`fall_tumble`) it holds its glasses
on with one hand; it lands (`land_bounce`) soft as a skater, letting go of
its glasses, and smooths its leaf; it rolls (`roll_loop`) holding its glasses on (the
engine never plays it: in a hurry it jogs); on a wall it leans as
at a party, a hand flat on the wall and the other on its hip, and glances
down over its lowered glasses; it hangs from the top
edge by its stem, swinging lazily, whistling; its ta-da (`come_back_tada`)
is one hand behind its head and a finger gun with a ting; Done
(`proud_bubble`) is a slow celebration, eyes shut and smiling: it raises
the roof twice, lazily, the hips swaying under it, then a crisp snap by
its shoulder (finger_snap) and a finger gun at you with a ting and a wink
(no jelly's soap bubble: the engine spawns none for it);
a meeting soon (`idle_check_time`) has a finger draw its glasses down its
nose to check its wrist over the frame, a brow up, a look at you and back,
a slow shrug, and the glasses pushed back up with a ting; a sneeze jolts
its glasses down its nose, crooked, and a finger pushes them back up
(`idle_sneeze`); its snack (`eat_berry`) takes a juice box off its tray
with the hand on the tray's side, peers at it over its glasses, sips it
through the straw, tucks the empty box behind its back and burps behind its
fist; its dance (`dance_loop`) is a phrase of its own ("Its dance"); it
trips gliding, catches the
glasses mid-air and leans on an invisible wall as if it meant it
(`idle_trip`); it surfs (`idle_balance`) and ends with a shaka; it burrows
(`hide_burrow`) timed to the behaviour's crouch, hop and plunge: a salute off
its brow in the crouch, a lazy hop with its hands laced behind its head,
then straight down like an elevator, legs together, the leaf last, and
peeks (`peek_loop`, 0.31 m up in the floor) leaf and shades first: the leaf
up like a periscope, turning to look round, its brows and the top of its
shades (slid a little down its nose), its eyes over them when it rises, its
fingers drumming on the floor's edge. Round a side edge (`peek_side_loop`)
the leaf comes first, perked up and leaning out past it, then one eye over
the lowered frame.

Events: the jelly's names where they fit (`impact`, `dust_puff`, `snore`,
`sparkle`, `tap`, `drop`...) and its own (the meta lists them):
`finger_snap`, `ting`, `glasses_push`, `sip`, `strum`, `pew`, `high_five`.

Every grounded clip keeps its body and its feet over the floor (the build's
floor keeper lifts the cog where an in-between would sink it, planted feet
stay flat until they let go), its hands out of its rind, and the juice box
hidden but in `sip_juice`.

## Its dance

When music plays it dances lazy and laconic, never indifferent: the others
dance on every beat, the melow on one beat in two (half time), unhurried,
nothing snapping into place but its fingers. Its slow dance opens the
music once (`slow_dance`, `Director::groove`), then `dance_loop`, a phrase
of its own, four bars at 120 bpm (240 frames, 15 a beat;
`tools/blender/melow_clips_dance.py`), played at the tempo (`dance_speed`).
The engine counts a beat every 15 frames of the clip whatever its length
and spins it over the last bar (`dance_turns`): a melow's spin is lazy
(`body.rs`, `LAZY_SPIN`, chosen there for a kind whose library has a
`slow_dance`): a half beat leaning back, then let round slowly over nearly
two beats (beat 15 to the last quarter of 16), eased in and out, where the
jelly whips round on the last beat. The phrase and the spin share one
clock, so the clip acts the spin and lands it on its frame 0. The step and
the snap hit the beat; the crown leans on 4 frames after the body, the
arms after it, the stem and the leaf after everything, and its head keeps
the pulse with a nod on every beat.

| Beats | What |
|---|---|
| 1 | Lands out of the turn stepping out to its left, its hands coming down from its head |
| 1 to 8 | The groove: a step out to one side every two beats, the melon leaning 12 degrees over it and 6 cm aside, the crown leaning on after it (its glasses tilt with it), a dip; the other foot touches in beside it on its toe on the next beat while the hand on the far side snaps out by its head (`finger_snap`, a note floats up), the brows going up with it and the lips pursed; the arm on the step's side swings out loose. Eyes shut behind the shades, a small grin |
| 7, 8 | The snapping arm rolls out in a slow wave to its side first, the wrist leading, the head following the hand, and up into the snap |
| 9, 10 | The glide: both feet slide to its left without lifting (one on its toe, then the other), 11 cm, the hips leading and the top trailing, leaning back, one hand on its hip, the other out flat smoothing the air; the melon still dips on every beat (3 cm, squashed a little) and nods, the pulse going on under the glide, the look and the lacing up |
| 11 | Stops; a finger on the outer corner of the frame draws its glasses down its nose, the hand out beside the frame, off the lenses: a look at you over the frame, a brow up, a smirk |
| 12 | A small nod up to you, and the glasses pushed back up by the same corner (`glasses_push`, a `ting`) |
| 13, 14 | One more step out, to its right, and the touch; its hands go up and lace behind the top of its head, the shoulders slid up its sides and the elbows out wide past its outline like a hammock's ends (the pose reads from the front), and it leans back into them |
| 15, 16 | Turned round lying back in its hands, its ankles crossed, as in a hammock; coming round it lets go of its head |

Its window keeps every part in (no frame touches its edges in the reel's
`dance` shot); the build's per-frame check keeps it inside `REACH_MAX`
(0.56 m), its soles on the floor (a shoe stepped out rolls onto its inner
edge as the leg slants: its target is raised 11 mm so that edge stays on
the floor) and its hands out of its rind with no whirl.

## Colours

Four variants, `honeydew` the default:

| Variant | rind | stripe | net | cheek | limb | stem | leaf | frame | iris |
|---|---|---|---|---|---|---|---|---|---|
| Honeydew (Melon miel) | `#CFE5A2` | `#C4DD95` | `#CFE5A2` | `#EDC79C` | `#4F8A3A` | `#6B5B34` | `#5FA046` | `#1E2233` | `#4E7A3A` |
| Watermelon (Pastèque) | `#3E8A44` | `#1C4F27` | `#3E8A44` | `#FF6F7D` | `#A8D46F` | `#6A5530` | `#4E9C3B` | `#E5333F` | `#3B2A22` |
| Cantaloupe (Cantaloup) | `#D9A86F` | `#CDA46C` | `#F4E4C4` | `#FF9468` | `#5E9440` | `#7A6034` | `#5D9A3F` | `#1E9C96` | `#6A4A2A` |
| Canary (Melon jaune) | `#F6D13A` | `#EEC531` | `#F6D13A` | `#FF9C7E` | `#4F9A3E` | `#6E5A2C` | `#58A442` | `#5B3FA8` | `#3E6FA8` |

Each frame is its rind's foil: honeydew is smooth with a pale flesh-tone
blush and a classic near-black navy frame, watermelon wears its dark
stripes and a red frame (its flesh), cantaloupe its pale net and a teal
frame (its complement), canary is a smooth bright yellow in a violet frame
(its complement). Fixed colours (the meta's `palette.fixed`): the lenses'
deep glass `#221A3E` mirroring a sunset `#FF8A4C`, the speckles' white, the
pupil, the eye white, the mouth's inside, the juice box (`#FF8A3D`, its
label `#FFF4E0`, its straw `#FF5A6A`).

The meta's `palette.app_slots` maps them onto the app's eight `Palette`
slots and `Variant::extra`: `body` the rind, `freckle` the stripes,
`lining` the net, `cheek` the blush, `feet` the limbs, `loop_` the stem
(and the brows), the irises, and `extra` the leaf and the frame.
`palette.material_slots` names each material's slot: `M_body` rind,
`M_feet` limb, `M_brow` and `M_stem` stem, `M_leaf` leaf,
`M_glasses_frame` frame, `M_glasses_lens` `fixed.lens`, `M_prop`
`fixed.juice`.

## Previews

`blender -b --factory-startup -P tools/blender/build_melow.py -- --out
assets/creatures/melow --previews . --anim` renders the stand-in sheets
(the rest from the front and at 3/4, a yaw sweep, the variants, a face
close-up with the glasses on, half lowered and lowered), a strip of every
clip, and with `--anim` every frame of each clip, a contact sheet and an
MP4 (`WIBBLE_FFMPEG` names ffmpeg). The stand-in is not the real look: the
Metal shaders own it.

## Its voice

Lazy and laconic: very short, words that drawl, one pause (…) at most,
laughing at its own laziness; never indifferent to you, and up at once for
what matters ("even I get up for this": a battery running out, a late
reminder). Its reference lines and how it speaks to an engine are in
`src/modules/brain/voice.rs` (`voice::MELOW`), the lines it says without
one in `src/i18n/voices/melow.rs` ("C'est fait. Et j'ai même pas
transpiré.", and for a battery running low while it keeps the Mac awake,
"Même moi je me lève pour ça : …").

It arrives after the welcome sliding in, lazily, and gives you a look
over its glasses (`glasses_peek`); it peeks during the welcome with its
stem and the top of its glasses (docs/creature.md, "Backstage and
arrival").

## In the app

Its kind is `creature::kind::MELOW` (`src/creature/kind.rs`): "Melow" in
both languages, "Super chill", "Très cool", its four variants with the
meta's colours (a test keeps them equal; `Variant::extra` its leaf and
its frame), offered in the chooser with its portrait once
`assets/creatures/melow/melow.glb` is there. Its habitat
(`ui/design/habitat/melow.rs`, its four themes generated in
`melow_tokens.rs`) is a beach at golden hour of its own, its welcome a
melon in sunglasses rising out of an egg with a retro sunset on it
(docs/design.md, "The melow's beach" and "The welcome").

**Its temperament** (`Temperament::MELOW`) is a laid-back melon's: it
sets off easy (0.8 s to reach its pace) and strolls at 0.18 m/s,
rests of 4 to 11 s and naps of 32 to 95 s, a rest or a nap a larger share
of what follows a rest; a lazy turn (0.34 s) and a slow startle (0.7 s);
a slow easy swing when carried (0.95 Hz) and hardly a kick; low hops off
a wall (0.8 to 1.2 m/s), more often a slide; a long hold on an edge (1.4
to 3 s); a longer rest after a landing, and after a hard one long enough
for `land_cool` to play out; a slower hunt (0.8 m/s) and low pounces (up
to 1 m), more patient between hunts.

**Its footprint** (`footprint::MELOW`) in the jelly's window: its body
0.66 x 0.72 m, its stem's curl and its leaf 0.32 m wide up to 0.815 m,
its hands in a band 0.80 m wide from 0.15 to 0.46 m, held by its stem
(0.748 m), its sides against a wall at 0.33 m (0.42 m up), its leading
hand (0.39, 0.24), its speech point at 0.96 m, a roll radius of 0.31 m.

**The motion engine** knows its 22 own clips (`ClipId::WalkStart` to
`ClipId::RemarkCool`; `fall_brace` and `watch_glance` are Caillou's slots,
`wake_up` Tiggy's) and its events (`FingerSnap`, `Ting`, `GlassesPush`,
`Sip`, `Strum`, `Pew`, `HighFive`), its walk's speed (`walk`, 0.30 m/s),
the jog's (`gaits`) and its stem (`Meta::stem`, from `stem`). The director plays
them only where the asset has them, so the other kinds' graphs and draws
are what they were:

| Clip | When |
|---|---|
| `walk_start` | a walk begun from a standstill (slower than 0.3 m/s): its first steps, played out unless it hurries, faded into the walk over 0.12 s (it lands in the walk's first frame) |
| `walk_waddle` | walking up to a brisk pace (0.62 m/s, until under 0.52 once it jogs): its stroll, played at the pace of its travel (0.6x at its 0.18 m/s, 1.5x at 0.45) |
| `jog` | in a hurry (a long stroll the jelly would roll, a chase, a hunt, faster than 0.62 m/s): its easy jog at the pace of its travel (0.5 to 2 times; 1.6x at the roll's 1.6 m/s): it never rolls |
| `walk_turn` | turned round under way at a walk (the facing leaves its side): the pivot, faded in over 0.12 s so it is square to you by the flip, played out through the turn; no hop, no crouch (the jelly's turn round); in a hurry it jogs on round |
| `walk_stop`, `walk_stop_right` | a stroll ending (from the walk's foot-down, as every kind stops, or short of it), idle or after a chase: from the foot last down (its left, its right), as far into the stop as the walk is past it, so it settles from wherever it is with no step back; its feet together, square to you, onto one hip, played out unless it sets off again; not when it stops for its dish or its ball |
| `fall_brace` | falling, the last 0.2 s before the floor |
| `land_cool` | a landing at 6 m/s or more |
| `grabbed_chill` | held, in place of the dangle (after the kick) |
| `grabbed_spin_grab_glasses` | held and carried faster than 1.3 m/s (`COOL_PANIC_SPEED`, as the tiggy), until carried slowly for 0.8 s |
| `sleep_lounge` | asleep 40 s, then every 35 to 80 s |
| `wake_up` | waking, as made |
| `yawn_stretch_cool` | the Sleepy reaction, on the overlay |
| `yawn_stretch_cool`, `shaka`, `snap_nod`, `moonwalk_lap`, `leaf_flick`, `slow_dance`, `air_guitar`, `sip_juice`, `glasses_peek` | the Stretch, Wave, Sneeze, PeekAround, Hop, Hum, Trip, Balance and SlowBlink antics, every other time ("Its antics") |
| `hands_behind_head`, `sunbathe`, `shades_polish`, `belly_bongos`, `doze_catch`, `air_coin_flip`, `nail_buff`, `cloud_gaze` | its idle scenes, among the fidgets (every 20 to 60 s): half of them, drawn like a deck ("Its idle scenes"); a look round or a shift the rest |
| `leaf_flick` | also once a petting ends |
| `slow_dance` | also once as music starts (the Dance rest), then `dance_loop` |
| `finger_guns`, `shaka` | the pointer within 1.2 m of its middle and slower than 0.4 m/s for 1 s while it rests: one then the other, then 14 to 30 s before the next |
| `lazy_high_five` | the same, the pointer 0.2 to 0.6 m ahead of its feet and 0.3 to 0.7 m up: once, then 6 s before the next |
| `remark_cool` | the Remark reaction, on the overlay, in place of the procedural glance up and two nods |
| `watch_glance` | the MeetingSoon reaction, on the overlay |

### Its antics

The behaviour picks the antics (docs/creature.md, "Antics": rare, never
the same twice in a row, each with its own cooldown, Calm keeping the
gentle ones). Melow acts each its own way under the jelly's names and
lengths, and nine slots take turns with a clip of its own
(`director::OWN_ANTICS`: the shared clip, then its own, and so on), so it
has nineteen, with its idle scenes among the fidgets besides ("Its idle
scenes"):

| Slot | Melow's act | Its other act |
|---|---|---|
| Stretch (Calm too) | a long lazy stretch on its toes, a shimmy, into hands behind its head | `yawn_stretch_cool`: a big yawn into a stretch, falling into hands behind its head |
| Wave (the pointer near) | a two-finger salute off its brow, 'sup' | `shaka`: hang loose, a slow nod |
| Sneeze | a sneeze that jolts its glasses down its nose, a finger pushing them back up | `snap_nod`: snaps and nods to a beat only it hears |
| PeekAround | a peek over its lowered glasses one way then the other, unimpressed | `moonwalk_lap`: a moonwalk back, a spin, a glide home |
| Hop | a smooth little hop with a heel click, landing in a slide | `leaf_flick`: a hair flick, smoothed back |
| Hum (Calm too) | humming, eyes shut, a lazy snap on the off-beat, one eye opening to see if you listened | `slow_dance`: a slow groove, eyes shut |
| Trip | trips gliding, catches its glasses mid-air and leans on an invisible wall | `air_guitar`: an air guitar solo with a windmill |
| Balance | surfing, a shaka to end | `sip_juice`: a juice box, sipped to the last slurp |
| SlowBlink (the pointer near; Calm too) | its glasses lowered just enough for a slow fond blink at you over them | `glasses_peek`: a long look at you over its glasses, a wink |
| CheckTime (a meeting soon; Calm too) | its glasses drawn down to check its wrist, a shrug, pushed back up | |

Its stroll's clips (`walk_start`, `walk_waddle`, `jog`, `walk_turn` and
`walk_stop`, which turns back square to you in the clip) turn the body into
the way it goes as the walk does (`GAIT_CLIPS`); their feet are planted on
the ground the engine moves it over, and the engine holds a melow's feet
where they stand on the floor from the frame one of those clips is chosen,
while they play and blend (`Animator::plant_feet`, `FootHold`): a foot its
clip has flat on the floor stays at its point on the screen (a foot the
idle left on the floor, from where it stood the frame before, so the
body's first move off it never carries it); while the clip rolls it onto
its heel or its toe it goes on moving off its clip as fast as it did flat
(the ground going by as it did), so a hard stop out of a jog leaves the
foot on its toe where it was; once the hold is over (it stopped) it stays
where it stands until a clip lifts it, stepping back under its clip only
when more than 1.8 cm off it; it eases back onto its clip in the air. A
foot that would be more than 7 cm off its clip (the body gone on: setting
off straight into a chase or a jog, the behaviour's speed at once) steps
after it instead, lifted 2.2 cm over 0.16 s, and a foot its clips move
along the floor as two of them crossfade is lifted clear of it as it goes.
So a start at any pace, a stop, a turn or a change of pace never slides a
foot; a turn round's mirror puts them down again where the clip has them.
Its stem: the clips bake its
follow-through; over them the engine sways the stem and the leaf when
the body is moved, as a tiggy's tail (a spring of the meta's 3.4 Hz and
0.30, bending more toward the leaf), and when it turns round they swing
round from where they were, over half a second (a slower spring than a
tiggy's tail: a lock of hair lagging its pivot). A ting throws a little star by
`socket_glasses`, a pew and a high five a puff at its leading hand, a
snore a z over its lounge, a snap a little note at the hand that is up
(the one that snapped), a strum one at its right hand, a landing of 6 m/s
or more a few drops of juice ("Its look"). `FaceParams` decodes `ctrl_glasses`
(`glasses_glint`, 0 to 2, the ting's sweep past 1; `glasses_clear`, 0 to
1).

**Its toys** (`Kind::toys`): a little woven beach tray of three juice
boxes (`prop_juice.glb`: the saucer `prop_dish_saucer` and three bites,
each box with its straw in one mesh), and a beach ball
(`prop_beachball.glb`), each played its own way ("Its play"),
built by `tools/blender/melow_props.py` (`build_melow.py --props-only`).
The toy shader paints them (materials `M_tray`, `M_juice`, `M_beachball`,
kinds 13 to 15): the rattan woven in rings across spokes, each box its
flavour (`render::toys::JUICE_COLORS`, orange, mango and berry) with a
label band round its middle and its straw pink above the carton, the
ball's six gores and white caps in its own space so they roll with it.

## Its idle scenes

Now and then while it rests, a fidget (every 20 to 60 s) is one of its idle
scenes instead of a look round or a shift: little acts of a melon with time
on its hands, never in a hurry (`tools/blender/melow_clips_idle.py` for
the six newer ones). Each plays once, never the same twice in a row, on
its spot (no travel, its feet planted), and starts and ends in its rest
pose, `idle_breathe`'s frame 0 (the weight on its right hip, the right
hand flat on it, the left arm hanging easy, the glasses on, its everyday
face), held a few frames at its end, so the crossfade in and out never
pops. Each is a little story with a beat and a payoff, and keeps its
glasses on at both ends.

| Scene | The beat | The payoff |
|---|---|---|
| `hands_behind_head` | kicks back, hands laced behind its head | a long contented sigh, a lazy brow |
| `sunbathe` | sits back on its hands, face to the sun | the lenses glint, the rind gleams |
| `shades_polish` | its shades off and turned over, a huff, wiped by its other hand | held out and looked over, a ting, back on and pushed home |
| `belly_bongos` | a groove slapped on its own belly, eyes shut | ba-dum... tss: a cymbal flick, one eye opening on you |
| `doze_catch` | nodding off on its feet, its head lolling | the jolt, a look round, the glasses pushed home as if it meant it |
| `air_coin_flip` | an invisible coin rolled and flicked up | caught blind, slapped on its hand: heads |
| `nail_buff` | a blow on its nails and a buff on its rind | the hand held out: they gleam |
| `cloud_gaze` | a cloud followed across the sky over its glasses | a melon traced in the air with a finger, a chuckle |

Half of its fidgets are one of its idle scenes, drawn like a deck: each once before any again, never the same twice in a row (`director::IDLES`); with Reduce Motion the lively ones are left out (`LIVELY_SCENES`). The rest of its fidgets: a look round 30 percent of
them, a shift otherwise (it never scratches: its arms are real). They take its springs,
its breathing and its feet (`S B F`; `doze_catch` no breathing, `S F`: its
own slow sinking breath), never the look: each turns its head its own way.
`shades_polish` takes the glasses off: they ride its left hand from frame
14 to 125 (its eyes bare in between), back on its face from there; its
right hand leaves its hip from 48 to 100 to wipe them. No hand goes
behind it, no arm into its rind (a slap on its belly rests the palm on
it, the build's limb check), no finger into a lens, and none reaches
farther than 0.5 m sideways.

## Its play

Melow plays with its toys its own way, not the jelly's scripts (the dish's
three bites, the marble's chase and loop, re-acted): `melow.play.json`
(docs/creature.md, "Own play"), written by its build from its play's clips
(`tools/blender/melow_clips_toys.py`). It never bends for a toy and never
hurries: the ball comes up to it off its toe, the juice is drunk sitting
down. The toy is not in its mesh: the engine draws it at `socket_toy`, on
the `toy` bone, which each of these clips keys frame by frame to where the
toy is (lying still, riding a point of a bone, the fingertip, the toe, the
top of its head, the palm, or flying between two of them on a floaty beach
ball's arc), so the ball is on its fingertip, its forehead or its shoe and
the box in its palm and at its straw, never through a hand or behind it.
The play file's points (`at_m`) are the bone's place at each cue.

**Its beach ball.** It notices it, plays four acts and finishes. The flick
takes the ball off the floor onto its finger and every act after it sends
the ball off again (held to free), so the four alternate and the finish
always finds it loose; between two, it strolls (or jogs) after the ball.

| Beat | Clip | Frames | What |
|---|---|---|---|
| notice | `ball_notice` | 54 | its head turns to the ball rolling in, a finger draws its glasses down, a brow up over the frame, a slow smirk; a nod and a snap pointed at it, the glasses pushed back up |
| act (free) | `ball_flick_up` | 72 | it does not bend for it: the weight on its right foot, a hand on its hip, its left toe hooks under the ball (taken into the hold at frame 12, spinning 9 rad/s from there) and flicks it up; the ball floats up out in front of its rind and over its hand, which slides under it, and lands on its raised left index, where it spins; a little hop on the fingertip, a look at it over its glasses, a smirk |
| act (held) | `ball_headers` | 120 | a pop off the fingertip onto the top of its head, over its glasses; three lazy headers, its hands on its hips, chin up, a dip under each touch, the leaf bobbing after; the fourth nods it off forward (let go at 1.5, 1.7 m/s); a look after it over its glasses, a nod |
| act (held) | `ball_backhand` | 60 | it tips the ball off its finger and looks at you instead, bored; its left arm sweeps out and the back of the hand meets it at full stretch as it drops past its side (let go at 2.0, 1.2 m/s), the arm following through, a flick of the wrist; a brow up as it hears it land, the glasses pushed up |
| act (held) | `ball_foot_lounge` | 156 | it lies back on its bottom, the ball still spinning on its finger, its left foot up; it pops the ball onto the shoe and balances it there spinning, hands behind its head, a few lazy corrections of the foot, eyes half shut, the rind gleaming; a lazy kick sends it off (1.2, 2.2 m/s) and it rocks back up |
| finish | `ball_done` | 60 | a look after it over its glasses, pushed back up (a ting), a finger gun at you with a wink (pew), a blow on the fingertip |
| give up | `hands_behind_head` | 90 | not worth it: it kicks back, hands behind its head |

It plays the ball 0.25 m from its middle (by its left foot), facing it;
the acts are picked by weight (the headers 1.2, the backhand 1, the
lounge 0.8).

**Its juice.** It notices the tray, strolls to it (its middle 0.37 m from
the tray's), sits down by it (the `settle` beat, once), drinks the three
boxes sitting there, an act a box, and gets up.

| Beat | Clip | Frames | What |
|---|---|---|---|
| notice | `juice_notice` | 54 | a cool glance at the tray and away, a double take over its lowered glasses, both brows up, 'oh yes'; a flick of its leaf, the glasses pushed back up |
| settle | `juice_settle` | 60 | a lazy look down at the tray and it lowers itself onto the ground beside it, a soft plop and a bounce, its feet out in front, leaning back on its right hand; a long contented sigh |
| act | `juice_sip` | 112 | without looking it takes a box (into the hold at frame 18), sips it through the straw, the cheeks working; lowers it with a long 'ahh', head back, eyes shut, the rind gleaming; one more pull, a slurp; it peers at the empty box over its glasses, crumples it in its fist (eaten at frame 92) and opens its hand: gone |
| act | `juice_toast` | 112 | it takes a box and raises it to you, cheers, a nod and a wink through its lenses (a ting); leans back further and drinks it in one long pull, face to the sun, eyes shut, the lenses glinting; the slurp, crumpled in its fist (eaten at 91) |
| finish | `juice_done` | 84 | two pats on its belly, a sigh; it rocks up onto its feet, pushes its glasses up (a ting) and a shaka |

Its `eat_berry` and `play_marble` stay in the asset (every kind has the
jelly's clips): they play its toys only without its play file.

## Its look

The renderer reads the meta's `palette.material_slots` (`M_body` rind,
`M_feet` limb, `M_brow` and `M_stem` stem, `M_leaf` leaf,
`M_glasses_frame` frame, `M_glasses_lens` `fixed.lens`, `M_prop`
`fixed.juice`) and shades them as a fruity kind (`src/render/look.rs`,
`shaders/melow.metal`), under the jelly's light rig, ramp, edge by theme,
tonemap and contact shadow, nothing seen through (no thickness pass, no
ripples). Its fixed colours (lens, the sunset it mirrors, speckle and its mix, the juice
box's) come from the meta's `palette.fixed`.

- **Rind** (`rind_fragment`): a fresh fruit's, waxy. A matte base with a
  satin highlight (a broad soft bloom and a soft-edged spot, the back
  light's on its far side), a faint mirror of the studio at grazing
  angles, and the paler, warmer flesh under the rind where the light
  grazes its edge. The masks (`melow_masks.png`) are read inside the
  body's tile: the stripes (R) soft-edged and a little mottled where they
  contrast with the rind (a watermelon's), only a faint soft mottling
  where they are a tone of it (the others' sutures, by their lightness
  against the rind's); the net (B) where its colour is not the rind's (a
  cantaloupe's), raised a couple of millimetres (its slope tilts the
  normal, in screen space, faded where finer than a pixel), its cells a
  touch deeper, the smooth face (COLOR_0.a) of a tone between the rind
  and the net so it never reads as a smudge; the speckles (A) toward
  `fixed.speckle` by `speckle_mix`; tiny pores where they are bigger than
  a pixel; the ribs' creases (COLOR_0.g) a touch deeper. On a plain rind
  (a honeydew's, a canary's: no contrasting stripes, no net) the ribs are
  tinted so they read at desktop size, where the build carved them
  (`rib_at`, `melow_spec.py`'s `RIB_N`, `U_SEAM_DEG`, `BODY_C` and
  `BODY_R`; a test keeps them equal): each groove a fifth darker than the
  rind and richer in its own hue (greener on a honeydew; on a canary a
  deeper gold leaning a hair green, never amber, or it reads as a
  pumpkin), each crest paler and a little creamier, a fine pale line along
  it where it is wider than a pixel (cream on a honeydew, fainter and a
  pale tone of the rind on a canary); soft, faded toward the poles, none
  on the face and thinned on a long ramp under and round it, so the
  grooves die out climbing toward the mouth rather than stop at one
  height. The blush (G,
  `ctrl_fx.x`) grows from the cheeks' middle as it deepens, nearly opaque
  inside a short soft edge, so a pink on a green rind never fades through
  brown.
- **Gleam** (`ctrl_fx.y`, eased as the caillou's crystals): the satin and
  the studio's mirror stronger, each colour brightened by a share of
  itself (the stripes keep their contrast); over 1 a band of light sweeps
  across it from its left to its right (`ctrl_fx.z` the phase), its crest
  a touch whiter.
- **Limbs**: a soft matte vine of its `feet` colour, the soles (B in the
  feet's tile) a lighter tone, the arms, hands and legs darker where they
  turn away, so a hand over the melon reads by its edge. **Stem**: matte,
  a little fibrous along it (faded where finer than a pixel), its root
  greener and deeper; the **brows** smooth, a touch darker (cream on a
  dark rind, a watermelon's, so they read). **Leaf**
  (`Variant::extra[0]`): a little waxy, its veins (R in its tile) a
  darker tone, lit through toward the light behind it (the back light, or
  the key on its far side) a brighter, yellower green. **Juice box**: its
  carton, the label band (COLOR_0.b) and the straw (COLOR_0.g), satin.
- **Frame** (`Variant::extra[1]`, a colour per variant, "Colours"):
  glossy plastic, the jelly's crisp coat highlights and studio, the
  temples a touch deeper.
- **Lenses** (`lens_fragment`): mirror shades with a retro sunset in them.
  Their TEXCOORD_0 (0..1 over each lens) places a crisp horizon a little
  under each lens's middle; over it the sky from gold through
  `fixed.lens_sky`, coral and pink up into the deep glass of `fixed.lens`
  under the brow bar; under it the sea, the deep glass with three thin
  ripples of the sun; a line of gold on the horizon; two crisp bars of
  light across the upper corner toward the light, and the key's hotspot,
  a soft dot kept high on each lens (a lens is near flat across: the
  light alone would light a whole band of it as the head tips back). The
  horizon follows the head (the reflected view), sliding as it tilts and
  turns. A little dimmer in the dark theme, with its cool rim.
  `ctrl_glasses.x` brightens it; past 1 a ting: a thin diagonal streak of
  light, soft edged, a finer one beside it, runs across both lenses from
  its left to its right (TEXCOORD_1.x, from past one outer edge to past
  the other), the fraction its phase, easing in and out. Only the engine sets it past 1, for 0.3 s from a clip's `ting`
  event (`land_cool`, `finger_guns`, `moonwalk_lap`, `proud_bubble`).
  `ctrl_glasses.y` lets its eyes show through: the glass thins over them
  (blended, down to 35% at 1), its reflections stay. While the lenses
  hide its eyes (`glasses_clear` 0) they are drawn before them, so the
  eyes behind are never shaded; else after.
- **Eyes** (`rind_eye_fragment`): the jelly's eyes with rind lids, lit as
  the melon round them toward the lens's rim, waxy (no gummy coat, no wet
  glint on a lid). A shut eye (shape 2, or the upper lid all the way
  down) draws its lid line high on the lens, a bold arc of its lid line's
  colour in a soft crease, where it shows over the brow bar of lowered
  glasses: a wink or a sleep over the frame reads as a shut eye, not as a
  pale empty lid.
- **Mouth** (TEXCOORD_1): the jelly's shapes 0 to 7, its line a dark tone
  of its stem, cream on a dark rind. In the dark theme a dark rind also
  gets a soft light rim, so its round stands off the night.

Its particles are a fruit's: a hard landing (`land_cool`'s dust puff, a
landing of 6 m/s or more) throws four drops of juice of its blush's
colour made richer, see-through in their middle and darker at the rim, up
and out from under it, falling back to the floor within its window; each
snap
(`finger_snap`: `snap_nod`, `dance_loop`, `slow_dance`, `idle_hum`) and every other strum (`air_guitar`, a note no sooner
than 0.6 s after the last, set off out past its hand, away from its face)
lets a little note float up from the hand that made it, swaying (a sparkle with a note glyph, `♪` or
`♫`, drawn in a dark tone of its stem edged in cream, so it reads on any
desktop); petting raises hearts of its blush colour (no soap); its z is a
bold cream letter edged in that dark tone, which fades without a ring.

On Battery it skips the pores, the satin's bloom and back light, the
studio's mirror (but when it gleams) and the flesh's warmth, and its
mottling and the net's relief cost nothing where its palette has none.
Asleep it costs about 1.45 times the jelly's GPU time (`render_jelly
--timing`), mostly its mesh: twice and a half the jelly's triangles.

`cargo run --release --example render_jelly -- <out> 2 --kind melow`
draws its stills and its own clips (`--clip finger_guns@0.4,0.45` a
moment of a clip in every variant);
`cargo run --release --example jelly_reel -- <out> amble,about,hurry,cool,thud,sleep,dance --kind melow --variant 1`
plays it through the behaviour, the motion engine and the renderer (`amble`
strolls as the behaviour does, easing in and stopping dead; `about` turns
round under way; `hurry` jogs; `--closeup` shows the feet against a ruler).
