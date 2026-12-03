# Caillou

Caillou is the second kind of wibble: a living pebble-geode, shy and clumsy.
A smooth rounded stone shell, warm grey with faint speckles, a geode opening
on its top, tilted 20 degrees toward the viewer so the desktop sees into it
(the cracked agate rim, the crystals growing out of it), full of faceted
crystals that stand up over its head like a little crown, stubby arms and
legs, and a face like the jelly's. This page
describes its asset: what the build makes, and the contract the motion
engine and the shaders read. The build is `tools/blender/build_caillou.py`
(`tools/blender/README.md`), its constants `tools/blender/caillou_spec.py`,
and everything below is also in `assets/creatures/caillou/caillou.meta.json`.

## A stone, not a jelly

The shell is one rigid piece: every vertex of `caillou_body` rides the `cog`
bone alone. No clip squashes it past 3 percent (a thud on a hard landing,
`squash.limits` [0.97, 1.03] in the meta), and the meta asks the runtime's
squash layer to keep to the same limits, with no hole or eye counter-scale.
Its life is in tilts and rolls about its heavy centre, in its quick little
arms and legs, its face and its crystals: the stone eases in and out and
settles late, the limbs snap and overshoot, landings hit in one or two
frames with a thud, a dust puff and a rocking settle.

## Numbers

- 0.81 m tall with its crystals (the shell alone 0.675 m), 0.67 m wide,
  0.49 m deep: in the jelly's window, so its window and pocket fit.
- Origin on the ground between its feet; glTF space as the jelly's: Y up,
  facing +Z, its left (`_L`) toward +X.
- Roll radius 0.30 m. Walk: 0.10 m strides, 0.25 m/s at 1x.

## Its weight

Its kind entry carries its own temperament and footprint
(`Temperament::CAILLOU`, `footprint::CAILLOU`, `src/creature/`); the
jelly's are what they were.

- **Temperament**: a stone gets going over 0.6 s (eased in, where the
  jelly is at its pace at once) and waddles at 0.17 m/s (the jelly 0.21),
  shorter strolls (0.4 to 2 m), longer rests (3.5 to 9.5 s against 2.2 to
  6.5) and naps (30 to 90 s), and picks a rest or a nap a little more
  often. Carried, it swings slower and more damped (0.95 Hz, damping 0.3),
  leans less; thrown, at 12 m/s at most. It hardly bounces off a wall
  (0.18 of its speed back), needs a faster throw to hang on an edge
  (2.2 m/s) and lets go sooner (0.8 to 1.8 s), slides down faster, hops
  off smaller (0.8 to 1.2 m/s); lands and rests a little longer; turns in
  0.3 s; chases the pointer at 0.75 m/s with smaller pounces (0.9 m apex).
- **Footprint** (meters, at size 1; points are times 150): its body
  0.68 x 0.68 from the ground; hit boxes the body, its crystals (0.30 wide
  from 0.64 to 0.81 up) and its arms' band (0.90 wide from 0.14 to 0.38
  up); held by the top of its shell (0, 0.60), `socket_grab`; its flanks
  on a wall at (0.341, 0.36), `socket_cling_L` and `_R`; its mitten
  leading at (0.43, 0.228); its speech point over its crystals at
  (0, 0.90), `socket_chat`; it rolls on 0.30. The window, the pad and the
  top edge contact (0.948) are the jelly's.

## Parts and materials

| Object | Material | What |
|---|---|---|
| `caillou_body` | `M_body` | the shell with its geode bowl; masks, COLOR_0, the mouth decal on TEXCOORD_1 |
| `caillou_crystals` | `M_crystal` | 12 hexagonal crystals with pointed tips, flat shaded (each facet its own vertices) |
| `caillou_eye_L`, `caillou_eye_R` | `M_eye_L`, `M_eye_R` | lenses the shader draws the eyes on, as the jelly's |
| `caillou_arms`, `caillou_legs` | `M_feet` | the mittened arms and the stubby legs, a matte clay |
| `caillou_pebble` | `M_feet` | the little pebble it juggles (0.11 m across, big enough to read on the desktop), on the `pebble` bone: inside the shell, out of sight, in every other clip |

`M_crystal` is new: the asset loader reads it as `MaterialKind::Other("M_crystal")`.

## Masks and vertex data

`caillou_masks.png` (1024 x 512, RGBA, non-colour), sampled with
TEXCOORD_0 of `caillou_body`:

