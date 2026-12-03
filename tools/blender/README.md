# Wibble asset builds

Each kind of wibble is built from scratch in Blender 5.2 or later, headless and deterministic:
geometry, masks, rig, weights, clips, `<kind>.meta.json`, previews and validation, and its toys'
props (docs/creature.md, "Toys").

```sh
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup \
  -P tools/blender/build_jelly.py -- --out assets/creatures/jelly --previews .
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup \
  -P tools/blender/build_caillou.py -- --out assets/creatures/caillou --previews .
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup \
  -P tools/blender/build_tiggy.py -- --out assets/creatures/tiggy --previews .
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup \
  -P tools/blender/build_melow.py -- --out assets/creatures/melow --previews .
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup \
  -P tools/blender/build_sprig.py -- --out assets/creatures/sprig --previews .
```

- `--previews [DIR]` renders the stand-in contact sheets (default `<out>/previews`).
- `--anim` adds PNG sequences and MP4s in `previews/anim/` (Caillou's, Tiggy's, Melow's and Sprig's also a contact
  sheet per clip; Melow's and Sprig's find ffmpeg through `WIBBLE_FFMPEG` too).
- `--clips a,b` renders only those clips' strips (and, with `--anim`, their sequences): a quick look at a few.
- The jelly's `--all-clip-strips` adds its P2 clip strips (Caillou's previews always show every clip).
- Caillou's, Tiggy's, Melow's and Sprig's `--props-only` builds only their toys' props (seconds; the asset untouched).
- Caillou's, Tiggy's, Melow's and Sprig's `--no-validate` skips the render checks for a quick look; `--check-clips a,b`
  runs the per-frame motion check on those clips only and writes no report. Melow's `MELOW_ONLY=fn,fn` (the clip
  functions' names) with `MELOW_PARTIAL=1` builds only those clips: a quick look, never an asset (Sprig's the same with
  `SPRIG_ONLY` and `SPRIG_PARTIAL`); `MELOW_KEEPER_LOG=1` prints each round of its arm keeper (the worst part left
  in the rind, its clip, frame and side).
- Sprig's `--rest-only` builds its geometry, masks and rig and renders the rest sheets alone into `--previews` (seconds).
- Without `--previews` the jelly builds in about 15 s, Caillou in about 10 minutes (its per-frame motion
  check is most of it), Tiggy in about 2, Melow in about 6 (its arms and glasses checked against the melon every
  frame) and Sprig in about 3; with previews add a minute or two,
  with `--anim` about twenty more.
- Any failed check exits with code 1. The report lands in `<out>/<kind>.validation.json`.
- Tiggy's per-frame motion check also measures how far each clip reaches sideways with the body turned
  the runtime's way (`REACH_MAX`, 0.56 m: its window is 1.2 m wide), so its tail never runs out of its window;
  Melow's does the same for its arms, hands and leaf, Sprig's for its leaves, arms and hands.
