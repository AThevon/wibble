# Tiggy

Tiggy is the third kind of wibble: a round young tiger cub, cocky and
mischievous ("Cocky and mischievous", "Fier et espiègle"). One chubby
rounded mass for its head and body, round ears, stripes, a cream muzzle,
bib and belly, whiskers, little arms with paws, little legs, and a tail
that tells its mood. This page describes its asset: what the build makes,
and the contract the motion engine and the shaders read. The build is
`tools/blender/build_tiggy.py` (`tools/blender/README.md`), its constants
`tools/blender/tiggy_spec.py`, and everything below is also in
`assets/creatures/tiggy/tiggy.meta.json`.

## A soft cub

The body is soft, between the stone and the jelly: the clips squash and
stretch the cog within 0.86 to 1.14 (`squash.limits`; into a landing, off a
leap, a startle), the feet kept on the floor. The head is the crown bone
over the neck (z 0.43): the lower half of `tiggy_body` rides the cog, the
upper half the crown, blended through the neck, so a head turn or a tilt
bends the one rounded mass, and the runtime's look turns the crown as the
jelly's. The cheek ruffs ride `cheek_L` and `cheek_R` a little (the
runtime's cheek springs jiggle them). Its timing is a cat's: still, coiled
anticipation, a snap into the pose in 2 to 4 frames, an overshoot, a
settle; the tail and the ears follow through after everything (the clips
bake a spring lag down the tail chain and on the ears).

## Numbers

- 0.835 m tall with its ears (the head 0.796 m), 0.67 m wide at the cheek
  ruffs, about 0.5 m deep: the jelly's footprint, so its window and pocket
  fit; the tail curls up on its right side (screen left facing right) out
  to x -0.42. No clip reaches farther than 0.56 m sideways, with the body
  turned as the runtime turns it (25 degrees into a gait's travel and the
  look's 10): the window is 1.2 m wide (the build checks every frame;
  only the clips at a screen edge, the side peek, the wall cling and the
  top hang, are let off).
- Origin on the ground between its feet; glTF space as the jelly's: Y up,
  facing +Z, its left (`_L`) toward +X.
- Walk (`walk_waddle`): 0.10 m strides, 0.25 m/s at 1x, upright. Its other
  gaits are in the meta's `gaits` (strut, prowl, stalk, and on all fours
  its gallop, 0.42 m strides, 0.9 m/s at 1x, with its ways onto all fours
  and back up: "Its gallop").

## Parts and materials

| Object | Material | What |
|---|---|---|
| `tiggy_body` | `M_body` | the head-body mass: masks, COLOR_0, the mouth decal on TEXCOORD_1 |
| `tiggy_ears`, `tiggy_arms`, `tiggy_legs`, `tiggy_tail` | `M_feet` | the same fur and the same mask atlas (TEXCOORD_0) |
| `tiggy_eye_L`, `tiggy_eye_R` | `M_eye_L`, `M_eye_R` | lenses the shader draws the eyes on, as the jelly's |
| `tiggy_nose` | `M_nose` | a soft rounded triangle, a little glossy |
| `tiggy_whiskers` | `M_whisker` | three thin ribbons a side, both faces, on `whisker_L` and `whisker_R` |
| `tiggy_pebble` | `M_prop` | the pebble it knocks off the edge (`knock_off`), on the `pebble` bone: inside the belly, out of sight, in every other clip |

`M_nose`, `M_whisker` and `M_prop` are new: the asset loader reads them as
`MaterialKind::Other`.

## Masks and vertex data

`tiggy_masks.png` (1024 x 1024, RGBA, non-colour) is one atlas for every
furry part, sampled with TEXCOORD_0: the body in the lower half (its UV0
wraps it round its left-right axis from (0, 0, 0.36), the seam under its
belly), the tail, arms, paws, legs, feet and ears in tiles of the upper
half (`masks.tiles`). The channels mean the same on every tile:

| Channel | Region | Palette slot |
|---|---|---|
| R | the stripes: bands round the back and flanks tapering toward the front, round the back of the head, three strokes down the forehead, a stroke from each temple, two across each cheek ruff; rings round the tail and its dark tip; bands on the arms and legs; the backs of the ears | `stripe` |
| G | the cheeks: the blush, times `ctrl_fx.x` (the body only) | `cheek` |
| B | the cream: muzzle and chin, cheek ruffs, throat, bib and belly, two brow spots; the paws' undersides, the feet, a fringe round each inner ear, the spot on the back of each ear | `cream` |
| A | the skin: the inner ears, the paw pads and the foot pads (a big pad and four toe beans each) | `skin` |

Where R, B and A are 0 the fur takes its base colour (`fur`); each mask's
edge has a little fur wobble painted in. COLOR_0 of the body: R ambient
occlusion, G convexity, B height over the body, A the face plate (keep the
fur smooth there). COLOR_0 of the ears, arms, legs and tail: (AO,
thickness, part id, along): part id 0.125 arms, 0.375 legs, 0.625 tail,
0.875 ears; along 0 at the root to 1 at the tip (the tail's puff grows
toward its tip, the ears let light through toward theirs).

## Data bones

The jelly's names and meanings, so the face and the gaze work unchanged:
`ctrl_gaze`, `ctrl_lid_L`, `ctrl_lid_R`, `ctrl_mouth` and `ctrl_fx`. There is
no `ctrl_film`. What changes:

- `ctrl_mouth.x` gains a shape, 8, the roar: wide open, two little fangs on
  top, the tongue. Tiggy's smile (0) is a cat's mouth under the nose (a
  philtrum and two small arcs).
- `ctrl_fx.y`, the jelly's freckles, is a warm glint over Tiggy's fur
  (0..1 a level, 1.x a sweep of light across it: proud, a ta-da); `ctrl_fx.z`
  is eye shine, the pupils catching the light (stalking, mischief).
- `ctrl_gaze`'s scale x, the pupil, may narrow toward a cat's slit under 0.75
  (smug) and round out past 1.3 (hunting).

One bone is new, `ctrl_tail`: x the swish, 0..1 (how much swish the runtime
may add over the clip's own tail), y the puff, 0..1 (startled: the shader
swells the tail and roughens its edge; the clips also bake a uniform
swell of `tail_01`), z the tail's mood, an enum keyed constant: relaxed,
proud, swish, puffed, wrapped, low, lash.

## Bones and sockets