| Channel | Region | Palette slot |
|---|---|---|
| R | the agate band round the geode's cut (its inner wall and lip) | `rim` |
| G | the cheeks: the blush, times `ctrl_fx.x` | `cheek` |
| B | 120 faint speckles (their strength baked in), none on the face or in the geode | `speckle` |
| A | the geode's bowl, 1 deep inside; `ctrl_fx.z` lights it from within | `cavity` |

UV0 wraps the shell round its left-right axis (the poles hide under the
arms, the seam under its belly). COLOR_0 of the shell: R ambient occlusion,
G convexity (0.5 flat, 1 the lip's ridge), B height over the shell, A the
geode's proximity (where the crystals' light spills on the stone). COLOR_0
of the crystals: R a fixed random shade per facet (sparkle), G the crystal's
id `(i + 0.5) / 12`, B along the crystal (0 its foot, 1 its point). COLOR_0
of the eye lenses: B and A the shell's normal under each vertex (glTF x and
y as `0.5 + 0.5 n`), so their lids lie flush with the stone. The shell's AO
leaves the lenses out: no dark ring round a shut eye.

## Data bones

The jelly's names and meanings, so the face and the gaze work unchanged:
`ctrl_gaze`, `ctrl_lid_L`, `ctrl_lid_R`, `ctrl_mouth` and `ctrl_fx`. There is
no `ctrl_film`. Two channels change what they light:

- `ctrl_fx.y`, the jelly's freckles, lights Caillou's crystals: 0..1 how
  lit, 1.x a chase of light round the crystal ids (the thinking ring). What
  lights the jelly's freckles when it is happy lights Caillou's crystals.
- `ctrl_fx.z`, the inner light, glows in the geode's bowl.

One bone is new, `ctrl_geode`: x the bristle, -1..1 (1 the crystals splay
open and stand taller, -1 folded in; the clips bake the same pose into the
`crystal_*` bones, and the meta's `crystals.bristle` and `crystals.fold`
give it for the runtime), y the flicker, 0..1 (how much the crystal light
jitters: panic), z the crystal mode, an enum keyed constant: calm, twinkle,
flicker, breathe, flash, dim.

## Bones and sockets

`root`, `cog` (the rigid shell), `geode` and its four crystal clusters
`crystal_mid`, `crystal_L`, `crystal_R`, `crystal_back`, `eye_L`, `eye_R`,
`arm_L_01`, `hand_L`, `arm_R_01`, `hand_R`, `leg_L`, `foot_L`, `leg_R`,
`foot_R`, `pebble` (the juggled pebble, under the cog), and the six data bones. No crown, belly bar, pillars, hole, film,
cheek or antenna bones: the motion engine's layers that move them have
nothing to move, and a look turns the stone and the eyes.

The jelly's nine sockets, in Caillou's places: `socket_grab` at the top of
the shell (it is picked up by its top), `socket_cling_top` at its tallest
crystal's point (the marble balances there), `socket_bubble`
over the crystals (sparkles rise there), the cling sockets on its flanks,
the hands at its mittens, the mouth and the speech point as the jelly's.
Two more for its play: `socket_palm_L` and `socket_palm_R`, each mitten's
centre, where it holds a pebble or a shard ("Its play").

It hangs from the top edge by its left mitten, not by a crystal:
`hang_top_loop` tips the stone 38 degrees over under its left flank and
stretches that arm straight up from high on the flank, its mitten's tip
0.035 m over the highest crystal point (the crystals folded in, so none
pokes over the edge), the other arm dangling and pawing, the legs hanging
straight down and paddling; `hang_snap_drop` starts from that pose, the
mitten slips, the stone rights itself as it drops. With no stem to
stretch, the runtime raises it until its hook is on the edge, the
footprint's ceiling: for a kind without a stem, the hook is the highest of
`socket_cling_top` and its mittens in the first pose of `hang_top_loop`,
a mitten 0.03 m under its tip so it grips over the edge
(`motion::hang_hook`); the swing pivots there.

## Clips

All 45 of the jelly's clips, with the same names, lengths, loops and
layers (the behaviour times the antics by them; its dance is a longer
phrase of its own, "Its dance"), acted as a stone, 26 of its own, and the
12 of its play ("Its play"):

