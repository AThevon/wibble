# Sprig

Sprig is the fifth kind of wibble: a little potted plant that walks ("Curious
and sunny", "Curieux et solaire"). One round-bellied clay pot that is its head
and body at once, a sweet simple face on the pot's front, little stubby arms
on its sides with mitten hands, short legs and round little feet under it;
out of its soil three big round leaves and a closed flower bud on a stem, its
hair, which lag and bounce after everything. It turns toward the light (the
pointer is its sun), basks, blooms when a task is done, droops when ignored
and perks up when watered. This page describes its asset: what the build
makes, and the contract the motion engine and the shaders read. The build is
`tools/blender/build_sprig.py` (`tools/blender/README.md`), its constants
`tools/blender/sprig_spec.py`, and everything below is also in
`assets/creatures/sprig/sprig.meta.json`.

## A clay pot

The pot is clay: it rocks and tips as one stiff round mass, the clips squash
and stretch the cog within 0.93 to 1.07 only (`squash.limits`), the feet kept
on the floor. Its upper half rides the crown bone over its middle (z 0.30):
the lower half of `sprig_body` rides the cog, the upper half (the rim, the
soil and all that grows out of it) the crown, blended from z 0.215 to 0.395,
so a lean or a tilt of the crown bends the pot a little, and the runtime's
look turns the crown as the jelly's. Its timing is earnest and quick: the
eyes lead, the pot rocks after them, little accents (a hop, a bob, a pop of
petals). The stem, the bud and each leaf follow through after everything (the
clips bake a spring lag down the stem, on the bud and on each leaf), and the
arms lag the body a little.

## Its walk

It waddles (`tools/blender/sprig_clips_walk.py`, the footstep planner of
Melow's walk kept the same): little steps, each round foot landing flat and
peeling off its toe, planted on the floor while it carries the weight, the
ground going by under the clip at the speed the engine moves it, along its
travel as the runtime's 25 degree yaw turns it. The pot rocks over the planted
foot and swivels with each step, a dip as it lands and a rise, its face
steadier than its pot; the stubby arms held a little out for balance swing a
little against the steps (never flung); the leaves and the bud bob after each
step (`walk_waddle`). It sets off with an eager bob up onto its toes
(`walk_start`), stops with its feet together and a pleased bob of its leaves
(`walk_stop`), turns round with a quick shuffle, its eyes already its new way
(`walk_turn`), and in a hurry waddles fast (`jog`, the engine's name for a
hurry gait): quick bouncing little steps with a hop between, the pot leaning
into its way as one stiff clay mass (its top never bent back against its
bottom), the arms tucked to the pot pumping a little, the leaves streaming
back and fluttering, each blade a little after the other, never flapping
like wings with each hop, and the bud pressed back on its stem. It never
rolls.

The walk's four clips are the slots the engine already plays where an asset
has them (`walk_start`, `jog`, `walk_stop`, `walk_turn`, Melow's), so its
feet are held on the floor by the engine as a melow's are
(`Animator::plant_feet`, gated on the asset having `jog`).

## Numbers

- 0.857 m tall with its bud (the pot 0.534 m to its rim), 0.572 m wide at its
  belly, as deep: about the jelly's footprint, so its window and pocket fit.
  No clip reaches farther than 0.56 m sideways with the body turned as the
  runtime turns it (25 degrees into a gait's travel and the look's 10): its
  window is 1.2 m wide (the build checks every frame; only the clips at a
  screen edge, the side peek, the wall cling and the top hang, are let off).
- Origin on the ground between its feet; glTF space as the jelly's: Y up,
  facing +Z, its left (`_L`) toward +X.
- Travel (`walk_waddle`): two steps of 0.085 m a 24-frame loop, 0.2125 m/s at
  1x (a 0.17 m/s stroll plays it at 0.8x). Its hurry is in the meta's `gaits`
  (`jog`, two steps of 0.24 m a 20-frame loop, 0.72 m/s at 1x).

## Parts and materials

| Object | Material | What |
|---|---|---|
| `sprig_body` | `M_body` | the pot: a surface of revolution of its profile (a round belly, a neck, a rolled rim, the inside wall down under the soil), masks, COLOR_0, the mouth decal on TEXCOORD_1 |
| `sprig_soil` | `M_soil` | the soil in the pot: a crowned, lumpy disc, its edge a hair into the inside wall, on `crown` |
| `sprig_eye_L`, `sprig_eye_R` | `M_eye_L`, `M_eye_R` | lenses the shader draws the eyes on, as the jelly's |
| `sprig_stem` | `M_stem` | the stem, on `stem_01` to `stem_03` and `bud` at its top, and the three leaves' petioles, each on its leaf's first bone |
| `sprig_leaves` | `M_leaf` | three big round leaves (left, right and back), both faces, each on `leaf_<L,R,B>_01` (its petiole) and `_02` (its blade) |
| `sprig_bud` | `M_bud` | the calyx and five little sepals cupping the bud, and the flower's heart inside (COLOR_0.b 1), on `bud` |
| `sprig_petals` | `M_petal` | five petals, both faces, each on its own bone `petal_1` to `petal_5`: closed into a bud at rest |
| `sprig_arms`, `sprig_hands`, `sprig_legs` | `M_feet` | short chunky arms (0.062 m to the elbow, 0.054 m to the wrist, 0.075 m thick at the shoulder), round mitten hands (a palm, a thumb and three short round nubs, each its own bone), short legs and round little feet |

`M_soil`, `M_stem`, `M_leaf`, `M_bud` and `M_petal` are read by the asset
loader as `MaterialKind::Other`.

## Masks and vertex data

`sprig_masks.png` (1024 x 1024, RGBA, non-colour) is one atlas sampled with
TEXCOORD_0: the pot in the lower half (its UV0 runs round it from the seam
down its back, and along its profile from the middle of its bottom, up the
belly, over the rim and down inside), the leaves, stem, arms, hands, legs,
feet, petals and soil in tiles of the upper half (`masks.tiles`).

| Channel | Pot | Palette |
|---|---|---|
| R | the glaze: 1 where the pot was dipped (from the rim down to a wavy drip line about 0.17 m up, with a few longer drips, and inside the rim), 0 the raw clay of its foot | how glossy: `variants.glaze` |
| G | the cheeks: the blush, times `ctrl_fx.x` | `cheek` |
| B | the painted band under the rim's neck (z 0.418 to 0.438) and a hairline under it | `band` |
| A | hairline cracks: a few fine crazing lines on its back and sides, off the face (a darker tone of the pot) | (derived) |

On the other tiles: the soil's R crumbs (lighter clods), G damp patches
(darker, more so as `ctrl_fx.z`), B little grits; the leaf's R its veins (a
darker tone) and G its pale margin; the petal's R fine streaks from its base
and G its base (a deeper tone); the feet's B the soles. COLOR_0 of the pot:
R ambient occlusion, G convexity, B the rim (1 on the rolled rim and inside
it), A the face (kept clean). COLOR_0 of the other parts: (AO, thickness or
side, part id, along): part id 0.125 arms, 0.25 hands, 0.375 legs and feet,
0.5 soil, 0.625 stem and petioles, 0.75 leaves (G 1 the top face, 0 the
underside), 0.875 petals (G 1 the outer face, 0 the inner); the bud's B is 0
on its calyx and sepals, 1 on the flower's heart.

## The face

The jelly's lenses with the jelly's face channels, on the pot's belly
(`ctrl_gaze`, `ctrl_lid_L`, `ctrl_lid_R`, `ctrl_mouth`, `ctrl_fx`), the lids
in the pot's colour. Its smile (`ctrl_mouth.x` 0) is a small sweet curve;
the pout (7) its lips pursed to blow (the dandelion) or to drink; no 8.
Worried, its mouth is a small round "o" a little open: the jelly's
wobbly line (2) is never keyed, it reads as a row of dots on a pot at
desktop size.

## Data bones

The jelly's names and meanings, so the face and the gaze work unchanged:
`ctrl_gaze`, `ctrl_lid_L`, `ctrl_lid_R`, `ctrl_mouth` and `ctrl_fx`. There is
no `ctrl_film`. What changes:

- `ctrl_fx.y`, the jelly's freckles, is a sunlit glow (0..1): the leaves lit
  through warmer and the pot warmed, basking; `ctrl_fx.z` is wet (0..1): the
  soil darker and glossy, the raw clay a touch darker, after a watering.
- `ctrl_bloom` (its own): x the flower open, 0..1, as the clip keys the
  petals (0 the closed bud); y pollen, 0..1 (the heart's glow and its dusting
  of pollen); z unused.
- `ctrl_light` (its own): x the clip's lean toward the light across, -1..1 (+
  toward screen right, facing right); y its lean up, -1..1 (+ the light
  overhead); z held, 0..1: 1 the clip owns the leaves and stem (folded,
  hugging its rim, asleep), 0 free to turn toward the pointer.

## The bloom

Each petal bone's roll is set so its local X is its hinge round the bud: the
flower open by a (0 the bud, 1 open) is a turn of a x 72 degrees about each
petal's local X and a local scale lerped from 1 to (1.42, 1.14, 0.36) by a
(much wider, longer, flattened out of its curl into a broad round petal), the
bud tipped toward the viewer by a x 34 degrees so the flower shows its heart,
and the bud grown 2.3 times while it blooms (`bloom.open` in the meta, with
each petal's hinge axis), so the open flower, petals and heart, reads at 64 to
96 points: about two thirds of the pot's width. Before it pops the bud swells
1.3 times (a little squeeze just before), the pop overshoots to 2.48 and
settles; it closes its petals first and shrinks back after them, smoothly,
over the last frames (`sprig_clips.bloom_grow`). The clips key it so
(`bloom`, `proud_bubble`, `bloom_show`, `can_done`, `pollen_sneeze`) and key
`ctrl_bloom.x` with it; an engine that holds the flower open over other clips
(proudly, for a while after a task is done) applies the same on its own
layer, then closes it.

## The lean toward the light

`light_lean` in the meta: for a light at (dx, dy) (dx across, -1..1, +
toward screen right facing right; dy up), each bone of `across_deg` (the
stem's three, the bud, each leaf's two) turns its top toward the light by deg
x dx about the view axis (Blender world Y, glTF -Z, in the bone's
rest-aligned axes), and each leaf's petiole of `up_deg` lifts by deg x dy
about its leaf's lift axis (`leaves.<L|R|B>.lift_axis_gltf`). The clips that
lean (`lean_to_light`, `bask_loop`) use exactly this and key `ctrl_light`
(dx, dy, held); the engine adds its own lean toward the pointer scaled by (1
- `ctrl_light.z`), eased over about 0.4 s, so a held clip is left alone.

The stem leans 11, 10 and 9 degrees down its bones, the bud 18. A side leaf
turned with them dips its tip toward the rim on the light's side, and its
blade starts inside the rim, so the one on screen right, the lower, turns 9
and 5 degrees across (the other 15 and 8, the back one 16 and 8); each
petiole lifts 14 up (the back one 9). The build runs the engine's layer
(`src/motion/light.rs`: across, up, the `droop` pose and the bud's bow) on
the rest pose and on `idle_breathe`'s frames at the lights it can reach: dx
-1, -0.5, 0, 0.5 and 1, dy 0.15, 0.35, 0.7 and 1 (its upward part never goes
under `SUN_LIFT` and `SKY`, 0.35 and 0.45, but for a little overshoot), the
droop 0, 0.6 (night) and 0.8 (alone), the light scaled by 1 - 0.6 x droop
(down to about 0.18 up), and fails if
a leaf or the bud goes into the pot past `LEAF_DEPTH_MAX` (it reports the
worst depth in `sprig.validation.json`, `light`).

## Bones and sockets

`root`, `cog` (the pot's lower half), `crown` (its upper half) with
`stem_01` to `stem_03` (connected) and `bud` at their top, `petal_1` to
`petal_5` off `bud`, `leaf_L_01` / `_02`, `leaf_R_01` / `_02`, `leaf_B_01` /
`_02` (each a petiole and a blade), `eye_L`, `eye_R`; `arm_L_01` (shoulder to
elbow), `arm_L_02` (elbow to wrist), `hand_L` with `thumb_L`, `index_L`,
`middle_L`, `pinky_L`, and the same on the right; `leg_L`, `foot_L`, `leg_R`,
`foot_R`; `toy` (under the root, no mesh: where its own play has its toy,
"Its play"); and the seven data bones.

The arms are aimed by two-bone IK in the build (`sprig_clips.arm_to`, an
elbow toward a pole), their shoulders sliding round the pot where a stubby arm
must reach its face or its rim (a mitten to its mouth, its rim hugged), and
a build pass keeps the hands out of the pot. The meta's `fingers.poses` lists
the mitten shapes the clips key (relaxed, open, spread, fist, point, hold,
grip, cup).

The jelly's nine sockets in Sprig's places, and six more: `socket_grab` at
the top of the pot (the rim's middle, on `crown`: it is picked up by the top
of its pot and hugs its rim), `socket_cling_top` on `stem_03` under the bud
(it hangs from the top edge by its stem hooked over it: `hang_top_loop` bends
the stem there, and the runtime raises it until that point is on the edge),
`socket_bubble` over its bud, the cling sockets on its sides at its belly
(0.27 m up), the hands at the palms, the mouth and the speech point (1.0 m)
as the jelly's; `socket_bud` (the flower's heart: where a bloom's pop and a
sneeze's pollen burst), `socket_soil` (the soil's front: crumbs on a hard
fall), `socket_leaf_L` and `socket_leaf_R` (the side leaves' blades:
droplets shaken off), `socket_toy` on `toy`, and `socket_spout` on `toy`
too: the mouth of its watering can's rose as a can is held at `socket_toy`
(as built, its spout toward +X, drawn `CAN_HELD` 2.73 times), where a pour's
drops come from.

The meta's `stem` gives the spring the clips bake the stem's follow-through
with (3 Hz, 0.30), its bud last, so the engine's stem sway (a melow's) works
for it unchanged; its `leaves` gives each leaf's bones, axes, named poses and
spring (2.6 Hz, 0.26; the blade after its petiole 3.2 Hz, 0.30) for a runtime
sway of the leaves to match.

## Clips

All 45 of the jelly's clips, with the same names, lengths, loops, layers and
events (the behaviour times the antics and the swap by them; its dance is a
longer phrase of its own, "Its dance"), acted as Sprig; the seven slots the engine already plays where an asset has them
(`fall_brace`, `wake_up`, `watch_glance`, `walk_start`, `jog`, `walk_stop`,
`walk_turn`), as long as the engine's table says; 21 of its own, which the
engine knows by name (`ClipId::BaskLoop` to `ClipId::SunHop`, "In the
app"), the 11 of its play ("Its play"), which take the slots of
`ClipId::OWN`, and its 7 idle scenes ("Its idle scenes"), last in the meta.

| Clip | Frames | What |
|---|---|---|
| `bask_loop` | 120 loop | Basking in the light (up toward screen right): eyes closed and a blissful smile, the pot tipped back a touch to face it, the two side leaves opened out wide, the one on the light's side reaching up to it, their faces turned up (`BASK_LEAVES`, so neither sinks behind the rim), the bud and the stem leaning over, the sunlit glow on; a slow sway, a long contented breath |
| `lean_to_light` | 48 | The light comes near: its eyes find it, a delighted gasp, and it turns to it, the bud and the stem leaning over and the leaves turning toward it, opening; it ends tipped to it, ready to bask (holds its last frame) |
| `bloom` | 150 | A task done: the bud swells 1.3 times and trembles, it rises proudly onto its toes and the bud pops open into a big flower (2.3 times the bud) with a burst of petals and pollen (`bloom_pop`), held up proudly, beaming, the leaves spread wide and its mittens on its sides, a slow proud sway; the petals close back, the flower shrinks back to a bud after them and it settles |
| `droop` | 60 | Ignored too long, or late at night: a long sigh and it wilts, the leaves sinking until they lie limp over its rim, the bud bowing, the pot slumping, tired half lids (holds its last frame) |
| `perk_up` | 45 | Out of its droop: its eyes pop open, it springs up, the leaves shooting up past where they belong and bouncing back, the bud springing, a little hop and a bright smile |
| `morning_stretch` | 75 | A plant's morning stretch: the pot leaning away, one leaf stretches out wide and flat, its face to you, and trembles, then the other, then the back one up tall, the bud reaching up; a yawn, both mittens up from its front, elbows soft, a happy shiver of its leaves |
| `pollen_sneeze` | 66 | Its bud tickles: it twitches, its eyes cross up at it, the bud half opens, ah... ah... choo: a cloud of pollen (`pollen`) and the stem recoils; a mitten rubs its cheek, a giggle |
| `leaf_shake` | 36 | Shakes its leaves out as a dog shakes itself: the pot twisting, the leaves flapping hard, and it settles with its leaves fluffed up (dry: its drops are the watering's) |
| `leaf_wave` | 60 | A wave at the pointer with a whole leaf: swung out to its side, its face to you, and wagged big like a hand, the pot leaning away under it, the bud nodding along |
| `hug_rim` | 60 loop | Held: it hugs its rim tight with both mittens, its leaves folded in close and trembling, eyes squeezed shut, the legs tucked up; now and then a peek down |
| `parachute_fall` | 30 loop | A long fall, brave: its leaves spread wide and flat over it like a parachute, the pot swaying under them, the mittens up holding on, the legs dangling |
| `plop_land` | 48 | A hard landing on its feet: plop, a deep squash, a few crumbs of soil fly (`crumbs`), the leaves slapping down and springing up; it checks its soil, pats its rim, relieved |
| `sleep_fold` | 90 | Asleep, it stirs (starts and ends in `sleep_loop`'s pose): a deep slow breath lifts its folded leaves, they fold in tighter, a mumble and a wriggle |
| `leaf_count` | 90 | Counting its leaves: a mitten held up to count on its nubs, a pump with each count; it looks at the leaf on screen right, which bobs twice as if to say here (one), at the other (two), then up for the back one, which it cannot find behind its bud, a puzzled look one way and the other, until it wags out from behind (three); a proud nod |
| `breeze_sway` | 120 | A little dance in a breeze: a breath of wind streams its leaves and bud over and it sways with it, eyes closed, smiling, humming; the breeze swings back and forth and it dances from foot to foot, its pot rocking, its leaves rippling one after the other, its mittens out soft; a gust, a little hop and a giggle; its leaves flutter back and it opens its eyes, delighted |
| `ladybug_peek` | 84 | A ladybug only it sees: something lands on its leaf, its eyes snap to it; it brings the leaf round in front of its face, mittens clasped, and follows the bug down the leaf and up its stem, the bud bowing to look, its eyes crossing; a giggle, it tickles; the bug flies off up and away, its eyes and bud after it, and it waves it goodbye with its other leaf |
| `sun_soak` | 54 | Soaking up the sun (the pointer near: its sun, the engine's lean toward it on top): a breath in, up on its toes, its leaves opening with their faces up and its bud lifting; its eyes close slowly in bliss and it glows warm; a contented sigh, its eyes open, fond |
| `bloom_show` | 78 | A proud little bloom, just because: it screws its eyes shut and squeezes, blushing, its bud trembling, and pops it open (`bloom_pop`, `pollen`); it peeks up at it, then shows it off to you, turning it one way and the other like a new hat, mittens on its sides; a shy giggle behind a mitten as it closes it, a pleased nod |
| `remark_leaf` | 36 | A remark said: it glances up at its bubble, its bud tipping up to it and the leaf on that side pointing at it twice; an earnest nod at you, the bud nodding after, the leaf coming down with a bounce |
| `leaf_high_five` | 40 | The pointer resting by its leaf (on its facing's side): a sparkle in its eyes, the leaf raised for a wind-up and slapped down flat against the pointer (`high_five`), up on its toes, a squeak; the leaf springs back quivering |
| `sun_hop` | 36 | Its sun right over its bud: it looks up, crouches and hops up to it (`jump`, `land`), its leaves and bud reaching up tall together, its mittens up from its front; it lands with a bob of its leaves, beaming |
| `stem_twirl` | 132 | A daydream: eyes drifting up and away, a mitten under its cheek, it twirls its stem round twice like a lock of hair, the bud circling, humming and blushing; it catches you looking: the stem snaps straight (`squeak`), and it looks away whistling, all innocence, then a shy smile back |
| `leaf_flop` | 162 | A leaf that will not stay up: its leaf on screen right flops limp and flat over its rim, face up, its tip hanging past it; propped back up with its mitten, let go carefully, its breath held; it stays, a proud nod, a beam at you, and behind its back it flops again; its eyes slide to it, a flat look at you, a determined shake of its pot and all three leaves spring up perky; one last suspicious look at the culprit |
| `soil_check` | 138 | A gardener's check: it peers into its pot, pokes a nub into its soil and wiggles it; the mitten held up to its eyes, its nubs rubbed: dry. Its leaves wilt and its bud bows; big hopeful eyes up at you, mittens clasped, a bob on its toes (water me?); a brave little smile |
| `leaf_fan` | 126 | Warm: a puff, half lids, its leaves sagging; its leaf on screen left raised by its brow, turned to its face over the rim and fanned fast, flapping face-on and edge-on, eyes shut in relief; then up by its bud, wilting too, fanned until it sways, perks up and opens a crack; a contented sigh |
| `bud_sniff` | 126 | Its stem bowed over so its bud comes down by its face, eyes turned up to it; sniff, sniff, the bud opens a crack with a breath of pollen (`pollen`), a long dreamy sniff, blushing; it swoons back on its heels, mittens out, the stem springing up, catches itself, and giggles behind a mitten |
| `root_wiggle` | 114 | Settling in like a plant putting down roots: a look at its feet, it treads them in, a twist of the toes and a heel up one foot then the other, its pot shimmying lower; eyes shut, blissful; then a shiver of delight runs up the pot, the stem and the leaves and pops out at its bud (`sparkle`), up tall, eyes bright |
| `leaf_polish` | 120 | A smudge on its leaf on screen right: a squint, the leaf laid over the front of its rim, its tip out to its mitten, a breath on it (hah) and a brisk rub back and forth; held up, it gleams (`tap`: a glint off its mitten), turned this way and that, admired; a proud nod and it goes back up |

And the slots:

| Clip | Frames | What |
|---|---|---|
| `walk_start` | 36 | Sets off from a standstill: an eager bob up onto its toes, the near foot steps out as the pot turns into its travel, and it lands in the waddle's first frame |
| `jog` | 20 loop | Its hurry waddle (two bouncing steps of 0.24 m, 0.72 m/s at 1x): quick little steps with a hop between, the pot leaning into its way, the arms tucked to the pot, the leaves streaming back |
| `walk_stop` | 36 | Out of the waddle's first frame: the feet come together as the pot turns back square to you, a bob, the leaves bouncing after, a pleased little nod |
| `walk_turn` | 30 | Turns round under way with a quick shuffle, square to you at the flip, the leaves swinging round after, into the waddle |
| `fall_brace` | 8 | The floor rushing up: the legs reaching down, the arms out, the leaves flung up, eyes squeezed (holds its last frame) |
| `wake_up` | 84 | Waking from `sleep_loop`'s pose: its eyes flutter open, a big yawn, its leaves unfold one after the other and stretch wide like a plant greeting the morning, the bud lifting; up onto its feet with a little hop and a happy squeak |
| `watch_glance` | 45 | A meeting soon, read off its leaves as off a clock's hands: the leaf on screen right stands up at twelve, its face to you, the other drops to nine and ticks up, tick, tick, tick, its eyes on it and its bud ticking with it; nearly time: a little gasp, a mitten to its mouth, the leaves springing; a look at you and an earnest nod |

### The jelly's clips, as Sprig

Every one of them is re-acted, a few worth naming: it sleeps sitting down on
its bottom, its leaves folded up like a plant at night and its bud nodding,
a slow breath lifting the plant and parting its folded leaves a little, the
bud raised, then closing them again (`sleep_enter`, `sleep_loop`); held
(`grabbed_kick`, `grabbed_dangle`) its mittens jolt up, elbows bent, and
straight onto its rim, its feet kicking, its leaves folding in over its soil;
falling (`fall_tumble`) its arms are up, elbows bent, and its leaves flung
up; it lands (`land_bounce`) with a squash of its clay, the arms out and down
for balance (never held out level and stiff), the leaves flopping and
springing up; on a wall a mitten is flat on it and its
leaves flattened along it; it hangs from the top edge by its stem hooked over
it, the mittens reaching up, the feet paddling; Done (`proud_bubble`) pops
its bud open into a flower and holds it proudly a moment, then closes it;
sad (`sad_droop`) it wilts; its snack (`eat_berry`) is a berry tossed into
its own soil, which drinks it in; the marble (`play_marble`) is scooped onto
a leaf and balanced there; it thinks with a mitten on its cheek, its bud
tipping like a question; during a call a mitten is over its mouth; it dances
as a plant in a breeze ("Its dance"); it sneezes with a jolt of
its whole pot (`idle_sneeze`); it trips and blushes and whistles
(`idle_trip`); its ta-da (`come_back_tada`) flings its mittens up and fans
its leaves out. It hides like a plant into its earth: a crouch with a
mischievous grin, the behaviour's hop with its mittens on its rim, and it
sinks straight down, its leaves last, folded up (`hide_burrow`); it peeks
(`peek_loop`, 0.32 m up in the floor) as a plant growing out of the ground:
only its leaves and its bud stick out, swaying, the bud turning round like a
periscope, its eyes over the floor when it rises; round a side edge
(`peek_side_loop`) its near leaf comes round first, held out level past the
edge like a hand feeling the air, then one curious eye.

Events: the jelly's names where they fit (`impact`, `dust_puff`, `snore`,
`sneeze`, `tap`, `pat`, `squeak`...) and its own (the meta lists them):
`bloom_pop`, `pollen`, `crumbs`, `drops`, `pour`, `blow`, `stretch`.

Every grounded clip keeps its body, its feet and its leaves over the floor
(the build's floor keeper lifts the cog where an in-between would sink them,
planted feet stay flat until they let go) and its hands out of its pot.

No leaf and not the bud ever goes into its pot, in any clip: not through its
wall, its rolled rim or its soil (the cavity over the soil is air). A side
leaf's blade starts inside the rim, so it droops only as far as it lies over
the rim: turned face up it lies flat over it, its tip just past it (the
`droop` and `spread` leaf poses are drawn so; the leaf on screen right is the
lower one and has the least room). The build's per-frame check measures every
vertex of each blade, of the bud and of its petals against the pot as it is
posed (the cog and crown blend inverted back to the pot's rest, then its
profile's distance field and the soil's top) and fails past 2 mm
(`LEAF_DEPTH_MAX`: a blade is 2.6 mm thick; `LEAF_TOUCH` would allow a clip a
deliberate rest on the rim, none needs it). The clips are authored with their
leaves over the rim; a build pass (`keep_leaves_out`) lifts a petiole about
its root on its own layer only where a spring's follow-through or a blend
between two poses would carry its blade in, smoothed over a few frames.

### Its idle scenes

Resting, now and then a fidget plays (every 20 to 60 s): a look round, a
scratch, a shift, or one of its idle scenes (`tools/blender/sprig_clips_idle.py`,
and its leaves shaken out, `leaf_shake`), never the same scene twice in a
row. Each is a tiny story with a payoff, played once, in place: it starts and
ends in its rest pose (`idle_breathe`'s, its leaves at rest and the bud
closed) so the engine crossfades it in and out, takes the springs, the
breath and the feet (layers `S B F`) and keeps the light's lean free (its
`ctrl_light.z` stays 0). Its stem, its leaves, its bud and its mittens act
them, the eyes leading and the plant following through after its pot:

- `stem_twirl`: a daydream, caught (the pointer has nothing to do with it).
- `leaf_flop`: the leaf on screen right that keeps flopping.
- `soil_check`: a nub in its soil, dry; a hopeful look up at you.
- `leaf_fan`: warm, its face and then its bud fanned with a leaf.
- `bud_sniff`: a sniff of its own bud, a swoon.
- `root_wiggle`: its feet treaded in like roots, a shiver up to its bud.
- `leaf_polish`: a leaf polished till it gleams.

They look at you or at themselves, never at the pointer: they need no
pointer near and play the same with one there. Half of its fidgets are one of its idle scenes, drawn like a deck: each once before any again, never the same twice in a row (`director::IDLES`); with Reduce Motion the lively ones are left out (`LIVELY_SCENES`). None of
Sprig's is a lively one.

## Its dance

When music plays it dances as a plant in a breeze, gentle, and for you:
`dance_loop` is a phrase of its own, four bars at 120 bpm (240 frames, 15
a beat; `tools/blender/sprig_clips_dance.py`), played at the tempo
(`dance_speed`). The engine counts a beat every 15 frames of the clip
whatever its length and spins it, now and then, on the last of its 16 beats (rare: never in a dance's first phrase, once a dance at most, three minutes at least after the last one, `spins_in`), hopping over the floor on one arc as it turns (`spin_hop`), never rolled along it
(`dance_turns`, `GUST_SPIN`, chosen in `body.rs` for a plant: a short
wind-up from beat 14.3, then the turn eased in and out from 14.7 to 15.9,
settled before the phrase ends, where the jelly whips round in a quarter
of a second): the phrase and the spin share one clock,
so the clip acts the spin and lands it on its frame 0. The pot hits the
beat (the end of its rock, a little bounce down) and the movement travels
up after it, as wind goes through a plant: the stem whips 4 frames later,
the leaves 3 to 5, the bud's nod 6.

| Beats | What |
|---|---|
| 1 | Lands out of the spin rocked over its left foot, still holding its rim, eyes shut; its leaves spring up and shiver, a puff of pollen from its bud, the mittens let go |
| 2, 3 | Rocks from foot to foot, 14 degrees and 4.5 cm aside, the free foot lifted out; the leaf on the high side flung up and turned to you, the low one folding, the back one swung over, the bud nodding; the mitten on the side it rocks to floats up to its rim like a dancer's, the other low. Eyes shut, smiling in the breeze |
| 4 | A little hop (6 cm) and a giggle, both mittens up, the leaves flung up and fluttering down |
| 5 to 7 | The sway again from the other foot, eyes open on you |
| 8 | The hop and the giggle |
| 9, 10 | For you: on its spot, bouncing, the mittens together under its smile, it turns its face to one side then the other, its head cocked that way, the leaf on that side raised like a hand and turned to you, the bud turning after it |
| 11 | Leans in to you, its head cocked deep, its bud bowed over, eyes sparkling, a mitten held out and its leaves fanned open: "you too?" |
| 12 | Straightens with a happy shrug of its leaves, the mittens parting |
| 13, 14 | The sway again, wider (16 degrees), a breeze rising through its stem, its bud and its leaves |
| 15 | A last rock, then the gust: it sits down into its pot and grabs its rim with both mittens, its leaves folded in, eyes squeezed shut, a brave little smile |
| 16 | The gust turns it round over the beat, holding on tight, its stem and bud pressed back against the turn; it lands on beat 1 |

Its window keeps every part in (no frame touches its edges in the reel's
`dance` shot); the build's per-frame check keeps it inside `REACH_MAX`, its
feet on the floor and its mittens out of its pot.

## Colours

Four variants, `terracotta` the default:

| Variant | pot | band | cheek | limb | soil | stem | leaf | petal | heart | iris | glaze |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Terracotta (Terre cuite) | `#D9773F` | `#F6DDB4` | `#FF8C7A` | `#C66A36` | `#5C3F2C` | `#5DA83A` | `#6CC24A` | `#FFD23F` | `#F08C2A` | `#4A2E1E` | 0.18 |
| Glazed (Céramique) | `#3F7FCB` | `#F4F6FA` | `#FF9AAE` | `#3570B8` | `#4C3527` | `#3B7A39` | `#2F7A3C` | `#FFFFFF` | `#FFCF3A` | `#1E2E4E` | 0.92 |
| Moss (Mousse) | `#8C9883` | `#CBD5BA` | `#FF9CA0` | `#7A8672` | `#4E3B2B` | `#7DB43B` | `#A8D94B` | `#FF8DBA` | `#FFE27A` | `#3E4A30` | 0.28 |
| Dusk (Crépuscule) | `#52525D` | `#8676B8` | `#E98AAE` | `#62626F` | `#2E2521` | `#2D6B66` | `#2B7B78` | `#9D6FE2` | `#FFD27A` | `#7ED6CC` | 0.48 |

Terracotta is an orange clay pot with a cream band, bright green leaves and a
sunny yellow flower; glazed a glossy blue pot with a white band, deep green
leaves and a white flower; moss a mossy green-grey stone pot, lime leaves and
a pink flower; dusk a charcoal pot with a violet band, dark teal leaves and a
violet flower. Fixed colours (the meta's `palette.fixed`): the pupil, the
eye white, the mouth's inside, pollen, water, crumbs.

The meta's `palette.app_slots` maps them onto the app's eight `Palette`
slots and `Variant::extra`: `body` the pot, `freckle` the band, `lining` the
soil, `cheek` the blush, `feet` the limbs, `loop_` the stem, the irises, and
`extra` the leaves and the petals. `palette.material_slots` names each
material's slot: `M_body` pot, `M_soil` soil, `M_feet` limb, `M_stem` stem,
`M_leaf` leaf, `M_bud` stem and heart, `M_petal` petal.

## Its toys

Built by `tools/blender/sprig_props.py` (`build_sprig.py --props-only`):

- **A watering can** (`prop_watering_can.glb`, the dish): a little terracotta
  plant saucer with a puddle in it (`prop_dish_saucer`, materials `M_saucer`
  and `M_water`) and three tiny tin watering cans (`prop_bite_0` to `_2`,
  `M_can`: its body a colour per can by its index, its rose and handle a
  darker tone by COLOR_0.r), each centred on its node where the jelly's
  berries sit, a long gooseneck spout rising out of its lower side to its
  rose (`sprig_spec.CAN_SPOUT`), pointing straight out from the saucer's
  middle: the engine turns a can in its mitten back by its spot's azimuth,
  so the clips hold every can as built, its spout toward +X.
- **A dandelion puff** (`prop_dandelion.glb`, the marble): the seed head as
  the one top node 0.040 m up, about 0.08 m across: its core and its seeds'
  fine stalks (`M_puff_seed`), each ending in a fluffy tuft, and a soft shell
  over them (`prop_dandelion_fluff`, `M_puff`, COLOR_0.g 1 the shell, drawn
  faint), so it reads as a ball of fluff at any size.

## Its play

Sprig plays with its toys its own way, not the jelly's scripts:
`sprig.play.json` (docs/creature.md, "Own play"), written by its build from
its play's clips (`tools/blender/sprig_clips_toys.py`). The toy is not in its
mesh: the engine draws it at `socket_toy`, on the `toy` bone, which each of
these clips keys frame by frame to where the toy is (lying still, riding a
point of a bone, the mitten, the leaf, or flying between two of them on a
puff's floaty arc); a can held by a mitten turns with it, the `toy` bone's
rotation being the can's tip: the engine draws a can held at
`socket_toy` turned as that socket is, so it pours (a sprig's alone; the
others' bites spin as their cues say). The can sits up on its mitten held
flat under it, the fingers cupped along its spout (`sprig_clips_toys.can_hold`:
the can 0.092 m over the palm's centre, rigid with the hand), so it is in its
hand wherever its arm gets to and never through it.

A dandelion puff floats (`behavior::toys::float`, and the clips' `_simulate`
the same): let go, it rises a little and drifts down slowly, 0.27 of
gravity's pull and never faster than 0.4 m/s, the air slowing it across over
0.6 s; it lands without a bounce and settles where it lands, and lies there 5
s before it goes. Its acts let it go gently, so it always comes down near it,
in its window. The play file's toy names are
`dandelion` and `watering_can` (`ToyLook::Dandelion`,
`ToyLook::WateringCan`); `tests/own_play.rs` also checks every built play
file against its clips as data.

**Its dandelion puff.** It notices it, plays four acts and finishes: two
take the puff off the floor, two send it off its leaf.

| Beat | Clip | Frames | What |
|---|---|---|---|
| notice | `puff_notice` | 54 | its eyes follow the puff drifting in, the bud tipping after it, a delighted gasp, the leaves fluttering, a hop of joy and its mittens clasped |
| act (free) | `puff_blow` | 66 | it bends over the puff at its feet and blows on it (`blow`): the puff hops up and floats off a little way (pushed off at 24, 0.35 by 0.45 m/s), it watches it settle, delighted |
| act (free) | `puff_toss_catch` | 72 | it bends and scoops the puff up in its mitten (into the hold at 14), tosses it up with a little hop, and it floats down onto its left leaf held out flat like a tray, a wobble, admired |
| act (held) | `puff_sneeze` | 66 | the puff on its leaf tickles: ah... choo, sneezed off the leaf (let go at 28) in a puff of pollen, floating down a little way off; a giggle |
| act (held) | `puff_flick` | 54 | a dip and a flick of the leaf sends the puff floating up (let go at 20), and it drifts slowly down by its feet; it watches it, its mittens clasped |
| finish | `puff_done` | 100 | if it still has it on its leaf, it lifts the leaf and lets it go gently (at 12); it watches it float down, mittens clasped under its smile, until it lands softly by its feet (about frame 74): a happy bounce on its toes, a contented sigh, a fond look at it lying there |
| give up | `idle_lookaround` | 72 | where did it go? a look round |

It plays the puff 0.26 m from its middle (by its left foot), facing it; the
acts are picked by weight (the toss and catch 1.2, the others 1), four rounds.

**Its watering can.** It notices the saucer, goes to it (the saucer's middle
0.33 m from its middle), and uses the three cans, an act a can.

| Beat | Clip | Frames | What |
|---|---|---|---|
| notice | `can_notice` | 54 | a look, a double take, its leaves straight up, sparkling eyes, a wriggle and an eager bounce on its toes, its mittens clapping |
| act | `can_water` | 100 | it bends sideways, a can hops up onto its mitten (into the hold at 16); it lifts it high at its side up on its toes, the pot leaning back away from it, its left leaf swung up out of the way, and tips it: its long spout sends a stream arcing up over its bud (`pour`, every other frame from 37 to 61), raining on its bud and its leaves; eyes closed in bliss, its bud lifted into the shower, a happy shiver, its leaves perk up and its stem grows a little; it lowers the can, used up, shrinking away in its mitten (eaten at 84), then shakes the droplets off (`drops`) |
| act | `can_drink` | 96 | it takes a can, lifts it to its rim and tips it, the spout over its soil, and pours it in (`pour`, a trickle): the soil darkens, its pot swells with each gulp, a shiver of joy up its stem and it grows a little; the empty can lowered, shrinking away in its mitten (eaten at 80), a satisfied sigh |
| act | `can_shower` | 96 | it takes a can, holds it up at its side and tips it, the stream arcing over its head, as it turns this way and that on its toes under the shower, its leaves spread to catch the drops; the can lowered, shrinking away in its mitten (eaten at 82), a little bow |
| finish | `can_done` | 66 | the last drops shaken off (`drops`), a pat of its soil, its bud opening halfway in a happy sigh of a bloom and closing |
| give up | `droop` | 60 | it wilts a little |

Its `eat_berry` and `play_marble` stay in the asset (every kind has the
jelly's clips): they play its toys only without its play file.

## Previews

`blender -b --factory-startup -P tools/blender/build_sprig.py -- --out
assets/creatures/sprig --previews . --anim` renders the stand-in sheets (the
rest from the front and at 3/4, a yaw sweep, the variants with blush, glow
and in bloom, a close-up of the face and the flower closed, half open and
open), a strip of every clip, and with `--anim` every frame of each clip, a
contact sheet and an MP4 (`WIBBLE_FFMPEG` names ffmpeg). `--rest-only` renders
the rest sheets alone (geometry, masks and rig, a quick look). The stand-in
is not the real look: the Metal shaders own it.

## Its voice

Gentle and caring: soft whole sentences, warm, often a thought for you at
the end, one plant image at most, never advice you did not ask for. Its
reference lines and how it speaks to an engine are in
`src/modules/brain/voice.rs` (`voice::SPRIG`), the lines it says without
one in `src/i18n/voices/sprig.rs` ("Il se fait tard, mes feuilles se
referment. Et toi, tu tiens le coup ?", "Je laisse l'idée pousser…").

It arrives after the welcome growing up out of the floor, and blooms
(`bloom_show`); it peeks during the welcome with two leaves and its bud
(docs/creature.md, "Backstage and arrival").

## In the app

Sprig is in `creature::kind::KINDS` (`kind::SPRIG`: its four variants
with its meta's colours, a test keeping them equal, `extra` its leaves and
its petals), offered in the chooser with its portrait. Its temperament
(`Temperament::SPRIG`) is earnest and curious: off eagerly on short quick
steps (0.17 m/s), it notices a pointer from farther and startles quickly,
turns quickly, rests long (3 to 8.5 s) and more often, hops small off a
wall, bounces little off one (a clay pot), and rests long enough after a
hard landing for its plop to play out. Its footprint
(`footprint::SPRIG`) is its pot, its leaves and bud and its stubby arms in
the jelly's window, held by the rim of its pot. Its toys: the watering
can as its dish, the dandelion puff as its marble, both played its own
way (`sprig.play.json`); it never hiccups suds.

**In the engine** (the director, `src/motion/director.rs`, its own clips
only where its asset has them, so no other kind ever plays them):

| Moment | Clip |
|---|---|
| a walk, its start, stop and turn, and in a hurry (a chase, a fast walk the jelly would roll) | `walk_waddle`, `walk_start`, `walk_stop`, `walk_turn`, `jog` (Melow's slots: it never rolls, its feet held on the floor by `Animator::plant_feet`) |
| Done (a timer done, a reminder done, the floor cleaned of suds: the app's task done) | `bloom`, on the overlay, in place of the proud bubble |
| held, after its kick | `hug_rim` |
| falling 0.12 s with 0.3 s or more still to fall (a drop from about 2 m up), not thrown sideways (1.5 m/s or more) | `parachute_fall`, then `fall_brace` |
| a landing at 6 m/s or more | `plop_land` (crumbs of soil, a pat) |
| let go (held since it last stood), once its landing has played out | `leaf_shake`: it shakes its leaves out |
| asleep 40 s, then every 35 to 80 s | `sleep_fold` |
| the Stretch, Sneeze, Hop, Wave, Balance, Hum, PeekAround, SlowBlink and Trip antics, every other time ("Its antics") | `morning_stretch`, `pollen_sneeze`, `leaf_shake`, `leaf_wave`, `leaf_count`, `breeze_sway`, `ladybug_peek`, `sun_soak`, `bloom_show` (`OWN_ANTICS`) |
| a petting over, and now and then among its fidgets | `leaf_shake` |
| the pointer resting 1.2 s within 0.9 m of its leaves (0.6 m over its feet), slower than 0.25 m/s, on its facing's side or over it | `lean_to_light` (held at its end), then `bask_loop` as long as it stays; 6 s before it turns to it again |
| the pointer resting 0.8 s by its leaf on its facing's side (0.25 to 0.5 m across, 0.45 to 0.75 m up from its feet) | `leaf_high_five`, then 12 s before the next |
| the pointer resting 0.8 s right over its bud (0.2 m across at most, 0.95 to 1.4 m up) | `sun_hop`, then 10 s before the next |
| a remark said | `remark_leaf`, on the overlay, in place of the shared glance up and two nods |
| left alone 8 minutes (no pointer within 1.6 m, no petting, no reaction), the pointer back near it | `perk_up` |
| a meeting soon, waking | `watch_glance` (its leaves a clock's hands), `wake_up` (the others' slots) |

### Its antics

The behaviour picks the antics (docs/creature.md, "Antics": rare, never
the same twice in a row, each with its own cooldown, Calm keeping the
gentle ones). Sprig acts each its own way under the jelly's names and
lengths, and nine slots take turns with a clip of its own
(`director::OWN_ANTICS`: the shared clip, then its own, and so on), so it
has nineteen, with its leaves shaken out among its fidgets besides:

| Slot | Sprig's act | Its other act |
|---|---|---|
| Stretch (Calm too) | up on its toes, mittens up, leaves fanned, a happy shake | `morning_stretch`: one leaf after the other stretched out wide, then the back one up tall, a yawn |
| Wave (the pointer near) | a mitten waved, the leaf on that side along | `leaf_wave`: a whole leaf wagged like a hand |
| Sneeze | the whole pot jolts, the leaves fly | `pollen_sneeze`: its bud tickles, half opens, a cloud of pollen |
| PeekAround | a mitten shading its eyes, the bud a periscope | `ladybug_peek`: a ladybug only it sees, walked up its leaf and stem, waved off |
| Hop | a tiny happy hop | `leaf_shake`: its leaves shaken out like a dog |
| Hum (Calm too) | humming, swaying foot to foot, one eye peeking | `breeze_sway`: a little dance in a breeze, its leaves streaming and rippling |
| Trip | trips over nothing, blushes, whistles | `bloom_show`: a proud little bloom, shown off like a new hat |
| Balance | on one foot, leaves out wide | `leaf_count`: counting its leaves on its nubs, the back one hiding |
| SlowBlink (the pointer near; Calm too) | a slow fond blink, its leaves relaxing open | `sun_soak`: soaking up its sun, eyes closed, glowing |
| CheckTime (a meeting soon; Calm too) | its mitten looked at as at a watch | |

Its events spawn its particles (their looks: "Its look"): `bloom_pop` a
pop ring, sparkles and a few petals at `socket_bud`, `pollen` a small
cloud of pollen there, `crumbs` a few crumbs of soil from `socket_soil`,
`drops` droplets off `socket_leaf_L` and `socket_leaf_R`, `pour` two
drops out of its can's rose (`socket_spout`) along its spout, lifted when it
points up so the stream arcs over its bud and rains on it and its leaves
(now and then a splash off its bud), a slow short trickle when it points
down into its soil (a clip keys a pour every other frame: a stream), `blow`
dandelion seeds off it; its `sneeze`
is a fan of pollen, not the jelly's spray; `stretch` is a sound (none
yet).

**Its lean toward the light** (`src/motion/light.rs`, from the meta's
`light_lean` and `leaves`, over every clip that leaves the plant free):
the pointer within 1.8 m of its plant's middle and slower than 0.6 m/s is
its sun, its pull whole within 0.9 m and fading out to the edge; else the
light is a little up, toward the top of the screen. A sun beside it or
under it still lifts its leaves a little (they reach toward it, never sink
to it). The stem, the bud and the leaves turn toward it on a spring
(1.6 Hz, settled in about 0.4 s); a clip that leans itself (`ctrl_light`
x, y: `lean_to_light`, `bask_loop`) gets only what it lacks toward the
pointer, its leaves never lowered; a clip that owns the plant
(`ctrl_light.z` 1: held, falling, clinging, hidden, asleep) is left alone.
The light flips with the facing, so the plant never jumps on screen when
it turns round. Late at night (the sky's night, 21 h to 6 h: the app
passes it as `Mood::night`) its leaves sink 0.6 of their `droop` pose and
its bud bows; left alone 8 minutes, 0.8; both ease in and out over a
second or two.

Its face decodes `ctrl_bloom` into `FaceParams::bloom_open` and
`bloom_pollen` for the shader; `ctrl_fx.y` (its sunlit glow) is the
jelly's `freckles`, `ctrl_fx.z` (wet) the jelly's `inner_light`.

Its habitat (`ui/design/habitat/sprig.rs`, docs/design.md, "The
sprig's greenhouse") is a sunny windowsill in a small greenhouse in the
morning: four themes of its own, one per pot (`sprig_tokens.rs`,
generated by `scripts/sprig-tokens.py`), Lora, Merriweather Sans and Red
Hat Mono, leaf-shaped pebbles, a sill for a ground, the glass's bars and
the sun's beams over the sky, a fern and its fiddlehead, a thumb pot with
a seedling, a seed packet and fallen leaves on the sill, dandelion seeds
drifting by, a window that unfurls like a leaf and a sprout on the
selected entry. The welcome draws it in two dimensions, sprouting out of a
striped seed.

## Its look

The renderer reads the meta's `palette.material_slots` (`M_body` pot,
`M_soil` soil, `M_feet` limb, `M_stem` stem, `M_leaf` leaf, `M_bud` stem
and heart, `M_petal` petal) and shades them as a potted plant
(`src/render/look.rs`, `shaders/sprig.metal`): a `pot` slot makes the
kind potted, and then its `limb`, `stem` and `leaf` are its own, not
Melow's. The jelly's light rig, ramp, edge by theme, tonemap and contact
shadow, nothing seen through the pot (no thickness pass, no ripples). Each
variant's `heart` and `glaze` come from the meta's `palette.variants`
(`look::Plant`, the variant known by its pot's colour), its pollen, water
and crumbs from `palette.fixed`.

- **Pot** (`plant_fragment`, the masks read in the body's half): a fired
  clay of its `body` colour, a fine grain and the soft clouds of its firing
  (none on Battery), its ridges a touch lighter (COLOR_0.g), the rolled
  rim lighter on its edge and darker inside the pot (COLOR_0.b). Where it
  is raw (mask R 0, under the wavy drip line) a touch deeper and drier;
  under a glassy glaze (a glaze of 0.6 and up: the glazed pot's) its foot
  the bare biscuit, a warm pale clay; the glaze pools in a thin deeper
  line along the drips. The glazed part is as glossy as its variant's
  `glaze`: a sealed satin on a terracotta (0.18), a glassy coat with the
  jelly's crisp highlights and a softened studio on the glazed pot (0.92).
  Raw clay and a matte glaze get a powdery sheen, a pale tone of the clay
  where the light grazes it. A stone pot (a grey clay: the moss pot's) is
  speckled, dark flecks and a few pale ones, and mottled a little more.
  The painted band (mask B), crisp, a touch glossier; hairline cracks (A)
  a darker tone, off the face (COLOR_0.a); the blush (G, `ctrl_fx.x`)
  grows from the cheeks' middle, nearly opaque, so it stays pink on a
  blue pot. Wet (`ctrl_fx.z`, after a watering) the raw clay darker;
  sunlit (`ctrl_fx.y`) the pot warmed.
- **Soil**: dark and crumbly, its clods (R) lighter and a few millimetres
  proud (in screen space, faded where finer than a pixel, not on
  Battery), damp patches (G) darker, pale grits (B), its edge in the
  pot's shade; watered, darker and glistening. Seen nearly edge on, it
  takes no edge light of its own.
- **Limbs**: the pot's clay a deeper tone, matte and grained, the soles
  lighter, a touch darker where they turn away so a mitten over the pot
  reads by its edge. **Stem**: a fresh satin green, fine fibres along it,
  a touch paler at its root, lit through a little.
- **Leaves** (`Variant::extra[0]`): waxy on top (a satin spot), paler,
  greyer and matte underneath (COLOR_0.g), the veins (R) a darker tone on
  top and paler under, the margin (G) paler; lit through from behind (the
  back light, or the key on its far side) a brighter, warmer green, the
  veins dark against it. Basking (`ctrl_fx.y`) they glow warmer and
  brighter, lit through twice as much.
- **Bud and flower**: the calyx the stem's green; the heart (COLOR_0.b 1,
  and the little dome in its middle) its variant's `heart`, dusted with
  pollen as `ctrl_bloom.y` rises, a little lit from inside while it is
  open; the stem's tip through it a deeper gold (its pistil) and, open,
  the sepals' tips standing round it a gold of it (its stamens). The petals (`Variant::extra[1]`) soft satin, their base deeper and
  toward the heart (G), fine streaks (R), the outer face greener near the
  base while the bud is closed, lit through; a pale flower (the glazed
  pot's white, the terracotta's yellow) on a light desktop a touch deeper
  and cooler toward its petals' edges, so its round holds against a pale
  wall at desktop size.
- **Eyes** (`plant_eye_fragment`): the jelly's eyes with clay lids of the
  pot's colour, lit as the pot round them toward the lens's rim, no coat,
  so a shut eye lies on the pot. **Mouth** (TEXCOORD_1): the jelly's
  shapes, its line a light tone of the stem on a dark pot (the charcoal's).

Its particles are a plant's (its dust told apart by the glyph its events
give it: `render::particles::POLLEN`, `CRUMB`, `SEED`, `PETAL`): its bloom
(`bloom_pop`) a pop ring, cream stars with a heart of pollen and a little
pop of eight petals that tumble down; its pollen (`pollen`, and its
sneeze, a fan of it out and up off its face) a cloud of golden motes,
deeper gold round their hearts on a light desktop, floating up as they
thin; a hard landing's `crumbs` six crumbs of soil thrown over its rim,
falling and resting on the floor a moment; its drops (`drops`, `pour`)
water, a deeper tone at their rim and a glint; the seeds it blows off its
puff (`blow`) dandelion seeds drifting; petting raises hearts of its
blush (no soap); its z a bold cream letter edged in a deep tone of its
leaves.

Its toys (`render::toys`): the saucer its pot's clay, as glossy as its
glaze, the puddle in it its water mirroring the sky; the three little
watering cans enamel (sky, sunflower, sage), their rose and handle a
darker tone (COLOR_0.r), drawn 1.25 times their prop's size on the saucer
and 2.1 times in its mitten, so they read at desktop size; the dandelion
drawn 2.2 times a marble (its bottom where it lies), its seeds (a dark
olive head, pale stalks, white tufts) under a faint shell of fluff, the
head bigger and the stalks and shell greyer on a light desktop so its
round holds there.

On Battery it skips the grain, the firing's clouds, the soil's relief and
the powdery sheen; its speckles cost nothing but on a stone pot. Asleep
it costs about 1.35 times the jelly's GPU time on Battery and 1.9 times
on Balanced (`render_jelly --kind sprig --timing`).

`cargo run --release --example render_jelly -- <out> 2 --kind sprig`
draws its stills and its own clips (`--clip bloom@0.35,0.5,0.75` a moment
of a clip in every variant); `toys_snapshot -- <out> 3 --kind sprig` its
toys.