`root`, `cog` (the body), `crown` (the head) with `cheek_L`, `cheek_R`,
`eye_L`, `eye_R`, `ear_L`, `ear_R`, `whisker_L`, `whisker_R`; `arm_L_01`,
`hand_L`, `arm_R_01`, `hand_R`; `leg_L`, `foot_L`, `leg_R`, `foot_R`; the
tail chain `tail_01` to `tail_05` (connected, under the cog); `pebble`
(under the cog); `toy` (under the root, no mesh: it carries its toy's path
through its play clips, "Its play"); and the six data bones. No belly bar, pillars, hole, film
or antenna: the layers that move them have nothing to move.

The meta's `ears` gives the ear poses the clips use (up, perk, alert, flat,
back, droop, smug) as bone rotations, and its `tail` the tail moods
(rest, proud, happy, swish, low, level, puffed, question, nose, down,
strut, hang, crouch, stream, behind, wrap) as points and bone rotations, with the spring the clips bake for its
follow-through (2.6 Hz, damping 0.32, a phase step of 0.9 rad down the
chain) for a runtime swish to match.

The jelly's nine sockets in Tiggy's places, and one more: `socket_grab` at
the scruff (it is picked up as its mother would), `socket_cling_top` over
its head where its raised paws grip the top edge (`hang_top_loop` holds
them there; with no stem the runtime raises it until that point is on the
edge), `socket_bubble` between its ears, the cling sockets on its flanks,
the hands at its paws, the mouth and the speech point as the jelly's, and
`socket_tail_tip` on `tail_05`, and `socket_toy` on `toy`, where its play
holds its yarn or its feather (at rest on the floor 0.30 m ahead).

## Clips