| Clip | Frames | What |
|---|---|---|
| `roll_start` | 14 | tucks into a pebble to roll when it hurries (ends in `roll_loop`'s pose) |
| `roll_stop` | 24 | pops out of the roll onto its feet, a clunk, a rock, a dizzy blink |
| `stumble_catch` | 40 | a toe catches mid-walk, arms windmill, a quick foot saves it |
| `fall_brace` | 8 | the floor rushing up: eyes squeezed shut, mittens up and back, legs reaching down (holds its last frame) |
| `land_heavy` | 40 | a hard landing: a thud, a big dust puff, the legs buckle onto its round bottom, a rocking settle, a shake of the head, heaved back up |
| `shy_peek` | 84 | sees the pointer, hides its face behind its mittens, peeks, hides again, comes out |
| `shy_hide_loop` | 60 loop | face hidden behind its mittens, a peek now and then |
| `dare_touch` | 72 | gathers its courage, stretches a mitten to the pointer, taps it, startles and hops back, peeks from behind its mitten, beams, shuffles back |
| `happy_glow` | 48 | its crystals light up softly and twinkle, ^^ eyes, a hug of itself |
| `blush_shy` | 54 | a deep blush, a look away, a scuffing foot |
| `delighted_bristle` | 36 | the crystals snap open with a flash, a happy shiver |
| `grabbed_panic_loop` | 24 loop | carried fast or shaken: full panic |
| `dust_off` | 60 | after a tumble: pats itself (puffs of dust), brushes its crystals, chin up |
| `sleep_turn` | 90 | stirs in its sleep (starts and ends in `sleep_loop`'s pose) |
| `wake_shy` | 66 | wakes from `sleep_loop`'s pose: one eye, then the other, sees you, blushes, hides behind its mittens, heaves itself up with a shy smile |
| `idle_polish` | 96 | breathes on a crystal and polishes it, admires the sparkle |
| `idle_rock_back` | 90 | sits down too hard, tips over onto its back, rocks back up |
| `idle_juggle` | 90 | brings a pebble out from behind its back, juggles it mitten to mitten, throws it too high: clonk on its crystals; rubs them, sheepish |
| `idle_roll_fun` | 84 | tucks in and rolls one way, the other way and back for fun, pops out way too dizzy, staggers, shakes its head, grins |
| `watch_glance` | 45 | a meeting soon: a glance at its wrist as at a watch, oh!, the crystals blink twice like a clock, a nod |
| `idle_crystal_count` | 165 | counts its crystals, a mitten up at each as it rings: one, two, three... three? again, faster: three; one is missing: a gasp, a look all round the floor and under a foot; the one at the back it cannot see rings by itself: four! mittens to its cheeks |
| `idle_nod_off` | 156 | dozes off standing: heavy lids, its light breathing low, a nod and a jerk back, then tipping further and further over its feet until a foot stamps forward to catch it; clunk, wide awake; did anyone see? you did; very, very awake, then a sheepish smile |
| `idle_rumble_blame` | 144 | a rumble runs through it, its geode glowing from inside; a look down at its tummy, another rumble, a glance at you; it points at the floor, frowning, and stamps on it twice (dust); smug, mittens on its hips; a third little rumble gives it away |
| `idle_wave_mistake` | 132 | waves back at someone off to its side, up on its toes; a look behind it: the wave was for someone else; the mitten still up turns into a scratch of its crystals, whistling; the blush catches up, mittens together, a scuffing foot |
| `idle_growth_spurt` | 150 | a tingle, and pop: its middle crystal shoots up a third taller with a flash, a startled hop; it touches it, preens on its toes; the crystal shrinks back and it droops; it strains, trembling, its geode glowing, and every crystal bursts open in a flash; a happy bounce |
| `idle_just_a_rock` | 168 | feels watched and plays at being just a rock: limbs pulled in, crystals folded and dark, eyes shut, down on the floor with a clunk; one eye opens a crack and shuts; its blush and its crystals' glow creep back despite it; a sheepish giggle, it unfolds and heaves itself up |

### Its antics

The behaviour picks the antics (docs/creature.md, "Antics": rare, never
the same twice in a row, each with its own cooldown, Calm keeping the
gentle ones); Caillou acts each its own way, under the jelly's names and
lengths, and two of the slots take turns with a clip of its own
(`director::own_antic_clip`: the shared clip, then its own, and so on),
so it has twelve, with its eight idle scenes besides ("Its idle scenes"):

| Slot | Caillou's act |
|---|---|
| Stretch | up on its toes, arms in a V, a heavy flop back down that rattles its crystals |
| Wave | a shy little wave at the pointer, half hidden, a blush |
| Sneeze | dust tickles, ah... ah..., ATCHOO: a puff of dust blown out of its mouth, a jolt that hops the stone, a rub of its nose |
| PeekAround | startled by a glint off its own crystals: a jump, a thud, a look behind each way, then it understands, a giggle; every other time `idle_roll_fun` |
| Hop | a tiny happy hop, a thud and a puff of dust |
| Hum | humming eyes closed, rocking foot to foot; then it rolls its eyes up to its crystals breathing light, mittens to its cheeks, smitten |
| Trip | trips over nothing, a hop, plonks on its bottom, dazed; up, pats the dust off, chin up, mittens on its hips; sees you saw, blushes |
| Balance | practises being brave: feet wide, arm pumps, crystals bristling, a hero pose; sees you watching, blushes, hides its face; every other time `idle_juggle` |
| SlowBlink | looked at a while: a slow blink, the blush creeps up, its eyes slide away and back, a mitten to its cheek, a scuffing foot |
| CheckTime | looks at its mitten as at a watch, taps it, holds it to its ear |


Events: the jelly's names where they fit (`impact`, `land`, `jump`, `tada`,
the berry and marble events at the same frames), and its own:
`dust_puff` (at its feet), `sparkle`, `crystal_flash`, `tap`, `pat`,
`clunk`, `sneeze_dust` (a puff from its mouth). The meta lists them.

Two of the shared clips carry more than the jelly's: `proud_bubble` (Done:
a timer done, a reply ready) lights its crystals all at once and hops,
and `peek_loop` rides 0.19 m up in the floor, so where the jelly's
antenna loop shows over the floor its crystals do, and risen to look its
mittens grip the floor's edge, with a shy glance away and a blush.