- Sprig's also checks that no leaf and not the bud goes into its pot (its wall, its rim, its soil): every vertex of
  each blade, the bud and its petals, measured on the pot as posed, 2 mm at most (`LEAF_DEPTH_MAX`); the failure
  names the clip, the frame, the part and how deep. It also runs the engine's light lean and droop
  (`src/motion/light.rs`, from the meta's `light_lean` and `droop`) on the rest pose and `idle_breathe` at their
  extremes, with the same limit.

Outputs: `assets/creatures/jelly/` (`jelly.glb`, `jelly_masks.png`, `jelly.meta.json`, the props),
`assets/creatures/caillou/` (`caillou.glb`, `caillou_masks.png`, `caillou.meta.json`, `caillou.play.json`,
`prop_crystals.glb`, `prop_pebble.glb`), `assets/creatures/tiggy/` (`tiggy.glb`, `tiggy_masks.png`, `tiggy.meta.json`,
`tiggy.play.json`, `prop_feather.glb`, `prop_yarn.glb`) and `assets/creatures/melow/` (`melow.glb`, `melow_masks.png`,
`melow.meta.json`, `melow.play.json`, `prop_beachball.glb`, `prop_juice.glb`) and `assets/creatures/sprig/`
(`sprig.glb`, `sprig_masks.png`, `sprig.meta.json`, `sprig.play.json`, `prop_dandelion.glb`, `prop_watering_can.glb`);
masks are sidecars,
not embedded; the meta carries the clips, events, sockets, ctrl contract, palette and mask layout.

### Deterministic builds

A build is byte for byte the same from run to run, on the same Blender:

- `random` and `numpy.random` are seeded (7) by each entry point; the jelly's props use no randomness at all.
- The glTF exporter emits a mesh's triangles in an order that changes from run to run: it follows Python's
  string hash, randomized per run (`PYTHONHASHSEED`). `creature_export.canonicalize_indices` sorts them.
- It also shares one index accessor between meshes whose triangles come out identical (the dish's three
  berries, the foam's core and film: spheres of one topology), so with the order changing a build shared some,
  all or none of them: `prop_dish.glb` came out 54, 57 or 61 KB, `prop_foam.glb` 11 or 13 KB.
  `creature_export.share_indices` now shares every identical index list itself, once the triangles are sorted,
  and packs the binary again as the exporter does; a file with nothing more to share is left untouched (every
  other prop, and the creatures, whose one shared index list the exporter shares already). Morph targets'
  accessors are followed like the attributes; a file using any glTF extension is left as the exporter wrote it. Checked over five rebuilds with different hash seeds: the same bytes each time.
- The exporter writes its version in `asset.generator`: a build on another Blender differs from the committed
  file by that stamp. `prop_dish.glb`, `prop_foam.glb` and `prop_marble.glb` were last built on 5.2 and are
  kept as they are (the same geometry, the stamp aside: not churned for a stamp).
  `python3 tools/blender/glb_same.py a.glb b.glb` tells whether two GLBs are the same but for the stamp.
- Checked again on Blender 5.3 (2026-11-13): five jelly builds (`PYTHONHASHSEED` 11, 22 and 33, two unset, one
  run from another folder with a relative `--out`) gave the same bytes for every file; `jelly.glb`, its masks and
  meta are the committed ones byte for byte, and the three props are the committed ones but for the stamp (v5.2.41
  committed, v5.3.43 rebuilt): the same JSON and the same binary, so the app draws the same toys. No source of
  change is left in the props' build: no randomness, the triangle order and the shared index lists canonical,
  every set or dict walked in index order.

A kind that plays its toys its own way also writes `<kind>.play.json` (docs/creature.md, "Own play"):
per toy, its beats, each a clip of the GLB (one of its own is listed in the meta like any other, at most
16 beyond the engine's), and their cues at a frame or a clip event (`hold` a socket, `release_m_s`,
`eat`), each with `at_m`: the toy's centre at that frame in creature space (Y up, facing +X: the
socket's evaluated world place, Blender (x, y, z) as (x, z, -y), plus the cue's offset). The sockets it
holds at are in the GLB like the others. `cargo test --test own_play` checks the file against the
built asset (2 cm).

Shared by every kind (the jelly's build stays byte for byte what it was before they were shared):

| Module | Role |
|---|---|
| `creature_anim.py` | clip framework: sparse keys, layers, springs, foot planting, baked writer; a kind subclasses `Clip` with its spec |
| `creature_export.py` | exporter parameter check, GLB export with a stable triangle order |
| `creature_props.py` | a kind's toys' props: the shapes they keep (a dish's bites, a ball's centre), helpers, export |
| `creature_rig.py` | armature, sockets, weight assignment and the data-bone helper from a spec |
| `creature_validate.py` | pure-Python GLB reader, loop seams, enum channels, ctrl round trip |
| `creature_sheet.py` | contact sheets and PNG sequences |
| `jelly_font.py` | the sheets' bitmap font |

The jelly:

| Module | Role |
|---|---|
| `build_jelly.py` | entry point |
| `jelly_spec.py` | the creature's constants (docs/creature.md) |
| `jelly_geo.py` | analytic ring body and parts |
| `jelly_masks.py` | COLOR_0 and the mask texture |
| `jelly_rig.py` | armature, sockets, computed weights, `set_ctrl` |
| `jelly_clips.py` | the first 30 clips as key poses (retime by editing frame numbers), but its dance |
| `jelly_clips_antics.py` | the antics, the ta-da and the hiding clips (burrow, dive, the two peeks) |
| `jelly_clips_dance.py` | its dance: `dance_loop` as a four-bar phrase, the spin acted on its last beat |
| `jelly_clips_idle.py` | its idle scenes, little stories played once among its fidgets (poke, speck, propeller, piano, melt, jiggle) |
| `jelly_props.py` | dish, marble, foam |
| `jelly_export.py` | `meta.json` |
| `jelly_preview.py` | EEVEE stand-in, face painter, sheets, render-based checks |
| `jelly_validate.py` | GLB asserts |

Caillou (docs/caillou.md):

| Module | Role |
|---|---|
| `build_caillou.py` | entry point |
| `caillou_spec.py` | its constants, the analytic shell and geode, the crystals, the four colour variants |
| `caillou_geo.py` | the shell with its geode bowl, faceted crystals, eye lenses, arms and legs, the pebble it juggles |
| `caillou_masks.py` | COLOR_0 and `caillou_masks.png` |
| `caillou_rig.py` | armature, sockets, weights (the shell rigid on the cog) |
| `caillou_clips.py` | the stone's helpers (tilts, thuds, rocks, reaches, crystals) and the clip registry |
| `caillou_clips_core.py` | the jelly's first 30 clips, re-acted as a stone |
| `caillou_clips_dance.py` | its dance: `dance_loop` as a four-bar phrase of its own, the heavy spin acted on its last bar |
| `caillou_clips_antics.py` | the antics and hiding clips, re-acted |
| `caillou_clips_own.py` | the clips only Caillou has: rolls, landings, the shy play, its first two idle scenes (the polish, the rock back) |
| `caillou_clips_play.py` | its own acts in the antic slots (the juggle, the roll for fun) and the glance at its wrist |
| `caillou_clips_toys.py` | its own play with its toys: the pebble (poked, rolled, polished, cuddled), the crystal shards (nibbled, held up to the light, crunched in secret), each beat's cues |
| `caillou_clips_idle.py` | its idle scenes, each a little story played once from its rest: counting its crystals one short, nodding off on its feet, blaming a rumble on the floor, a wave that was not for it, a growth spurt in its crystals, playing at being just a rock |
| `caillou_play.py` | `caillou.play.json`: its play's beats and cues, each cue's toy placed by evaluating the built rig |
| `caillou_export.py` | `meta.json` |
| `caillou_preview.py` | EEVEE stand-in, variants, sheets, render-based and per-frame motion checks |
| `caillou_props.py` | its toys: a slate of three crystal shards, a river pebble |
| `caillou_validate.py` | GLB asserts |

Tiggy (docs/tiggy.md):

| Module | Role |
|---|---|
| `build_tiggy.py` | entry point |
| `tiggy_spec.py` | its constants, the head-body mass as a distance field, the bones, sockets, ctrl contract, the four colour variants |
| `tiggy_geo.py` | the body (ray-marched from the field), eye lenses, nose, whiskers, ears, arms and paws, legs and feet, tail, pebble; UV0 into one mask atlas |
| `tiggy_masks.py` | COLOR_0 and `tiggy_masks.png` (stripes, blush, cream, skin) |
| `tiggy_rig.py` | armature, sockets, weights (the soft body on the cog and the crown, the tail chain) |
| `tiggy_clips.py` | its helpers (body, squash, head, ears, tail moods and follow-through, arms aimed at points, key poses), the floor keeper and the clip registry |
| `tiggy_clips_core.py` | the jelly's first 30 clips, re-acted as a cocky cub |
| `tiggy_clips_dance.py` | its dance: `dance_loop` as a four-bar phrase of its own, the spin acted on its last beat |
| `tiggy_clips_antics.py` | the antics, the ta-da and the hiding clips, re-acted |
| `tiggy_clips_own.py` | the clips only Tiggy has: its upright gaits, the pounce (and its catch), landings, held, sleep, idle scenes |
| `tiggy_clips_gallop.py` | its gallop on all fours and its ways onto them and back up (the drop, the rise, the skid): paws and feet laid on the ground going by in the screen's frame, the paws aimed with the body final |
| `tiggy_clips_idle.py` | its idle scenes at rest: the snub, the stink, the spook, the biscuits, the fly, the loaf, the tail told off |
| `tiggy_clips_play.py` | its own acts in the antic slots (the strut lap), the swat at the pointer, the glance at its wrist |
| `tiggy_clips_toys.py` | its own play with its yarn and its feather: the clips, the toy's path on the `toy` bone baked from its paws, and `tiggy.play.json` |
| `tiggy_export.py` | `meta.json` |
| `tiggy_preview.py` | EEVEE stand-in, variants, sheets, render-based and per-frame motion checks |
| `tiggy_props.py` | its toys: a ball of yarn with its loose end, a feather |
| `tiggy_validate.py` | GLB asserts |

Melow (docs/melow.md):

| Module | Role |
|---|---|
| `build_melow.py` | entry point; computes how far lowered glasses slide forward to clear the rind (every part of them, the temples too) |
| `melow_spec.py` | its constants, the melon as a distance field (ribs, the stem's dimple), the glasses' surface, the bones, sockets, ctrl contract, the four colour variants |
| `melow_geo.py` | the melon (ray-marched from the field), the eye lenses, the brows, the curly stem, the leaf, the big flat-top wayfarers in relief (rims with a bevel down to the lenses, a saddle bridge, hinges and short temples round its sides in one easy curve, shaped to stay off the rind pushed up, lowered all the way and cocked), the noodle arms, the hands and fingers, the legs and feet, the juice box; UV0 into one mask atlas |
| `melow_masks.py` | COLOR_0 and `melow_masks.png` (stripes, blush, netting, speckles; the leaf's veins, the soles) |
| `melow_rig.py` | armature, sockets, weights (the soft melon on the cog and the crown, the stem chain, the glasses on their bone, each finger) |
| `melow_clips.py` | its helpers (body, squash, head, two-bone IK arms with shoulders sliding round the rind and eased between keys as arms (`arm_bake`), finger poses, legs, the stem and the leaf with their follow-through, brows, the glasses lowered and pushed up, props carried in a hand, key poses), the floor and arm keepers and the clip registry |
| `melow_clips_core.py` | the jelly's first 30 clips, re-acted as a cool melon |
| `melow_clips_dance.py` | its dance: `dance_loop` as a four-bar phrase of its own at half time, the lazy spin acted on its last bar |
| `melow_clips_antics.py` | the antics, the ta-da and the hiding clips, re-acted |
| `melow_clips_walk.py` | its walk: the footstep planner (planted shoes rolling heel to toe on the ground it goes over), the stroll, its first steps, the stop, the turn round, the easy jog; its gaits for the meta (`GAITS`) |
| `melow_clips_own.py` | the clips only Melow has: held, the cool landing, the lounge and waking, its idle scenes |
| `melow_clips_idle.py` | its newer idle scenes among the fidgets (polishing its shades, bongos on its belly, dozing off and catching itself, a coin trick with nothing, buffing its nails, a cloud gazed at), each from its rest pose and back |
| `melow_clips_play.py` | its play with the pointer (finger guns, the shaka, the high five, snaps), the juice box, the air guitar, the slow dance, the glance at its wrist |
| `melow_clips_toys.py` | its own play with its toys (docs/melow.md, "Its play"): the beach ball's and the juice's clips, the `toy` bone keyed to where the toy is (lying, riding a fingertip, a toe, its head, a palm, flying between them), the cues, and `melow.play.json` |
| `melow_export.py` | `meta.json` |
| `melow_preview.py` | EEVEE stand-in, variants, a face close-up, sheets, render-based and per-frame motion checks (its palms, fingers and arms: none in its rind; its glasses: never in its rind, no hand in a lens; no hand behind it unmeant, no elbow flip, no whirl) |
| `melow_validate.py` | GLB asserts |

Sprig (docs/sprig.md):

| Module | Role |
|---|---|
| `build_sprig.py` | entry point |
| `sprig_spec.py` | its constants, the pot as a surface of revolution of its profile (and its distance field from that profile), the leaves, the stem and the bud, the petals' hinges, the bones, sockets, ctrl contract, the four colour variants |
| `sprig_geo.py` | the pot (lathed: a round belly, a rolled rim, the inside wall), the soil, the eye lenses, the stem and the petioles, three round leaves, the bud's calyx, sepals and heart, five petals closed into a bud, stubby arms, mitten hands, short legs and round feet; UV0 into one mask atlas |
| `sprig_masks.py` | COLOR_0 and `sprig_masks.png` (the glaze, the blush, the painted band, hairline cracks; the soil's crumbs, the leaves' veins, the petals' streaks, the soles) |
| `sprig_rig.py` | armature (each petal's roll set so its local X is its hinge), sockets, weights (the pot on the cog and the crown, the stem chain and the bud, each leaf on its petiole and blade, each petal, each nub of a mitten) |
| `sprig_clips.py` | its helpers (body, squash, head, two-bone IK arms with shoulders sliding round the pot, the mittens' poses, legs, the stem, the bud, each leaf by lift, swing and roll with its named poses, the bloom, the lean toward the light, the face), the floor, hand and leaf keepers and the clip registry |
| `sprig_clips_core.py` | the jelly's first clips, re-acted as Sprig |
| `sprig_clips_dance.py` | its dance: `dance_loop` as a four-bar phrase of its own, the spin acted on its last beat |
| `sprig_clips_antics.py` | the antics, the ta-da and the hiding clips, re-acted |
| `sprig_clips_walk.py` | its waddle (Melow's footstep planner kept the same), its first steps, its stop, its turn round and its hurry waddle; its gaits for the meta (`GAITS`) |
| `sprig_clips_own.py` | the clips only Sprig has: the light, the bloom, droop and perk up, its own antics, hugging its rim, the parachute and the plop, the fold asleep; the brace, the wake and the glance |
| `sprig_clips_idle.py` | its idle scenes among its fidgets: a stem twirled in a daydream, a leaf that keeps flopping, a nub in its soil, a leaf for a fan, a sniff of its bud, its feet treaded in like roots, a leaf polished |
| `sprig_clips_play.py` | its personality: its own acts for the antics (counting its leaves, a dance in a breeze, a ladybug only it sees, a soak in the sun, a proud little bloom), its play with the pointer (a leaf high five, a hop up to its sun), its remark and its meeting soon read off its leaves as off a clock's hands |
| `sprig_clips_toys.py` | its own play with its toys (docs/sprig.md, "Its play"): the dandelion puff's clips (its floaty flight, as the engine's) and the watering cans' (a can sat up on its mitten, `can_hold`; the pour's stream of events), the `toy` bone keyed to where the toy is (and turned with the mitten that holds a can), the cues, and `sprig.play.json` |
| `sprig_props.py` | its toys: a plant saucer of three tiny watering cans (a long gooseneck spout each, out from the saucer's middle), a dandelion puff |
| `sprig_export.py` | `meta.json` (with the bloom, the light lean and the leaves' contract) |
| `sprig_preview.py` | EEVEE stand-in, variants, a face and flower close-up, sheets, render-based and per-frame motion checks (its hands and its leaves out of its pot) |
| `sprig_validate.py` | GLB asserts |