All 45 of the jelly's clips, with the same names, lengths, loops, layers
and events (the behaviour times the antics and the swap by them; its
dance is a longer phrase of its own, "Its dance"), acted as a cocky cub, and 45 of its own (ten of them its play with its toys, "Its
play"; four its gallop, "Its gallop"; seven its idle scenes, "Its idle scenes"). `fall_brace` and `watch_glance` keep the
names the engine already plays where an asset has them (Caillou's), so it
braces for the floor and glances at its wrist with no engine change; the
others want the engine to learn their names (the meta's `director_slots`
proposes where each plays):

| Clip | Frames | What |
|---|---|---|
| `stalk_crouch` | 40 loop | Stalking the pointer toward +X: turned three quarters toward it (24 degrees, the runtime's travel yaw on top), squashed low, shoulders rolling, one paw set down slowly at a time, the head dead level and the eyes locked on, the tail low round its side and hooked, its tip whipping (0.05 m a step) |
| `butt_wiggle` | 24 loop | Coiled to pounce, turned three quarters toward it (34 degrees): down low on its paws, the rear swinging and rolling side to side, the feet treading, the tail tip lashing, the pupils huge and the eyes catching the light |
| `pounce` | 60 | The pounce, from the wiggle: a last squeeze down, a spring toward +X (pounce, frame 4), the body pitched far over toward it and stretched long, both paws reaching ahead, the legs trailing, down paws first (land, frame 16), pinning its prey; a peek under its paws: nothing there. A blink, a glance at the pointer just ahead, and it plays it off: sits up, licks a paw (lick), chin up, eyes half shut, looking anywhere but at it, the tail flicking; a sly glance back |
| `pounce_catch` | 60 | The pounce that lands on the pointer (Catch), from the pounce's landing pose (its frame 16): paws down pinning it, a peek under them: got it! Eyes wide, a grin; then a proud little hold, both paws kept pressed on it, rear up and wiggling, chin up, a smug look at you, the tail curled proud and flicking, a glint; let go, a paw lifts to peek once more, a pat (tap), and it sits up pleased, paws on its hips |
| `strut` | 32 loop | Showing off toward +X (two steps of 0.10 m): chest out, chin up, eyes half shut, a swagger of the hips over each step and a bounce, the arms swinging wide, the tail tall and curled, swaying |
| `prowl` | 40 loop | Sneaking toward +X (two steps of 0.07 m): low, on tiptoe, each foot lifted high and set down slowly and silently, a pause on each, the head held steady and low, eyes narrowed, the tail low and level with its tip curling |
| `gallop` | 14 loop | In a hurry toward +X, on all fours (one stride of 0.42 m a loop): a half bound, the front paws landing one after the other, the body pitched over them nose down and bunching, the hind feet swinging in under its belly and landing together as the front lift, a push, the chest up and a flight stretched out long, the front paws reaching ahead, the hind legs kicked out behind; the head forward, nose down, ears back, the tail streaming out behind and up, its counterweight |
| `gallop_drop` | 14 | Onto all fours from standing: a turn into its travel first, then a dip over a few frames and a lean into it, the paws swung back, a push off its hind feet and it is off, stretched out, the front paws reaching (ends in the gallop's frame 4) |
| `gallop_rise` | 20 | Back onto its hind legs as the gallop slows to a walk: the front paws brace, the hind feet come in under it, the weight rocks back onto them and the chest comes up tall, chin up, a step and it walks on (ends in its walk's first frame) |
| `gallop_skid` | 40 | Stopped dead at a gallop: a skid on four paws in a puff of dust (dust_puff, frame 2), the body running on over them, the rump sinking onto its hind feet; the weight rocks back onto them and up it comes, chest out, turned back to you, a little settle, paws on its hips, a proud chin up and a slow blink (ends at rest) |
| `land_cat` | 40 | A hard landing (impact) taken like a cat: down on its feet in a superhero pose, turned three quarters toward screen right, one paw on the floor ahead, the other arm flung back and up, a knee down, the head turned to you, chin up, a dust puff; it holds it a beat (a glint), then rises, turns back to you, paws on its hips, with a smug flick of the tail |
| `land_overdo` | 54 | A superhero landing that overdoes it: the pose, a wobble forward, too far, and it topples over onto its side, legs in the air, dizzy; it springs back up, dusts itself off and poses as if that was the plan |
| `grabbed_cool` | 60 loop | Held and playing it cool: arms crossed, chin up, eyes half shut and turned away, 'I meant to be up here'; the legs swinging idly, the tail hanging and swishing slowly side to side, one slow unimpressed blink, a glance down, a smug look back at you |
| `grabbed_flail` | 36 loop | Carried fast: a burst of flailing, both paws whirling in whole circles up beside its head out of step, legs bicycling, a wide open mouth, the body jolting, ears flat, eyes huge, tail puffed and thrashing; then it snaps its arms across, chin up, a cool face, holding it a beat with a tremble and one eye twitching (the tail still thrashing gives it away); it cracks, and flails again |
| `fall_brace` | 8 | The floor rushing up: paws reaching down and out, legs stretched for it, the tail up for balance, ears back, eyes fixed on the landing spot (holds its last frame) |
| `wake_up` | 84 | Wakes from sleep_loop's pose: an ear twitches, one eye opens, the head comes up, a yawn with its fangs; it rolls up to sit and stretches, arms high, the head thrown back, eyes squeezed shut, trembling at the top with its tail up straight; lets go with a shiver, hops to its feet and gives you a look as if it had been awake the whole time |
| `tiny_roar` | 66 | Rears up, a huge breath, claws flung up and wide, ears flat, brows down and the biggest roar, held a beat... and out comes a squeak (squeak). Frozen, ears up, a blush; a look round; then it snaps into its fiercest pose (roar), claws out, as if the squeak was the scary part, and holds it with a growl of a tremble |
| `sleep_curl` | 90 | Stirs in its sleep: a twitch of the ear, it rolls a little onto its back with a paw stretched out and kneading the air, a mumble, then curls up tighter and flicks its tail back over its nose (starts and ends in sleep_loop's pose) |
| `ear_twitch` | 16 | An ear twitch, any time, awake or asleep: the right ear flicks back and out, the left answers |
| `tail_chase` | 78 | Spots its own tail: a stare, a wiggle, a pounce at it (pounce); round and round after it, faster, two turns, the tail always just out of reach; it stops dizzy, spirals in its eyes, its head going round, a wobble, a plonk onto its bottom (dust_puff); a shake of the head, and it gets up smug as if it had won |
| `groom_paw` | 84 | Grooming: licks its paw three times (lick), wipes it over its face and back over its ear, the ear folding under it and springing up; again; then a satisfied look |
| `snub_turn` | 120 | The snub: a flat stare at you, a slow judging blink, then hmph, chin up, head turned away, eyes shut, arms crossed; one eye cracks open and slides back to you; caught, it shuts and turns further away; then a sly grin back at you |
| `sniff_stink` | 126 | Sniff sniff: it follows a smell to its own paw, and pulls the stink face (one eye squeezed shut, the mouth hanging open on its fangs, the paw held out at arm's length), frozen; then a suspicious squint at you and a pointed paw: was that you? It fans the air under its nose, chin up |
| `crab_hop` | 108 | Spooked by nothing: a freeze, then the Halloween cat, arched up, fur and tail puffed, a hiss, two stiff sideways bounces away; a bold hop back at it and a stamp (dust_puff, frame 69): nothing; it deflates, shuffles round to you and smooths its bib |
| `knead_biscuits` | 136 | Making biscuits: eyes shut in bliss, a blush, its paws knead the air in front of its tummy one after the other (pat, frame 20), slower and dreamier, the tail tip quivering; one eye opens: you saw. Frozen, wide-eyed; it turns it into a boxer's one-two, paws on its hips |
| `fly_snap` | 150 | A fly only it sees: its eyes and head follow it round, the ears after it; a swipe, missed; a clap in front of its face (pat, frame 66), a peek inside: empty; it buzzes past again and its jaws snap it out of the air; a chew, a gulp, a lick of its lips (lick, frame 122), smug |
| `loaf_doze` | 168 | If it fits it sits: down into a round loaf, paws tucked on its lap, the tail wrapped round, a slow blink; its head nods lower and lower, and it jerks awake, looking round as if it never slept; again, and it gets up and shakes it off |
| `tail_scold` | 144 | Its tail acting up: the tip twitches, it freezes when looked at; it rises again, a glare, and it sinks innocently to the floor; it creeps up and tickles its ear; grabbed, held up in its fist and told off with a wagging claw; let go, it slinks off low; a smug look at you |
| `knock_off` | 90 | The cat thing: it sets a little pebble by its feet, stares right at you, and without looking pushes it toward the edge with one paw (tap), a pause, a nudge (tap), still staring; the last tap sends it over (pebble_drop); a slow, satisfied blink |
| `flex` | 60 | Shows off its muscles: a double biceps, the arms up and the paws curled in toward its head, chest out, three pumps, a wink, a glint over its fur and a sparkle, the tail curled proud |
| `stretch_cat` | 75 | A proper cat stretch, turned three quarters toward screen right so it reads: front-low, its paws walked far out ahead, chest to the floor, rear and tail up, a squeaky yawn (squeak); then the back stretch, leaning back with one hind leg stretched out behind; round to you again and a shake |
| `yawn_big` | 60 | The biggest yawn: the head thrown back, the mouth wide open with its fangs and curled tongue, ears flat, eyes squeezed; it ends in a squeak and a lip smack, eyes heavy |
| `strut_lap` | 84 | A proud strut lap on the spot: chest out, chin up, eyes half shut, a full circle in twelve swaggering steps, the tail tall and curled, a glance back over its shoulder as it shows you its back; round to you again, a paw on its hip, the other flung out, a wink, a glint sweeping its fur (sparkle) |
| `swat` | 24 | The pointer in reach of its paw as it hunts: from the wiggle it rears up a little and swats at it toward +X, the leading paw out with its claws (tap), then again, quicker; back down coiled |
| `watch_glance` | 45 | A meeting soon: a casual glance at its wrist as at a watch, a double take, ears up, eyes wide, oh!; it sees you saw, lowers the paw slowly and nods as if it had known all along, chin up, eyes half shut |

### Its antics

The behaviour picks the antics (docs/creature.md, "Antics": rare, never
the same twice in a row, each with its own cooldown, Calm keeping the
gentle ones). Tiggy acts each its own way under the jelly's names and
lengths, and six slots take turns with a clip of its own
(`director::OWN_ANTICS`: the shared clip, then its own, and so on), so it
has sixteen, with its idle scenes among the fidgets besides ("Its idle scenes"):

| Slot | Tiggy's act | Its other act |
|---|---|---|
| Stretch (Calm too) | onto its toes, arms high, a squeaky yawn, a good shake | `stretch_cat`: the big cat stretch, turned three quarters |
| Wave (the pointer near) | a cool salute off its brow, a wink and a click of its tongue | `flex`: a double biceps at you, three pumps, a wink, a glint |
| Sneeze | ah... ah..., a kitten sneeze that startles it: a jump, everything bristling, a crouch with its claws up, glaring round for whoever did that; nobody; a sheepish rub of its nose, chin up | `tiny_roar`: the biggest roar comes out a squeak, then its fiercest pose, held |
| PeekAround | an ambush from behind nothing: ducked behind a wall only it sees, paws hooked over it, a sly peek round its side, a butt wiggle, then RAWR over it, claws up, its fiercest pose, hands on hips: did you jump? | `strut_lap`: a proud strut lap on the spot |
| Hop | batting at a sparkle: a twinkle over its head, a wiggle, a hop and a swat up past its brow with each paw (the shoulder slid up the body, the little arm at full stretch), a pop; its empty paw, pleased anyway | |
| Hum (Calm too) | humming, eyes closed, the tail conducting; one eye opens to see if you listened | |
| Trip | treads on its own tail mid-strut: a yelp, a flop flat on its tummy; up quick, a look round, and it sits and grooms a paw with great care, one eye sliding to you | `tail_chase`: round and round after its tail until dizzy |
| Balance | up on one foot, the tail its balancing pole, a big wobble saved, a ta-da | `knock_off`: the pebble pushed off the edge, staring at you |
| SlowBlink (the pointer near; Calm too) | a cat's slow I-trust-you blink | |
| CheckTime (a meeting soon; Calm too) | a glance at its paw as at a watch, looks away, the double take; it sees you saw, buffs its claws on its chest, a slow knowing nod | |

Coming back it lands in a ta-da, paws flung up, a wink and a glint. It
burrows head first with a butt wiggle, and peeks with its ears and its eyes
first: `peek_loop` rides 0.30 m up in the floor, so its ears and the tops
of its eyes show over it, narrowed and sly, sliding one way then the
other, the ears swivelling and now and then flattening as if it stalked;
risen to look, its paws grip the floor's edge and a mischievous grin
shows. Round a side edge, an ear and one eye, a paw on the edge.

Done (a timer, a reply ready), it hops into a victory pose: one paw
punched high (straight up beside its head, the shoulder slid up the body
and the little arm at full stretch, not flung out sideways), the other on
its hip, chin up, the tail shooting up and curling over, two pumps of the
fist, a glint and a sparkle (`proud_bubble`).

Events: the jelly's names where they fit, and its own (the meta lists them):
`dust_puff`, `squeak`, `roar`, `pounce` (its feet leave the floor: the
runtime may carry it toward the pointer), `tap`, `pebble_drop`, `lick`,
`snore`, `sparkle`, `chomp`, `pat`.

Every grounded clip keeps its body and its feet over the floor (the build's
floor keeper lifts the cog where an in-between would sink it), and its
paws out of its body.

## Colours

Four variants, `amber` the default:

| Variant | fur | stripe | cream | skin | nose | cheek | whisker | iris |
|---|---|---|---|---|---|---|---|---|
| Amber (Ambre) | `#F08A2E` | `#4A2A1C` | `#FFF0D9` | `#F2A8A0` | `#D9737A` | `#FF8C8C` | `#FFF8EE` | `#7FB23A` |
| Snow (Neige) | `#F4F1EC` | `#5D6E84` | `#FFFFFF` | `#F4B8BE` | `#E58C9C` | `#FF9AA8` | `#B8C2CF` | `#4C9BE0` |
| Golden (Doré) | `#F2CC7E` | `#A8622E` | `#FFF6E2` | `#F0B2A2` | `#D88478` | `#FF9C88` | `#FFF8EC` | `#3FA88C` |
| Midnight (Minuit) | `#3C3A44` | `#6B4A72` | `#9C96A6` | `#B9848E` | `#8E5E6E` | `#E0788C` | `#D8D4DE` | `#B8D84A` |

The meta's `palette.app_slots` maps them onto the app's eight `Palette`
slots and `Variant::extra`.

## Its voice

An impatient player: very short, imperatives and quick questions, two
exclamation marks at most, every figure whole, never rushing you over
something personal. Its reference lines and how it speaks to an engine are
in `src/modules/brain/voice.rs` (`voice::TIGGY`), the lines it says
without one in `src/i18n/voices/tiggy.rs` ("Terminé ! On s'étire, et on
attaque la suite ?", "Plié !").

It arrives after the welcome at a gallop, coils, pounces onto its spot
and overdoes the landing (`land_overdo`); it peeks during the welcome with
its ears (docs/creature.md, "Backstage and arrival").

## In the app

Its kind is `creature::kind::TIGGY` (`src/creature/kind.rs`): "Tiggy" in
both languages, "Cocky and mischievous", "Fier et espiègle", its four
variants with the meta's colours (a test keeps them equal), offered in
the chooser with its portrait once `assets/creatures/tiggy/tiggy.glb` is
there. Its habitat (`ui/design/habitat/tiggy.rs`, its four themes in
`tiggy_tokens.rs`) is a jungle clearing of its own: its fonts, a foliage
ground, the paw marker, pollen motes and a window that crouches then
pounces out (docs/design.md, "The tiggy's clearing").

**Its temperament** (`Temperament::TIGGY`) is a lively cub's: off at once
(no `stroll_start`) at 0.25 m/s, its walk's speed, longer strolls, rests
of 1.4 to 4.2 s, catnaps of 18 to 55 s, more marble play; a quick turn
(0.16 s) and startle (0.35 s); a springier swing when carried (1.3 Hz),
a longer kick; bigger hops off a wall (1.4 to 2.1 m/s), and more often a
hop than a slide; a sure grip on an edge (from 1.6 m/s, 1.2 to 2.8 s); a
short rest after a landing, a longer one after a hard one (so
`land_overdo` plays out); a hunt at 1.05 m/s and bigger pounces (from
0.62 m, up to 1.35 m high). It **stalks** (`Temperament::stalk`, the
jelly and the caillou do not): the last 0.85 m to the pointer it creeps
at 0.15 m/s, then waits coiled 0.4 to 1.2 s in reach before it pounces.
A long pounce (from farther than 0.35 m, hand to pointer) falls short: its
paws come down about 0.24 m before the pointer (`behavior::pointer_play`),
and it plays the miss off for 1.4 s, facing it, before it hunts on; in
reach of a paw it swats at it while it waits coiled, and pounces again.
With "Catch" on, a pounce from nearer (a hand within 0.18 m of the pointer
in the air) holds it: the scene says so (`CreatureScene::caught`) and it
lands into `pounce_catch`, a proud little hold, instead of the peek that
finds nothing.

**Its footprint** (`footprint::TIGGY`) in the jelly's window: its body
0.68 x 0.80 m, its ears 0.48 m wide up to 0.84 m, its paws and its tail's
curl in a band 0.84 m wide from 0.12 to 0.50 m, held by the scruff
(0.78 m), its flanks against a wall at 0.28 m (0.36 m up), its leading
paw (0.30, 0.16), its speech point at 0.96 m, a roll radius of 0.32 m.

**The motion engine** knows its 26 clips (`ClipId::StalkCrouch` to
`ClipId::GallopSkid`, `fall_brace` and `watch_glance` being Caillou's) and its events (`Squeak`,
`Roar`, `Pounce`, `PebbleDrop`, `Lick`, `Snore`, `Chomp`), its gaits'
speeds (`ClipInfo::gait_speed`, from `gaits`) and its tail (`Meta::tail`,
from `tail`). The director plays them only where the asset has them, so
the jelly's and the caillou's graphs and draws are what they were:

| Clip | When |
|---|---|
| `gallop_drop` | going faster than 0.55 m/s (or a roll the behaviour asks for) from upright: its walk, its rest, its strut or its prowl; played out, at the pace of the travel (from its rest over 0.05 s, its feet on the drop's ground at once); not within 0.35 s of getting up, unless faster than 0.85 m/s |
| `gallop` | in a hurry, in place of the roll: after its drop, until slower than 0.4 m/s for 0.2 s; from the creep at the pointer straight off (over 0.16 s, its tail swung up from round its side on the way, `OFF_LIFT`); no spin |
| `gallop_rise` | slowed to a walk on all fours, at the pace of the travel, then its walk; in a hurry again early in it (its first quarter, still low) it bounds on, later it drops again |
| `gallop_skid` | stopped dead on all fours, its gallop held where it was as it fades (not for its toy, its dish or a pounce, which start at once, also cutting a skid already under way); stopped late in a rise, up through the skid's get-up from where the rise has the body (`RISE_TO_SKID`), the rise held; moving again early in it, it rises and walks on, or bounds on in a hurry; later, the skid held as its walk fades in |
| `stalk_crouch` | hunting the pointer, slower than that: the creep |
| `butt_wiggle` | hunting, standing still: coiled in reach (or waiting at a wall) |
| `swat` | hunting, standing still, the pointer 0.12 to 0.62 m ahead of its feet and at most 0.7 m up: once, then 0.9 s before the next |
| `pounce` | the leap off a hunt, from its launch as its feet leave the floor, its landing frame timed to the flight (`time_pounce`), played out on the ground |
| `pounce_catch` | in its place from the landing when the pounce caught the pointer (Catch), played out on the ground |
| `strut` | a walk begun within 25 s of a Done or Delighted reaction or a petting |
| `prowl` | a walk begun with the pointer still (under 0.6 m/s) within 1.2 m of its feet |
| `fall_brace` | falling, the last 0.2 s before the floor |
| `land_cat` | a landing at 6 m/s or more |
| `land_overdo` | in its place one time in three, and always at 10 m/s or more |
| `grabbed_cool` | held, in place of the dangle (after the kick) |
| `grabbed_flail` | held and carried faster than 1.3 m/s (it keeps its cool longer than the others' 0.6, `COOL_PANIC_SPEED`), until carried slowly for 0.8 s |
| `sleep_curl` | asleep 40 s, then every 35 to 80 s |
| `wake_up` | waking, as made, with no stretch after it |
| `yawn_big` | the Sleepy reaction, on the overlay |
| `groom_paw` | one of its idle scenes, among the fidgets (every 20 to 60 s: half of them are a scene; "Its idle scenes") |
| `stretch_cat`, `flex`, `tiny_roar`, `strut_lap`, `tail_chase`, `knock_off` | the Stretch, Wave, Sneeze, PeekAround, Trip and Balance antics, every other time |
| `watch_glance` | the MeetingSoon reaction, on the overlay (in place of the knock on the glass) |
| `ear_twitch` | resting (idle, thinking, in a focus or a call) or asleep, no reaction on stage, every 5 to 14 s, over the ears alone (the twitch's turn of each ear from its first frame, on top of the clip) |

The gaits play at the pace of the travel (their speed over the gait's,
0.2 to 4.5 times, its gallop 0.55 to 2.2, its drop 0.6 to 2.0, its rise
0.6 to 1.6) and turn the body into the way it goes as the walk does. Its tail: the clips bake its follow-through; over
them the engine sways it when the body is moved (a spring of the meta's
2.6 Hz and 0.32, kicked by each change of the body's speed, bending more
toward the tip, as much as layer S is on) and swishes it (a wave down the
chain at 0.9 Hz, each bone 0.9 rad later and a fifth wider, as much as
the clip's `ctrl_tail.x`). When it turns round (the model is drawn
mirrored), the tail does not jump to its other side: it starts where it
was and swings across behind the body, a yaw about the creature's up
through its root (the body's pitch undone, so on all fours too it swings
level), from the yaw that shows it where it showed back to none over
0.4 s, eased in and out: streaming out behind it barely moves, out to a
side it swings half a turn round the back, never across its front
(turned again mid-swing, it swings back from where it is). A snore throws a small z over the
curled-up ball (from 0.72 m up, never on its brow; its sleep has no
other); a chomp, a sparkle at `socket_tail_tip`. `FaceParams` decodes
`ctrl_tail` (`tail_swish`, `tail_puff`, `tail_mood`: `TailMood`) and the
roar (`MouthShape::Roar`), and the mixer keeps the tail's mood whole.

## Its idle scenes

At rest it does not only groom (`tools/blender/tiggy_clips_idle.py`): now
and then a fidget is a tiny scene of its own, a story with a beat and a
payoff, played once in place from its rest pose (`idle_breathe`'s frame 0)
back to it, so the crossfade in and out never pops. Each takes the layers
S B F (no look-at: it acts its own head), keeps its feet planted or lands
them where they took off, and stays in its window. Half of its fidgets are one of its idle scenes, drawn like a deck: each once before any again, never the same twice in a row (`director::IDLES`); with Reduce Motion the lively ones are left out (`LIVELY_SCENES`). The rest of
its fidgets: a look round, a scratch or a shift.

| Clip | Story |
|---|---|
| `groom_paw` | the groom, as before |
| `snub_turn` | the snub, the eye that peeks back, caught |
| `sniff_stink` | its own paw stinks; it blames you |
| `knead_biscuits` | kneading in bliss, caught, passed off as boxing |
| `fly_snap` | a fly missed with its paws, caught with its jaws |
| `tail_scold` | its tail acting up, grabbed and told off |
| `crab_hop` | spooked by nothing, the sideways bounces |
| `loaf_doze` | the loaf nodding off, jerked awake twice |

No idle scene plays in a focus or a call (fidgets are for an idle rest),
and `crab_hop` is one of the lively ones. `crab_hop` leaves the floor in three small hops (5.5 and 7 cm),
the body 11 cm to screen right at most, back where it was by its frame 69
and its feet shuffled back under it by its frame 87.

## Its dance

When music plays it does not groove, it plays the music: `dance_loop` is
a phrase of its own, four bars at 120 bpm (240 frames, 15 a beat;
`tools/blender/tiggy_clips_dance.py`), played at the tempo
(`dance_speed`). The engine counts a beat every 15 frames of the clip
whatever its length and spins it, now and then, on the last of its 16 beats (rare: never in a dance's first phrase, once a dance at most, three minutes at least after the last one, `spins_in`), hopping over the floor on one arc as it turns (`spin_hop`), never rolled along it
(`dance_turns`, the jelly's whip): the phrase and the spin share one
clock, so the clip acts the spin and lands it on its frame 0. Every hit is on the beat (a landing, a paw at the end of its bat), the
ears and the tail after it, and every beat changes its outline at desktop
size.

| Beats | What |
|---|---|
| 1, 2 | Hops from foot to foot, 6.5 cm up, landing tilted over that foot (13 degrees, 4 cm aside) with that paw at the end of a bat, out past its cheek and up, the other cocked; an ear flicks after each bat |
| 3, 4 | Square, both paws pumped up beside its head on every half beat (raise the roof), eyes squeezed happy, its rear wiggling double time between |
| 5, 6 | The bats again, from the other foot |
| 7 | Coils low, turned to screen right, paws at its chest, ears back, pupils huge, a hunter's wiggle (double time: a wiggle a half beat long still reads drawn at 15 frames a second) |
| 8 | The pounce-step: a 10 cm hop, landing a step to screen right leaning over it (26 degrees forward, 12 aside), both paws slapped down together on the prey in front of its belly, its feet showing under them; it pops up, chin high: got it |
| 9, 10 | The tease, up on its toes: hips thrown far out to one side, the top and the head over the other (17 degrees), one paw on its hip, the other up by its head wagging a claw at you; smug, a side glance |
| 11 | A crouch and a 14 cm leap, landing with both paws up, the tiny roar's open mouth, the tail puffed straight up |
| 12 | A small hop down, paws to its chest, up into a boxer's guard and a skip on the spot on the off-beat (3 cm), its head bobbing from side to side |
| 13, 14 | It cannot wait: a jab out to its side every half beat, right, left, right, left, the body bouncing under them, the tail lashing double time |
| 15 | Coils for the spin, paws in, ears flat, a grin; as the engine turns it back it bursts into a cartwheel star (arms out, legs kicked apart, stretched long, eyes shut laughing) |
| 16 | The turn, held in the star and a moment after it (a ta-da), then it drops into beat 1 |

Its window keeps every part in (no frame touches its edges in the reel's
`dance` shot); the build's per-frame check keeps it inside `REACH_MAX`.

## Its gallop

Upright it walks, its cute bouncy trot; in a hurry it drops onto all fours
and gallops like a tiger cub, and gets back up onto its hind legs when it
slows down or stops (`tools/blender/tiggy_clips_gallop.py`).

- **The gait.** A half bound, a cub's gallop: its arms are short, and a
  full rotary gallop reads as a scramble at its size. The front paws land
  one after the other, the near one first, the body pitched over them
  nose down (64 degrees at most) and bunching (squashed to 0.86); the
  hind feet swing in under its belly from the hip and land together, the
  near one a frame first, as the front lift (each set down straight down
  and lifted straight up, so it never slides along the floor at any
  pace); they push, the chest comes
  up (34 degrees) and it flies 8.5 cm off the floor stretched out long
  (1.12), the chest up to 28 degrees, the front paws reaching far ahead,
  the hind legs kicked out behind it (70 degrees off the hip). The head
  takes back 62 percent of the body's pitch, so it stays forward and
  readable, its nose down into the travel; the ears are back, the tail
  streams out behind toward you and up (its root 44 degrees over the
  floor, each bone 6 more, swung well toward you so it stays in its
  window), rising as the front goes down and dropping
  as the chest comes up, a counterweight, not a flag.
- **Turned three quarters.** The clip turns the body 18 degrees into its
  travel on top of the runtime's 25, so it shows its face and its side.
  Turned round at a gallop it whips round through facing you: the engine
  unwinds the clip's own turn with the travel's yaw as the facing flips
  (`Animator::clip_yaw`), never a jump.
- **Planted.** Every paw and foot on the floor is laid on the ground going
  by at the clip's speed, in the screen's frame (the runtime's yaw taken
  back out), and the engine plays the gallop, its drop and its rise at the
  pace of the travel: a planted paw or foot stands still on the desktop
  from 0.55 to 2 m/s (`cargo test --test tiggy_asset`, under 1.5 points
  at 0.7, 1.05 and 1.6 m/s). The paws are aimed every frame with the body
  where it is once final, again by what they missed, the shoulder
  rolling forward to meet the floor ahead and back as the body passes
  over the paw.
- **Onto all fours** (`gallop_drop`): from its walk or its rest, a turn
  into the travel and a look along it first, then a dip over four frames
  (a coil seen three quarters on: set off the other way, the runtime has
  turned it round by then, so it is never crushed face on), the lean, a
  push, and it flies into the gallop's own frame 4, its first bound; its
  tail starts where its rest has it.
- **Setting off from its feet.** The behaviour sets it off at its
  gallop's pace from the first frame, while the clip it leaves has its
  feet under it (its rest, its crouch at the pointer) or on a slower
  ground (its walk, its creep), and the drop's own feet only take over
  over its fade. So the engine holds its hind feet where they stand on
  the floor (`Animator::plant_feet`, `FootHold`, as a melow's on its
  stroll) through its drop and the fade into its gallop (off from low,
  creeping or coiled, or from a rise it bounds on from): a foot its clips
  have on the floor, within 2 cm of it, stays at its point on the desktop
  until they lift it, then swings back onto its clip over 0.2 s, eased
  in and out (`LET_GO_FOURS`). The body sets off from them: drawn held
  back off its travel by as much as its feet are off their clip's on
  average, critically damped (20 rad/s, `BODY_LAG_RATE`, its legs taking
  the rest), it gets going over a few frames and catches up as its feet
  swing, its legs as its clip has them under it (moving the legs alone
  pulled a hind leg off the body). Its legs stay on it: the body is kept
  within reach of both feet (each foot at most 3.5 cm ahead of where its
  clip has it under the body, `LEG_AHEAD_FOURS`, and hardly behind,
  `LEG_BEHIND_FOURS`: its push-off already has the leg stretched back;
  eased toward, 2 cm of slack at most, `LEG_SLACK_FOURS`), and a foot held
  further than both off its other foot (its clip swinging it on while it
  is still near the floor) steps after its clip from where it stands,
  lifted from that frame (`STEP_LIFT_FOURS`). Turned round as it goes
  (the mirror swaps its sides), each foot takes its other's hold (a
  stepping one too), the body its place on the desktop, and it does not
  hop: its drop's leap is its hop. Taken off the floor mid-drop (grabbed),
  its body is back on its anchor at once with its feet.
  Planted to a hundredth of a point from its rest (0.7, 1.05, 1.6 m/s,
  either way), its walk (on or turned round) and its creep or coil at
  the pointer, where they slid 4 to 30 points over their stand
  (`it_sets_off_onto_all_fours_with_its_feet_planted`, under 1 point).
- **Back up** (`gallop_rise`): the front paws brace, the hind feet come in
  under it, the weight rocks back onto them and the chest comes up tall as
  they land (played at a crawl's pace it still never lingers crouched),
  chin up, a step, and it is in its walk's first frame.
- **A dead stop** (`gallop_skid`): it skids on its paws in a puff of the
  floor's dust (not tufts of its fur: a low spray kicked up ahead of its
  paws), the body running on over them, its hind feet landing a touch
  behind and carried on a little, never sliding back; the rump sinks onto
  them, up it comes over some eight frames turned back to you, its feet
  where they stand at rest, settles, paws on its hips, chin up.
- **No flicker.** It drops past 0.55 m/s and rises only once slower than
  0.4 m/s for 0.2 s; risen, it walks at least 0.35 s before it drops
  again unless it is in a real hurry; in a hurry again while still low in
  a rise or a skid it bounds on from there.
- **Known jumps to bring down.** Nothing on the way in or out of its
  gallop jumps more between two frames than a quarter past its gallop's
  own biggest jump (`tests/tiggy_asset.rs`, `gallop_pop`), but for two:
  the tail its drop from a stand whips round and the left foot its skid
  sets down, held to the old gallop's biggest jump (`GALLOP_POP`) until
  they are brought down.

## Its look

The renderer reads the meta's `palette.material_slots` (`M_body` and
`M_feet` fur, `M_nose` nose, `M_whisker` whisker, `M_prop`
`fixed.pebble`) and shades them as a furry kind (`src/render/look.rs`,
`shaders/fur.metal`), under the jelly's light rig, ramp, edge by theme,
tonemap and contact shadow, nothing seen through (no thickness pass, no
ripples). No fur is simulated:

- **Fur** (body, ears, arms, legs, tail): a velvet look. Matte (no glossy
  coat, a broad faint base lobe), a soft sheen, the fur's tips catching
  the light at grazing angles in a lighter tone of the fur (never grey on
  Midnight), the pile seen head on a touch deeper, a warm terminator, a
  little bounce light in the shadow side, a soft clumping faded out
  where it would be finer than a couple of pixels. The masks
  (`tiggy_masks.png`) are read inside each part's tile, so no tile bleeds
  across a seam: the cream (B) under the stripes (R, crisp, a pixel of
  soft edge whatever the zoom), the skin (A) over all, the blush (G) times
  `ctrl_fx.x` on the body. The body's diffuse light follows the one round
  mass (the face plate, COLOR_0.a, smoother); the arms and legs darken
  softly where they turn away, so a paw over the body of the same fur
  reads by its outline; the ears glow warm toward their tips against the
  light, mostly their skin; a puffed tail (`ctrl_tail.y`) swells in
  bumpy tufts toward its tip, its edge fuzzier.
- **Glint** (`ctrl_fx.y`, eased as the caillou's crystals): a warm sheen
  on top of the coat, each colour brightened by a share of itself (a
  stripe stays as much darker than the fur round it, so the stripes and
  the face keep reading), mostly at grazing angles and in the light's
  lobe; over 1 a band of light sweeps across it from its left to its right
  (`ctrl_fx.z` the phase), only its crest a touch whiter, off the stripes.
- **Nose**: its palette's nose, a little glossy, its underside deeper.
  **Pebble**: matte, of the meta's `fixed.pebble`.
- **Whiskers**: their variant's `extra[0]`, drawn after the opaque parts
  and blended; each ribbon is widened to at least a pixel and a half and
  faded by as much (the renderer pairs each vertex with its partner
  across the ribbon), so at 1x a whisker is a faint steady hairline, not
  dashes.
- **Eyes** (`fur_eye_fragment`): the jelly's eyes with fur lids, lit as the
  face round them, wholly so toward the lens's rim (a shut eye lies on the
  face with no ring round it: the body's baked shade leaves the lenses
  out), a fainter rim on the eye white (no grey outline on Snow), a bolder
  shut stroke in a soft crease; bigger catchlights and a third pin point; the pupil narrows
  to a slit as `ctrl_gaze`'s scale goes under 0.75 (all of it by 0.45);
  eye shine (`ctrl_fx.z`) lights the pupil the iris's colour.
- **Mouth** (TEXCOORD_1): a cat's, its line a dark tone of the stripes. At
  rest the philtrum drops from the nose and parts into two little arcs;
  the roar (8) is as wide as the muzzle wide open (0.10 m), flat on top,
  two fangs hanging from it, the tongue in it; the jelly's other shapes are drawn under the philtrum.

Its particles are a cub's: a landing's or a pounce's `Dust` is tufts of
its fur (now and then its cream), little fluffy clumps that toss up,
turn and flutter down to the floor as they fade; petting raises hearts of
its blush colour (no soap); its z is a bold cream letter edged in its
stripes' colour, bigger than a bubble's; its chat and proud bubbles are
cream comic bubbles edged and lettered in that colour; a sparkle (a flex,
a ta-da, a chomp) is a warm gold star with a cream heart. A recolor sweeps
down from the top of its head.

On Battery it skips the grain, the base lobe and the sheen: asleep it
costs about 1.2 times the jelly's GPU time (`render_jelly --timing`, which
times a kind beside the jelly frame by frame).

`cargo run --release --example render_jelly -- <out> 2 --kind tiggy`
draws its stills and its own clips (`--clip tiny_roar@0.6` one moment of
a clip in every variant);
`cargo run --release --example jelly_reel -- <out> walk,pounce,thud,grab,sleep --kind tiggy`
plays it through the behaviour, the motion engine and the renderer (the
`pounce` shot jiggles a pointer for a live hunt, `hunt` for nine seconds:
short, played off, a swat, again; `catch` the same with Catch on, the
pointer held in its paw once caught; `marble` and `ball` roll in its yarn
and its feather; the `antic_*` shots play each antic
twice, so a slot with an act of its own shows both; `strut`, `prowl`,
`gallop`, `dither`, `carry` and `drops` show its gaits there and back
(`gallop`: off from a stand, a dead stop, back, slowed to a walk;
`dither`: a hurry on and off quickly, a turn round at a gallop, a walk
breaking into a run), held still
then carried fast then slowly, and three drops onto its feet; `--closeup`
adds close crops over a ruler and the feet's track);
`cargo run --release --example kinds_snapshot` swaps to it
(`swap-tiggy-sheet.png`); `cargo run --release --example toys_snapshot --
<out> --kind tiggy` draws its toys close up in every variant.

**Its toys** (docs/creature.md, "Toys"): "Roll a ball of yarn", wool of its
eyes' colour wound round three ways with a loose end trailing, and "Float
a feather", a big plume (0.28 m) of its eyes' colour from a cream base, a
thin band of its stripes, soft barbs and a split on each side, bigger and
greener than the yarn so it reads against its cream muzzle and a light
desktop. Built with it (`tools/blender/tiggy_props.py`: `prop_yarn.glb`,
`prop_feather.glb`; `--props-only` builds only them). It plays with both
its own way, below.

## Its play

Tiggy does not re-act the jelly's marble with its toys: it plays like a
kitten, its own clips declared in `tiggy.play.json` (docs/creature.md, "Own
play"), which its build writes (`tools/blender/tiggy_clips_toys.py`). The
yarn is prey: ambushed, batted paw to paw, wrestled on its back. The
feather is a bird: chattered at, clapped out of the air, volleyed over its
head, and a sneeze waiting to happen.

Every act finds its toy on the floor where the walk to it leaves it, 0.30 m
ahead of its middle (`approach.stand_m`, the `toy` bone's rest place),
turned three quarters toward it. Each clip carries the toy's whole path on
the `toy` bone (`socket_toy`, under the root, no mesh): the build bakes it
once the body is final, from where its paws, its hind feet, its head or its
nose are at each frame, so wherever Tiggy touches the toy the toy is there
(on a paw's pad, between both paws, between its paws and its feet, on its
head, on its nose), in front of the body or beside it, never round its
back; between touches it flies in an arc or, a feather, floats down
swaying. The play holds the toy at `socket_toy` from the first touch to
the let go. A yarn act ends with the yarn sent rolling (it goes after it
again), a feather act with the feather let down where it lay (the next act
and the finish pick it up there). The build checks each touch (a paw no
farther from the toy than a touch, as seen, and never behind it), aims the
paws with the body where the floor keeper lifts it, and evens the toy's
spins to half turns a beat (a feather never left edge on).

| Toy | Beat | Clip | Frames | What |
|---|---|---|---|---|
| Yarn | notice | `yarn_notice` | 36 | it freezes, ears snap forward, pupils huge, the head cocks as it tracks it in; two quick wiggles of the rear, a hop of excitement |
| Yarn | act (weight 3) | `yarn_pounce` | 66 | the ambush: a little hop back, away from it, into a crouch three quarters to it, the rear wiggling, the tail tip lashing; the pounce, a leap across to it and both paws down on top of it (land, a dust puff); a grin at you over it, rear up; a flick of the near paw sends it rolling off (bat, 0.82 m/s), and it springs up to watch it go |
| Yarn | act (weight 3) | `yarn_bat` | 84 | paw to paw: a paw hooks it up off the floor (scoop) and it bats it from one paw to the other in front of its chest, the head ticking after it, quicker each time; one bat too hard: it lands on the front of its head (bonk), eyes rolled up at it, ears squashed; a shake, it tumbles off and rolls away; chin up at you, paws on its hips: it meant that |
| Yarn | act (weight 2) | `yarn_kick` | 90 | the wrestle: it scoops it up, plonks down on its bottom and leans back hugging it to its tummy, and bunny-kicks it with both hind feet, quicker and quicker, a growl of a grin; a double kick from in front of its feet sends it flying up and away (kick, 1.5 by 2.9 m/s); it hops up, shakes its fur flat, a cool glance |
| Yarn | finish | `yarn_done` | 54 | too easy: it sits back, licks a paw twice, a slow satisfied blink, a smug look at you |
| Feather | notice | `feather_notice` | 42 | a bird! low and still, the head craned out, eyes huge, whiskers forward, and its jaw chatters at it; a wiggle |
| Feather | act (weight 3) | `feather_leap` | 96 | the catch: it flicks the feather up (flick), watches it drift down swaying, the head following each sway, a wiggle, a leap straight up and both paws clap it out of the air (clap); down with it between its paws, a peek inside, a grin and a glint; it lets it float back down |
| Feather | act (weight 2) | `feather_swats` | 100 | the volley: flicked up and out in front of it, it rears up on its toes and swats it back up each time it comes down beside its head, over its head from one paw to the other, the feather kept in front of it (tap, four times); the last one too soft: it pops up over the front of its head and drifts down in front of it, on the near side, and it pounces flat on it (pin), a smug look |
| Feather | act (weight 2) | `feather_sneeze` | 112 | a sniff too close: it picks it up and holds it under its nose, sniff sniff, whiskers twitching; ah... ah... CHOO (sneeze): it shoots up out of its paw, Tiggy jumps, bristling, claws up; it floats down... onto its nose again: braced, ah... nothing; it slips off, a sheepish grin |
| Feather | finish | `feather_trophy` | 84 | the trophy: it scoops it up and holds it high beside its head, the other paw on its hip, chin up, a glint sweeping its fur, a wave of it; it lets it go up there and it floats down |

Yarn: three or four acts a play; feather: three. Not reached in 25 s, it
plays it off with a groom (`groom_paw`). `cargo test --test tiggy_asset`
checks that each act starts with the toy where the approach leaves it and
ends letting it go as above, `cargo test --test own_play` each cue's point
against the built clip.