### Its idle scenes

Now and then at rest (docs/animations.md, "At rest") it plays one of its
idle scenes among its fidgets: a little story of a shy, clumsy stone alone
on a desk, played once from `idle_breathe`'s pose and ending in it, in
place (its feet never travel), so the mixer crossfades it in and out
unseen. `idle_polish` and `idle_rock_back` were the first two; six more
(`tools/blender/caillou_clips_idle.py`) each tell a tiny story with a
payoff. The stone tips about its feet or its hips rather than about its
middle, so its weight reads; its limbs are quick, its crystals ring.

| Clip | Frames | Layers | Events | The story |
|---|---|---|---|---|
| `idle_crystal_count` | 165 | S B F | `sparkle` 127, `crystal_flash` 138 | it counts its crystals, a mitten up at each cluster as it rings and lights, tipping toward it: one, two, three; a puzzled tilt; again, faster: three. A gasp, its crystals jittery; a look all round the floor, a foot lifted to peer under it; the cluster at its back, which it cannot see, rings by itself (sparkle): four! ^^ eyes, mittens to its cheeks, a happy wiggle |
| `idle_nod_off` | 156 | S B | `clunk` 98, `crystal_flash` 99 | its lids grow heavy, its light dims into a slow breathe; a first nod over its hips and a jerk back; eyes shut, a little o of a mouth, it tips further and further until a foot stamps forward to catch it (clunk, a thud); it whips upright, crystals flickering; its eyes dart one way, the other, and meet yours; a blush, stiff and very awake up on its toes, then a sheepish smile |
| `idle_rumble_blame` | 144 | S B | `clunk` 10, `clunk_2` 40, `clunk_3` 78, `dust_puff` 78, `clunk_4` 89, `dust_puff_2` 89, `clunk_5` 113 | a rumble shivers through it, its geode glowing from inside; frozen, it looks down at its tummy, mittens on it; another rumble; a glance at you, a blush; it frowns and points at the floor beside it, and stamps on it twice (dust), chin up, mittens on its hips, smug; a third little rumble gives it away: mittens to its cheeks, eyes shut, crystals folded |
| `idle_wave_mistake` | 132 | S B | - | someone off to its side (screen right) seems to wave: it lights up and waves back with all its heart, up on its toes; the wave slows, its eyes go past, it looks behind itself: the wave was for someone else; the mitten still up turns into a scratch of its crystals, whistling, eyes elsewhere; the blush catches up, mittens together, a scuffing foot, a shy glance at you |
| `idle_growth_spurt` | 150 | S B | `crystal_flash` 21, `clunk` 27, `tap` 51, `sparkle` 52, `crystal_flash_2` 104, `sparkle_2` 105, `clunk_2` 111, `dust_puff` 111 | a tingle in its crystals, and pop: its middle crystal shoots up a third taller with a flash; a startled hop; it peers up at it cross-eyed and reaches up to touch it (a sparkle off its mitten): taller! it preens on its toes; the crystal shrinks back with a fizzle and it droops; it strains, eyes squeezed shut, trembling, its geode glowing hotter, and every crystal bursts open in a flash; a happy bounce, mittens to its cheeks |
| `idle_just_a_rock` | 168 | S B | `clunk` 22, `dust_puff` 22, `clunk_2` 118 | it feels watched: freezes, wide-eyed, and drops to the floor as just a rock, limbs pulled in, crystals folded and dark, eyes shut; very still; one eye opens a crack, you are still there, it shuts; its blush creeps up and its crystals glow back on despite it; it gives up with a sheepish giggle, unfolds, heaves itself up, a mitten to its cheek |

Half of its fidgets are one of its idle scenes, drawn like a deck: each once before any again, never the same twice in a row (`director::IDLES`); with Reduce Motion the lively ones are left out (`LIVELY_SCENES`). `idle_growth_spurt` and `idle_rumble_blame` are lively ones.

The scenes use only its own parts and the events it already has; the
build checks them as every clip (feet planted and unskating, never under
the floor, mittens out of the stone).

## Colours

Four variants, `amethyst` the default:

| Variant | Stone | Speckle | Rim | Cavity | Crystal | Glow | Cheek | Limbs | Iris |
|---|---|---|---|---|---|---|---|---|---|
| Amethyst (Améthyste) | `#A59C94` | `#6F665F` | `#EEE6F4` | `#47305F` | `#9A6AD8` | `#D9BCFF` | `#F2899C` | `#807163` | `#7A5CC6` |
| Citrine (Citrine) | `#C9B899` | `#8F7C5D` | `#FFF4DC` | `#6A4718` | `#F2A63A` | `#FFE08C` | `#F0897A` | `#A18C66` | `#C07A2A` |
| Aquamarine (Aigue-marine) | `#8E9BA5` | `#5C6873` | `#E2F4F3` | `#1C4C54` | `#4CC0BC` | `#A9F6EE` | `#F0919F` | `#5F7281` | `#2E8E94` |
| Rose quartz (Quartz rose) | `#DAD1CB` | `#A79B95` | `#FFF0F4` | `#7B3D53` | `#F1A2BE` | `#FFD8E6` | `#F27C95` | `#AB998E` | `#C65E7E` |

## Its voice

Shy and a little clumsy: short soft sentences, one pause (…) at most, a
small sorry now and then, its mittens and its crystals now and then; never
shy about a figure, and bad news first with a short sorry. Its reference
lines and how it speaks to an engine are in `src/modules/brain/voice.rs`
(`voice::CAILLOU`), the lines it says without one in
`src/i18n/voices/caillou.rs` ("La batterie est pleine… mes cristaux
brillent un peu.", "C'est fait. J'espère que ça te va.").

It arrives after the welcome rolling in, pops out of its roll and hides
behind its mittens (`shy_peek`); it peeks during the welcome with its
crystals and its eyes (docs/creature.md, "Backstage and arrival").

## In the app

Its kind is `creature::kind::CAILLOU` (`src/creature/kind.rs`), offered in
the chooser once `assets/creatures/caillou/caillou.glb` is there. The
motion engine reads its meta as any kind's (`src/motion/meta.rs`):
`rigid`, the squash limits, no simulated bones, the 0.30 m roll radius. It
knows its 20 clips (`ClipId::RollStart` to `ClipId::WatchGlance`, after the
45 shared ones, `ClipId::shared`) and its events (`DustPuff`,
`Sparkle`, `CrystalFlash`, `Tap`, `Pat`, `Clunk`, `SneezeDust`). The director plays them
only where the asset has them (`src/motion/director.rs`), so the jelly's
graph and its random draws are what they were:

| Clip | When |
|---|---|
| `roll_start`, `roll_stop` | around every roll: tucked in, then popped out (in place of the jelly's dizzy chance) |
| `stumble_catch` | on a walk past 2.5 s, about once in 25 s of walking |
| `fall_brace` | falling, the last 0.2 s before it meets the floor (the time from its height and speed under gravity, `Cue::impact_in`) |
| `land_heavy` | a landing at 6 m/s or more; `dust_off` after it when it was at 10 m/s or more |
| `grabbed_panic_loop` | held and carried faster than 0.6 m/s, until carried slowly for 0.8 s |
| `sleep_turn` | asleep 40 s, then every 35 to 80 s |
| `wake_shy` | waking, in place of `sleep_enter` played backwards, at its own pace and with no stretch after it |
| `blush_shy`, `happy_glow` | petted: a blush first, a glow once the petting ends |
| `idle_polish`, `idle_rock_back` and its six newer scenes | among the idle fidgets (every 20 to 60 s: half of them are a scene, drawn like a deck; "Its idle scenes"; no film bubble) |
| `shy_peek`, `shy_hide_loop`, `dare_touch` | the pointer still (under 0.5 m/s) within 0.9 m of its middle for 1.2 s while it rests: a peek, its face hidden 2 to 4 s, a dared touch, then 40 to 90 s before the next; in the dared touch the runtime carries its brave hop toward a pointer out of reach (0.22 m at most, while its feet are off the floor, undone by the startled hop back) and aims and stretches its mitten at the pointer in the screen's plane, so it meets it for the tap |
| `delighted_bristle` | the Delighted reaction, on the overlay |
| `watch_glance` | the MeetingSoon reaction, on the overlay (in place of the knock on the glass) |
| `idle_juggle`, `idle_roll_fun` | the Balance and PeekAround antics, every other time |

`dust_puff` and `pat` throw `ParticleKind::Dust` (a soft warm grey puff,
`fx.metal` kind 8), and `sneeze_dust` a wider puff from its mouth;
`sparkle` and `tap` sparkles; `clunk` is a sound (none
yet) and `crystal_flash` the shader's. `FaceParams` decodes `ctrl_geode`
(`bristle`, `flicker`, `crystal_mode`: `CrystalMode`), and the mixer keeps
its mode whole.

A rigid body rolls on its shell: the motion engine measures its outline on
its roll alone (`motion::outline`), the limbs tucked in, and lowers it onto
the ground as well as lifting it; `roll_start` puts the shell on the floor
itself as the legs tuck, and the runtime's lowering takes over as it fades
out. The lowering lasts only as long as `roll_loop` holds its legs in: as
the roll ends it eases back up while the legs unfold, and any turn with
its legs out (the roll's end settling, the dance's spin) stands on its
outline on its feet (`Outline::support_tucked`), so its feet never go
through the floor. It has weight on its feet too: a change
of speed on the ground (a start, a stop) rocks it about its feet, its top
lagging a start and running on past a stop, then settling (a spring of
2.2 Hz, at most 0.12 rad; not in a roll, nor on the frame it lands).

It dances as a stone, a phrase of its own ("Its dance"). Its spin, rare,
is heavy (`body.rs`, `STONE_SPIN`): a beat leaning back, the
whole turn eased in and out over a beat and a half (0.75 s at 120 bpm), a
half beat to settle, where the jelly whips round on the last beat.

## Its dance

A stone dances because it cannot help it, and it is a little embarrassed
to be seen. It never leaves the ground with both feet. `dance_loop` is a
phrase of its own, four bars at 120 bpm (240 frames, 15 a beat;
`tools/blender/caillou_clips_dance.py`), played at the tempo
(`dance_speed`). The engine counts a beat every 15 frames of the clip
whatever its length and spins it over the last bar (`dance_turns`,
`STONE_SPIN`): the phrase and the spin share one clock, so the clip acts
the spin and lands it on its frame 0. Every stomp is on the beat (the foot
down, a thud, the crystals' flash); the arms come 3 frames after it, the
crystals ring 2 frames after it.

| Beats | What |
|---|---|
| 1 to 4 | Stomps from foot to foot, tipped 19 to 20 degrees over the foot that lands and 5.5 cm aside, the other foot lifted out to its side under the raised edge of its shell, the arm on that side thrown up and the other down: a seesaw. The crystals flare on each stomp and ring after it. Eyes shut, a shy smile |
| 5 to 7 | The same, getting into it: tipped 21, 23, 25 degrees, eyes open on its feet, a bigger smile, a blush; on 6 and 7 both arms thrown up beside its crystals, a little woo |
| 8 | Too far: the stomp lands and the shell keeps going, up to 38 degrees on one foot, the other kicked out, both arms windmilling, eyes wide, an O, the crystals flickering |
| 9 | Catches itself with a clumsy double stomp: the free foot down early, the other on the beat, square, a thud, a flash and a puff of dust; frozen half a beat, its eyes slide to you, a deep blush, a sheepish smile, mittens held together in front of it |
| 10 | A small stomp (10 degrees), testing, its mittens parting for balance |
| 11, 12 | Reassured, it lets go: square on both feet, both mittens up beside its crystals, it rocks its whole shell from side to side on every half beat like a pair of maracas (10 degrees each way, 2 cm), the crystals jingling after it and pulsing with light, a sparkle. The shake is a half beat long, so it still reads drawn at 15 frames a second (Saver), a fast tempo included |
| 13 | One more stomp |
| 14 | Plants both feet square on the beat, arms drawn in, a determined pout; the crystals charge as the engine leans it back |
| 15, 16 | The heavy turn, arms out like a tightrope walker, eyes wide, impressed with itself; it lands with a thud, a flash of its crystals, a puff of dust and sparkles, a relieved smile, and lifts its foot for beat 1 |

Its window keeps every part in (no frame touches its edges in the reel's
`dance` shot); the build's per-frame check keeps its feet on the floor,
unskating, and its mittens out of the stone.

## Its look

The renderer reads the meta's `palette.material_slots` (`M_body` stone,
`M_feet` limbs, `M_crystal` crystal) and shades them as a mineral
(`src/render/look.rs`, `shaders/stone.metal`), under the jelly's light rig,
ramp, edge by theme, tonemap and contact shadow:

- **Stone**: matte, a faint polish (a broad soft sheen, not the jelly's
  crisp coat), a warm terminator, a little bounce light in the shadow
  side, nothing seen through (no thickness pass). AO and convexity from
  COLOR_0 (creases a touch darker, ridges rubbed lighter), a faint mottle,
  the speckles of mask B, the agate band of mask R (`Variant::extra[0]`,
  fine wavy bands round the geode, faded where finer than a pixel, a
  little more polish), the bowl of mask A (`Variant::extra[1]`, lit by
  `ctrl_fx.z` and the crystals), the blush of mask G times `ctrl_fx.x`, the
  mouth decal; the crystals' light spills on the stone round the opening
  (COLOR_0.a).
- **Lids**: the stone's, lit with the shell's normal under the lens (its
  COLOR_0.ba) instead of the lens's dome, with the stone's bounce and
  polish and no glint, so a shut eye is a line drawn on the stone, not a
  bump; its ^^ and its closed eyes are a bolder ink stroke than the
  jelly's (0.075 of the lens against 0.045) in a soft crease, and a blink
  shuts to the same bold ink.
- **Clay** (arms and legs): matte, AO where they meet the shell, a tone
  darker than the stone (the `Limbs` column), their outline darkening
  softly where they turn away, so a mitten over the face, the juggle, the
  glance at its wrist and the grip on an edge read at desktop size.
- **Crystals**: flat facets, each its own shade (COLOR_0.r), deeper at the
  foot, clearer toward the point; the studio reflected in each facet, a
  crisp highlight on the facets that face the key's mirror direction, a
  little light through them. Their light (`ctrl_fx.y`, a chase round the
  crystal ids above 1) evens the facets out into one luminous colour of
  the crystal and its glow, strongest toward the points, and past 0.2 a
  soft halo rises behind them (a sprite behind the geode, hidden where the
  body is). The modes of `ctrl_geode.z` blend in: twinkle (points of light
  over the facets), flicker (each crystal jitters on smooth noise, the
  halo with them, never off), breathe (a slow swell out of step crystal to
  crystal), flash (a swell toward white), dim (duller, unlit).
  Every amount is eased frame to frame (`look::CrystalLight`: up in about
  0.1 s, down over 0.35 s), so no key ever switches the light on or off.

**Its toys** (docs/creature.md, "Toys"): "Offer crystal shards", a little
slate of its stone's darker tone with three shards of its crystal on it
(big enough to read in its mitten), the shards glossy and lit from within in
its crystal's light; and "Roll a pebble", a river pebble between its stone
and its speckle with a pale quartz band. No suds: it never hiccups. Built
with it (`tools/blender/caillou_props.py`: `prop_crystals.glb`,
`prop_pebble.glb`; `--props-only` builds only them). It plays with both its
own way, never the jelly's scripts ("Its play" below).

## Its play

Caillou plays with its toys as a shy, clumsy stone would
(docs/creature.md, "Own play"): its build writes `caillou.play.json`
(`tools/blender/caillou_play.py`) from its own clips
(`tools/blender/caillou_clips_toys.py`), each beat one clip, the toy taken
into a mitten, let go or eaten on the clip's frames. Its arms are short and
its legs stubby, so to reach a toy on the floor the heavy stone tips over
onto its near foot, the far foot lifting off as a counterweight, and
stretches a mitten down; a toy in its mitten rides at its palm
(`socket_palm_L`, `socket_palm_R`, the mittens' centres), never across its
belly or behind it. The toy lies on its left (screen right as it faces
right), 0.40 m from its middle for the pebble, 0.36 m for the slate.

**The pebble**: a little stone like itself, a friend.

| Beat | Clip | Frames | What it does, what the pebble does |
|---|---|---|---|
| notice | `pebble_notice` | 54 | startled, crystals pricking up, mittens to its cheeks; a look one way, the other; its eyes sparkle, a blush, a tiny shy wave |
| act, weight 2 | `pebble_poke` | 72 | tips over to it, a mitten out, hesitates, a glance at you, pokes it: the pebble rolls off a little (0.5 m/s, let go on the floor where it lies); eep, upright, hides behind its mittens, peeks after it, giggles |
| act, weight 2 | `pebble_roll` | 96 | tips down low behind it, one eye shut and its tongue out, lines it up; draws back and pushes: the pebble rolls away (0.9 m/s); a mitten to its brow like a visor, it watches it go, its crystals breathing light, rocking on its feet |
| act, weight 1.5 | `pebble_polish` | 150 | takes it in its mitten where it lies, bends close and breathes on it (hah), rubs it round and round on the floor under its mitten; lifts it by its face: it gleams, its crystals twinkle back; puts it back down where it took it |
| act, weight 1.5 | `pebble_cuddle` | 132 | takes it up to its cheek, eyes shut, leaning into it, its other mitten on its other cheek, rocking a little, its geode glowing soft; puts it back down and pats it twice |
| finish | `pebble_bye` | 66 | a contented sigh, its crystals breathing; a little wave to it, a blush |
| give up | `toy_sigh` | 48 | a sigh, its arms droop, a little kick of its foot, a glance down |

Three or four acts, the pebble free at its feet after each (it goes after
it again when it rolled off).

**The crystal shards**: it eats them, shyly.

| Beat | Clip | Frames | What it does, what the shard does |
|---|---|---|---|
| notice | `shards_notice` | 54 | its crystals spring open and flash, mittens to its cheeks, eyes sparkling, a little hop of joy, a thud; a shy look round (for me?), a blush |
| act, weight 2 | `shard_nibble` | 102 | tips down to the slate and takes a shard, holds it to its mouth, the other mitten tucked in; three tiny crunches, its geode lighting up from inside a little more each time, the shard gone at the third; a gulp, a happy wiggle |
| act, weight 2 | `shard_light` | 114 | takes a shard and lifts it high by its face, turning it (2.5 rad/s): it sparkles, its own crystals twinkle back; pop, into its mouth, crunch crunch, cheeks pink, a delighted shiver that flashes its crystals |
| act, weight 1 | `shard_secret` | 108 | takes a shard, holds it to its chest and looks round, left, right; turns its back half to you, hunched over it, and crunches it; its crystals light up and give it away; a glance back at you: caught, mittens to its cheeks, a deep blush |
| finish | `shards_glow` | 72 | pats its belly twice (a puff of dust), its geode glowing full from inside; a tiny hiccup of sparkles, a mitten to its mouth, a giggle |
| give up | `toy_sigh` | 48 | as the pebble's |

One shard an act, three acts: the play ends with the last shard.

The twelve clips are Caillou's own (`caillou_only` in the meta), in the
engine's slots for a kind's own play (`ClipId::OWN`), on the stone's
layers (squash and breath only, no look, no foot layer). Their events:
`tap` (sparkles off the mitten at a poke, a push, a nibble), `pat` (a puff
of dust), `sparkle`, `crystal_flash`, `dust_puff`. The build checks them as
it checks every clip (its feet never slide or sink, a mitten never sinks
into the stone, arms within their reach), and `tests/own_play.rs` checks
the play file against the built asset; `tests/caillou_asset.rs` that each
toy is played through its own clips, a pebble taken where it lies and let
go after each act, each shard taken eaten.

Its particles are a stone's: `Dust` is a flat cumulus of its dust colour
(the meta's `palette.fixed.dust`), lit from above, thrown out past the
shell in a burst (more and farther after a hard landing), slowed at once,
swelling and drifting up a little as it fades within half a second;
sparkles take its crystals' light; petting raises small hearts of its
blush colour that fade (no soap, no pop); its z, chat and proud bubbles are
bubbles of crystal light, their glyphs in its crystal colour; a droplet is
a chip of light.

Its four variants' agate and bowl colours come from `Variant::extra`
(`render::Colors` finds the variant that wears the palette); a recolor
sweeps out from the geode.

Its windows wear its habitat (docs/design.md, "The caillou's riverbed"):
four stone themes, Fraunces, Karla and Spline Sans Mono, cut-stone
pebbles, crystals and a cairn on the riverbed, flecks of crystal dust, a
window that cracks open across before it lifts. The welcome draws it in
two dimensions, climbing out of a stone nodule that cracks like a geode.

`cargo run --release --example render_jelly -- <out> 2 --kind caillou`
draws its stills, its own clips (`contact_own.png`) and its turn from every
side and from above (`contact_turn.png`);
`cargo run --release --example jelly_reel -- <out> roll,grab,thud,pet,shy,delight --kind caillou`
plays it through the motion engine and the renderer.
