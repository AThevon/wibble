# The jelly

The jelly is the first kind of wibble: a gummy, see-through creature shaped
like a gumdrop with a hole through its middle (its window, or porthole), two
big eyes, freckles in a horseshoe round the hole, little nubs for arms, two
feet, and an antenna ending in a loop. This page describes what it does,
what it reacts to, its toys, its looks and its numbers. The code is the
reference: the behaviour in `src/behavior/`, its tuning in
`src/behavior/temperament.rs` (`Temperament::JELLY`), the contracts in
`src/creature/`, the motion engine in `src/motion/` and the asset in
`assets/creatures/jelly/`.

docs/animations.md maps every moment to what plays for it on each kind (a
clip or the engine's code), what is one kind's own, and what a new kind
has to bring.

## Kinds

Wibble is the app; the creature on the desktop is a wibble, one at a
time, of one kind, chosen in Settings › Wibble › Looks ("Your wibble",
docs/modules/creature.md). The jelly is the first kind and the default.
The list is `creature::kind::KINDS` (`src/creature/kind.rs`), the jelly
first then in alphabetical order:

| Id | Name (EN, FR) | Character | Colour variants (ids), the default first |
|---|---|---|---|
| `jelly` | Jelly, Jelly | Curious and playful, Curieux et joueur | `periwinkle`, `matcha`, `apricot`, `midnight` |
| `caillou` | Caillou, Caillou | Shy and clumsy, Timide et maladroit | `amethyst` (Améthyste), `citrine`, `aquamarine` (Aigue-marine), `rose_quartz` (Quartz rose) |
| `melow` | Melow, Melow | Super chill, Très cool | `honeydew` (Melon miel), `watermelon` (Pastèque), `cantaloupe` (Cantaloup), `canary` (Melon jaune) |
| `sprig` | Sprig, Sprig | Curious and sunny, Curieux et solaire | `terracotta` (Terre cuite), `glazed` (Céramique), `moss` (Mousse), `dusk` (Crépuscule) |
| `tiggy` | Tiggy, Tiggy | Cocky and mischievous, Fier et espiègle | `amber` (Ambre), `snow` (Neige), `golden` (Doré), `midnight` (Minuit) |

A `Kind` holds its id, its asset folder under `assets/creatures/` (and
the bundle's `Resources/creatures/`), its GLB and sidecars named after the
id (`<id>.glb`, `<id>.meta.json`, `<id>_masks.png`; the loaders find them
from the GLB's stem, `CreatureAsset::meta_path` and `masks_path`), the
string keys of its name and character (the `creature` module's tables),
its colour variants (`Variant`: an id, a name key and the eight
`Palette` slots), its `temperament` (how it moves and plays, in meters and
seconds: `creature::temperament`, the behaviour's tuning) and its `shape`
(its footprint in meters, `footprint::Shape`: `Kind::footprint(size)`).
The app gives the creature its kind's temperament and footprint when the
kind is shown (`app::swap`); every kind keeps the jelly's window, pad and
top edge contact, so the windows, the renderer and the pocket fit all of
them. Its habitat is `ui::design::habitat::of(kind.id)`, with
a theme per variant, in the same order and of the same name.

On a kind other than the jelly the eight slots mean: `body` the shell,
`freckle` its speckles, `lining` the crystals, `cheek` the blush (and the
tongue), `feet` the arms and legs, `loop_` the crystals' light, the
irises. A `Variant` also carries `extra`, two colours past the slots: the
caillou's agate rim and geode bowl (the jelly's are unused). The caillou's
colours are its asset's (`caillou.meta.json`, `palette.variants`; a test
keeps them equal). On the tiggy (`tiggy.meta.json`, `palette.app_slots`,
a test keeping them equal) `body` is its fur, `freckle` the stripes,
`lining` the cream, `cheek` the blush, `feet` the skin (inner ears and
pads), `loop_` the nose, the irises, and `extra` the whiskers and the
cream. On the melow (`melow.meta.json`, `palette.app_slots`, a test
keeping them equal) `body` is its rind, `freckle` the stripes, `lining`
the netting, `cheek` the blush, `feet` the arms and legs, `loop_` the stem
(and the brows), the irises, and `extra` the leaf and the sunglasses'
frame. On the sprig (`sprig.meta.json`, `palette.app_slots`, a test
keeping them equal) `body` is its pot, `freckle` the painted band,
`lining` the soil, `cheek` the blush, `feet` the arms and legs, `loop_`
the stem, the irises, and `extra` the leaves and the petals (its flower's
heart and its pot's glaze are in its meta alone).

What changes with the kind in the motion engine comes from its asset and
meta, never from its id: the clips it has (`Library::has`: a kind's own
clips take over where its asset has them, docs/caillou.md, "In the app"),
its squash limits, `rigid` (no ripples, the whole cog scale kept within
the limits), its roll radius, its gaits' speeds (`gaits`), its tail
(`tail`: the engine sways and swishes it, docs/tiggy.md, "In the app"),
its stem (`stem`: swayed the same way, its leaf last, docs/melow.md, "In
the app"), a plant's lean toward the light (`light_lean` and `leaves`:
the engine leans its stem, bud and leaves toward the pointer, droops them
at night, docs/sprig.md, "In the app"),
and a look that turns the whole body a little when it has no `crown`.

A kind whose GLB is missing is never offered nor shown
(`Kind::available`): the chooser only shows with two kinds or more, and a
saved kind whose asset is gone shows the jelly, the saved value kept so it
comes back with its asset. `kind::pretend(id, path)` points a kind at a
stand-in GLB (the snapshots and reels). `WIBBLE_CREATURE` replaces the
jelly's GLB only.

**The swap** (`src/app/swap.rs`): a kind chosen in Settings is never a
cut. The wibble on the desktop burrows into the floor where it stands
(`hide_burrow`, the hiding's own; a 0.3 s fade with Reduce Motion), the
windows staying open; once it is out of sight (`HidePhase::Peeking`) the
new kind's GLB and meta are loaded in its place
(`CreatureStage::load`: a new `Animator`, its renderer compiled on a
worker thread; every creature window, shown or hidden, lets its share
of the old renderer and its Metal buffers go at once,
`CreatureWindow::release_live`, and makes its share of the new one at its
next draw, `CreatureStage::generation`), the
windows cross-fade into its habitat (0.45 s), and it jumps up out of the
floor at the same place and plays its ta-da (`come_back_tada`; a fade
with Reduce Motion). Carried, falling, flying or hanging, it waits to
stand on the floor (`Creature::is_on_floor`); already hidden, it
swaps at once and comes back. At launch the saved kind is shown at once.
A kind's asset therefore needs the hiding clips (`hide_burrow`,
`peek_loop`, `come_back_tada`) for its swap.

Shared by every kind: the window, its pad and the top edge contact
(`Footprint::of` keeps the jelly's). Each kind has its own toys
(`Kind::toys`, "Toys" below). The welcome draws each kind in its own
habitat, with its own hatch (the sprig's: a seed sprouting into its pot).

## Units

- Lengths in meters, speeds in meters per second, times in seconds.
- At the standard size, 1 m is 150 points on screen
  (`creature::footprint::POINTS_PER_METER`); the size factor multiplies it.
  The jelly is 1 m tall, antenna included, so about 150 points; its body
  alone is 0.77 m (115 points).
- Gravity is 16.5 m/s² (`creature::physics::GRAVITY`), shared by the
  behaviour and the motion engine.
- In 3D everything stays in glTF space: Y up, the creature facing +Z
  (toward the viewer), its left side (bones `_L`) toward +X, its origin on
  the ground between its feet. The camera is orthographic, pitched 6
  degrees down.
- On screen, the behaviour's position is the bottom-left corner of the
  creature's window: x in global screen points, y above the floor of the
  display it is on.

## What it does

It does one thing at a time. The plain loop is rest, then something chosen
by chance, then rest again.

### Idle

It rests for 2.2 to 6.5 s, breathing (`idle_breathe`). While it rests the
motion engine adds small fidgets now and then: a look around
(`idle_lookaround`), a film bubble, a scratch, a shift of its weight, or
one of its own idle scenes, a little story played once from its rest and
back to it (never the same twice in a row). When the detail view is open
over its head it stays resting and turns toward it.

Its idle scenes (`tools/blender/jelly_clips_idle.py`), at 30 frames a
second, in place, each starting and ending on its rest pose:

| Clip | Frames | Layers | Events | What |
|---|---|---|---|---|
| `film_poke` | 144 | S B F M | `knock` 38, 62, 66, 92; `film_pop` 93 | A film forms in its window; it pokes it with a nub and giggles at the wobble, pokes twice quick, winds up and pokes hard: the film pops in its face, a flinch, one eye peeks at the empty window, a giggle |
| `speck_catch` | 156 | S B F | `knock` 69; `tap` 96; `sparkle` 97 | Spots a speck drifting by and follows it with its eyes, swipes at it and misses, claps it between its nubs before its window, peeks in: a glint flies out and up, and it watches it go with a little wave |
| `antenna_propeller` | 126 | S Q | `jump` 57; `land` 94; `shake` 110 | Twirls its antenna like a propeller, faster and faster until its feet leave the floor (whoa!), sputters, plops down with the stem flopped over, shakes it straight and giggles |
| `freckle_piano` | 168 | S B F | `finger_snap` 24, 47, then one a key, 64 to 102, and two on the chord, 113 and 115; `sparkle` 114 | Presses a freckle: it lights and a note pops out; it tries another, then plays a little tune on its freckles, nubs striking from its sides, ends on a two-nub chord and takes a bow |
| `melt_puddle` | 162 | S F | `snap` 95; `knock` 120, 127 | A long contented sigh and it melts into a low, wide puddle of bliss, its antenna wilting; it notices, pops back into shape with a boing, pats its side to check it is all there, relieved |
| `jiggle_startle` | 150 | S B F | `shake` 4, 100; `hiccup` 69 | Shakes itself once; the jiggle goes on by itself and it freezes, eyes wide; it leans to test it, boing, then gets it and wiggles on purpose, giggling |

A note (`finger_snap`) floats up from the higher of its two hands: the
piano keeps the striking nub above the other on every note.

Half of its fidgets are one of these scenes, drawn like a deck: each once
before any again, never the same twice in a row (`director::IDLES`). Of
the others, 40 percent are a look round, 20 a film bubble, then a scratch
or a shift. With Reduce Motion the lively ones (`antenna_propeller`,
`melt_puddle`, `jiggle_startle`: `LIVELY_SCENES`) are left out.

When a rest ends it picks what comes next, by weight: a stroll (60), more
rest (15), a nap (11), the dish (5), the marble (5), a soap hiccup (2), and
an antic (below: 5, 14 or 32 by the setting "How lively"). A kind takes out
only its own toys ("Toys"): one without a dish or suds never picks them,
and one with two balls picks either.
During a call or a Focus it never takes out a toy; by its suds pile it only
rests and watches it; a second toy never comes out while one is.

### Dance

While music plays (the Dance mode, from the music module) and no call or
Focus hushes it, its rest is the dance (`dance_loop` at the tempo,
docs/animations.md), and it keeps to it (`behavior/doing.rs`,
`DANCE_PICKS`): each rest lasts 6 to 14 s, and when one ends it picks more
rest by far the most (weight 100; its stroll weight is cut to 35 % of it,
21 for the jelly, its toys' to half), never a nap, and no antic (the dance
would hide it).
Now and then a short walk or a toy keeps it lively, then it dances again.
Measured over two minutes of a song (`behavior/tests/dance.rs`, six seeds,
at 30 and 60 ticks a second), every kind dances about 85 % of the time
(the jelly 89 %, a caillou 86 %, a melow, a sprig and a tiggy 84 to 85 %).

Dozing while it should dance (a nap begun before the music, the music
back after a pause, a call or a Focus ending during a nap), it wakes at
once with a stretch (Wake) and dances: checked on every tick, not only as
the music starts, so a dance said while it slept, hid or waited
backstage is never lost. Asleep because the user is away, it sleeps on
through the music (no one watches it, and a dance would keep the Mac
drawing for no one); when they are back it wakes with its stretch into a
whole dance's rest, so a kind slow to get up (a melow) dances before it
moves on. While the user is away and before it sleeps, it dances; away,
it lies down once done with what it does (a toy, a stroll).

### Antics

Little acts of its own, in place, one at a time (`behavior::antics`, the
clips `idle_*`): a big stretch, nubs up and quivering, then a flop and a
happy shake; a little wave at the pointer; a sneeze that wobbles the whole
jelly (a spray of tiny bubbles); peeking one way then the other, a nub at
its brow; a tiny happy hop; humming with its eyes closed, swaying; tripping
over nothing, glancing round and whistling as if nothing happened;
balancing on one foot; a slow, fond blink at the user; looking at its nub
as at a watch when the agenda says a meeting starts within the hour.

They are rare and varied: after one, none for a while (300 s when Calm, 90
s when Lively, the default, 25 s when Very lively), each has its own
cooldown (90 s for the hop to 10 min for the sneeze and the trip), never
the same twice in a row, only what fits (the wave and the blink need the
pointer within 3 m and not on it, the watch a meeting soon); Calm keeps the
stretch, the hum, the blink and the watch. Never during a call or a Focus,
never while the user is away, by its suds or with a toy out. Petting ends
one, and so does the detail view. A few an hour when Calm, one every few
minutes when Lively, about twice as many when Very lively.

### Hiding

It gets out of the way at a screen edge: from the menu's "Hide" (how,
then for 15 minutes, an hour or until called), the pocket's "Hide"
pebble or the menu bar's (the setting's time, a quarter of an hour by
default), or when it
is carried past the bottom or a closed side of the screen (0.28 m past it,
held 0.2 s, let go without a throw; "Hides at the edge it is dropped at",
on by default). From the menu or the pocket it hides at a closed side
within a meter, else into the bottom where it stands.

How it hides is the user's choice, in the Hide submenu and in Settings ›
Wibble › Hiding, one setting (`hide_how`): **completely** (the default)
or **a little, peeking out**. Hidden completely from the menu, the
pocket or the menu bar, it leaves the same way, then nothing of it shows
once it is tucked away (`hiding::hidden_whole`, as for a game: no peek,
nothing to click, nothing drawn), and while it hides so its icon is in the
menu bar even if turned off, the way to call it back. Dropped at an edge
it always peeks: that gesture puts it there.

- **Going** (`hide_burrow`, 1 s): a crouch with a mischievous grin, a hop,
  nubs up, and head first into the floor; off a side (`hide_dive`, 0.8 s),
  a hop backwards round the edge.
- **The peek**: at the bottom the antenna's loop and the top of its stem
  over the floor (`peek_loop`: it turns and twitches like a periscope); at
  a side, leant round the edge at the height it was dropped, one eye, the
  antenna and the nub holding the edge (`peek_side_loop`). The pointer
  within 1.1 m makes it rise to look (its eyes over the floor); now and
  then, every 16 to 40 s, it looks out of its own for 1.6 s.
- **Back**: a click on the peek (hidden a little), the menu's or the menu
  bar's "Come back", the pocket's
  shortcut, its window opened (Settings from the menu, Talk), an answer
  to a question asked coming in, or the time up (a clock that counts the Mac's sleep; during a
  call or a Focus the time waits for the end): it looks out, jumps (out of
  the floor 0.42 m over it, or off the side, in and up), lands and plays a
  ta-da (`come_back_tada`), skipped during a call or a Focus. Its face
  says "coucou" whatever the clip played backwards had: eyes "^", an open
  smile and a blush on the way up and as it lands (0.95 s), then its eyes
  open on you, still smiling, until the ta-da (2.2 s at most; the face
  layer's own, the same for every kind; a melow peeks over its
  sunglasses for it, docs/melow.md). Picked up
  from its peek, it comes out carried.

**During a call or a screen share** it hides on its own, the same way
(the calls module's `Out` stance, docs/modules/calls.md): at the nearest
edge once Settings and the welcome are closed (and once it is put down,
if you hold it), until the call ends; then it comes back as from any
hiding. Called back during
the call, it stays; hidden by hand before it, it is not brought back by
its end. "Out of sight meanwhile" off (Settings › Wibble › Reactions and
calm › Calls), it stays in sight in its quiet mode instead. **While a
game is in front, or a film plays in full screen,** it does the same
(the games module's `Gone` stance, docs/modules/games.md), and comes
back a few seconds after you leave the game or stop the film; meanwhile nothing of it stays on screen, not even its peek
(nothing drawn, no click caught), unless told to wait at the edge.

While it hides its window is cut at the edge (never over the Dock, never
past the side), nothing shows over its head, it says nothing, its pocket,
window and bubble are closed (a welcome under way is put aside, as when
its window is closed), and its display stays the one it peeks at (a
display gone, it moves to the same edge of the one left). With Reduce
Motion it fades out where it stands and the peek fades in (0.3 s each), and
back the same way, without a jump.

### Backstage and arrival

While the welcome runs (docs/using.md, "The welcome") the wibble is not on
the desktop. On a first launch it is never seen before it arrives: out of
sight from the start, the welcome's window opening from the spot it will
arrive at (the bottom middle of the pointer's screen); run again from
Settings, the window comes out of its head as ever and it burrows away
(`hide_burrow`). Out of sight (`behavior::backstage`, `Doing::Backstage`)
it is invisible, deaf to reactions (a mode still sets in: a call, a
Focus or music begun or ended meanwhile holds once it is in), untouchable (clicks go through its
window, VoiceOver passes it by), says nothing and shows nothing over its
head; it waits under the welcome's window, on its screen.

- **Peeks** (`app::welcome::peeks`): from the step after the egg on, at
  most one a step, 2.5 to 6 s after the step shows (a colour chosen brings
  it on 0.5 s after, to show it off), a tiny peek at an edge of that
  screen: never the same edge twice in a row, never an edge that another
  display meets with no menu bar or Dock in between (it would show cut at
  the seam, `displays::bare_seams`), never where it would come within
  16 pt of the welcome's window, none in the 2.5 s after a key is
  typed in the name's box (one under way ducks back at once), none while
  macOS asks its question or while the user is in another app. 0.55 s
  round the edge, a look of 1.35 s, 0.5 s back. At the bottom the bit
  over its head and its eyes (the jelly's antenna, Caillou's crystals),
  Tiggy's ears, Melow's stem and the top of its glasses, Sprig's two
  leaves and its bud (`peek_reach`, the peek clip `peek_loop` riding the
  kinds without an antenna up); at a side one eye round the edge
  (`peek_side_loop`); at the top (under the menu bar) the same as at the
  bottom, hanging upside down (`HideEdge::Top`: the scene's roll at pi,
  the motion engine turning it about the middle of its window,
  `behavior::top_pivot`). About a third of it at most, never touchable.
  Out of sight its window is see-through and draws nothing; at each
  peek (as whenever its window comes into sight: an arrival, back from
  a game, a fade of Reduce Motion) it stays see-through until a frame
  drawn for the peek has reached the screen (`creature_window::unveil`,
  at most 6 ticks): its Metal layer still holds the last picture drawn
  out of sight, the wibble almost whole, and would flash it at the edge.
- **On the last step** (`app::welcome::stage`): on the tips it comes
  out of hiding onto the welcome's drawing, its windows one level over
  the welcome's (`CreatureWindow::set_raised`): once all out of sight (a
  peek ducks first), the drawing fades out (`Art::set_live`) and it
  fades in on the drawing's feet with its flourish (`Creature::enter`
  in a room open on every side, so from nowhere); then it stands on the
  drawing's floor between its sides (the drawing's room,
  `Core::stage_room`), moved along with the window
  (`Creature::shift_along`), touchable: a click opens its pocket over
  it, a right click its menu, the welcome staying under them. Carried
  off, the desktop's floor is its again: it lands where it is let go.
  Back a step, the window under another app, or the welcome over, it
  fades out there (`go_backstage`, as with Reduce Motion) and the drawing
  comes back; the welcome over, its way in sets off once it is out of
  sight. No peek on that step while the drawing is there; with no
  drawing (a small screen), the step is as before.
- **Arrival** (`behavior::entrance`, `Doing::Entrance`): the welcome
  finished, skipped or put aside (its close pebble, Esc, Settings opened
  over it: it is never left off the desktop), the window goes back toward
  its spot and it comes in its own way (`arrival_of`), from the nearer
  side of the screen (the other one when the nearer one leads on to
  another display; both do: it fades in on its spot, as Sprig does over a
  display below), its window cut at that side, then plays its
  flourish (`Antic::Arrive`, played at once whatever plays, once):
  - the jelly bounces in (three to six bounces, each 0.8 as long and
    lower, `land_bounce` on each), then a ta-da (`come_back_tada`);
  - Caillou rolls in (2.1 m/s, slowing over its last 0.35 s; `roll_start`,
    `roll_loop`, `roll_stop`), then hides behind its mittens (`shy_peek`);
  - Tiggy gallops in (1.9 m/s, `gallop`), coils (`butt_wiggle`, 0.45 s),
    pounces onto its spot (`pounce`, 0.56 s, 1.25 m) and overdoes the
    landing (`land_overdo`);
  - Melow slides in lazily at rest, slowing all the way (2.4 to 3.2 s),
    then looks over its glasses (`glasses_peek`);
  - Sprig grows up out of the floor where it arrives (2 s, slow at first),
    then blooms (`bloom_show`).
  Finished (not put aside), it then says its hello (`creature.welcome`)
  in the register chosen and with the name given; the hello waiting since
  the first launch goes. With Reduce Motion a peek fades in and out where
  it peeks, and it fades in on its spot (0.6 s), without a flourish.
  Finished or put aside in the middle of a peek, the peek ducks back
  first (0.5 s) and it sets off once out of sight, never cut. The call,
  the Focus or the music begun or ended while it waited hold once it is
  in. The pocket's shortcut does nothing while it is on its way in.

`examples/welcome_reel.rs` draws the peeks and each arrival on a whole
desktop (`--kind`), in light and dark, as contact sheets and MP4.

### Walk

A stroll goes 0.5 to 2.6 m, toward the side with room for it, at a waddle of
0.21 m/s (`walk_waddle`, the stride matched to the speed). The body turns
into the way it walks, at most 25 degrees, and turns round in 0.22 s.

When it has far to go, a stroll may start as a roll: about 3 strolls in 10
with 2 m of room ahead roll like a wheel (`roll_loop`) at 1.6 m/s for 1.2
to 2 s, then it waddles on. It stops rolling 0.27 m short of a wall or its
spot.

### Sleep

Now and then it naps where it stands for 24 to 75 s: it sits, tucks its
feet, closes its eyes and a soap film forms over its hole (`sleep_enter`,
then `sleep_loop`, slow breaths and z's rising over its head). It wakes by
playing the same clip backwards.

When the user steps away it falls asleep too: once the presence module
says the user is away, it yawns, and after five more minutes away a resting
or strolling jelly lies down and stays asleep while the user is gone (not
while something waits for the user, nor while the detail view is open).
When the user is back it wakes with a stretch.

While music plays it never naps, and the music wakes a nap ("Dance").

### Sleepy

A yawn (`sleepy_yawn`): its eyes half close and it sinks a little. It plays
when the user steps away and, from the presence module, late at night.

### Carried

Press on it and move the pointer more than 4 points: it is picked up by its
hole (`socket_grab`). Its feet kick for 0.7 s (`grabbed_kick`), then it
dangles (`grabbed_dangle`) and swings under the pointer like a pendulum
(1.15 Hz, damped), leaning against the way it is carried, never past 1.2
radians.

### Thrown and falling

Let go, it flies off at the speed it was carried, at most 15 m/s, facing the
throw when it is a real one. It falls under gravity (`fall_tumble`, the
motion engine spins it), bounces off closed screen edges, keeping a third
of its speed, goes through the sides that lead on to another display, and
lands with a squash and a wobble (`land_bounce`). A landing faster than
10 m/s leaves it dizzy (`dizzy`). It rests 0.6 to 1.2 s after landing, 1.6
to 2.2 s after one at 6 m/s or more, so a hard landing plays out whole.

### Hanging on an edge

Thrown hard enough (1.9 m/s or more) into a closed side or the top of the
screen, at least 0.3 m above the floor, it holds on for 1 to 2.3 s:

- on a side wall it clings by its side (`cling_wall_loop`, worried glances
  down), then slides down (4 times in 10, from 0.3 m/s,
  gaining up to 2.2 m/s), hops off (3.5 times in 10, `wall_hop_down`) or
  drops;
- on the top edge it hangs by its antenna loop (`hang_top_loop`, feet
  paddling), then the stem snaps back like gum and it drops
  (`hang_snap_drop`).

### Petting

Rub the pointer over it, no button pressed. Each point of travel warms it;
0.85 m of rubbing (fading at 1.3 m a second) makes it glow: it leans into
the hand, its eyes go `^^`, it blushes (`pet_loop`) and hearts rise over its
head. The glow lasts 1.8 s after the last rub that reached it. It stops a
stroll to enjoy it, and ignores rubbing while it is carried, hangs or plays
with the pointer.

### Chase the pointer

Two games, both off when "Plays with the pointer" is Off:

- **The pounce.** Jiggle the pointer on the spot (a long path that goes
  nowhere in half a second) within 1.8 m of it sideways and 1.2 m above the
  floor: a `!` pops over its head for 0.5 s, then it runs at the pointer
  (0.95 m/s) and pounces when its hand is 0.5 m away, an arc that carries
  its hand up to the pointer. It gives up 6 s after the last jiggle. With
  Catch, a hand that reaches the pointer holds the system pointer still for
  1.4 s; then it waits 18 s before another hunt.
- **The hoop.** When the pointer rests still for a second within reach and
  60 to 160 points above the ground (at the standard size), now and then
  (a chance of 0.04 a second) it runs under it, crouches 0.2 s and leaps so
  the hole in its body passes round the pointer (`chase_hoop_jump`). The
  top of the leap floats slowly (0.8 m/s, under 0.45 of gravity). It ends
  with a victory wiggle if the pointer went through the hole, else a
  puzzled tilt.

Neither starts during a call or a Focus, while it glows, or while the
pointer is on the jelly itself.

### Eat

"Serve a bubbleberry" (Play submenu), or a choice of its own: a dish with
three jelly berries (raspberry, lime, sky) is set down 0.95 m away. It
waddles over, stands with the dish by its berry hand, and eats the three
berries one by one (`eat_berry`: takes one, tosses it in, cheeks puff,
three chews, swallow, a little burp), 3.5 s a bite. The empty dish stays a
moment, then shrinks away.

### Play

"Roll a marble": a glass marble rolls in from the screen's edge on the side
with more room and slows to a stop a little short of the jelly. The jelly
goes after it (walking, or rolling when it is far) and plays with it
(`play_marble`: bats it, threads it through its hole, balances it on its
antenna loop, drops it), then goes after it again. The pointer can flick the
marble. After three rounds it lets it be; the marble lies still a moment and
pops.

### Mess

"Soap hiccup", or now and then by itself: two small hiccups, then a big one
drops a clump of foam from its mouth (`suds_hiccup`), which lands beside it,
on the side it faces and whole on the screen, as a suds pile of 11 bubbles.
Scrub the pile with the pointer pressed (1.8 m of scrubbing wipes it) or
click it (each click wipes a quarter); left alone for 90 s it dries, one
bubble popping every 2.5 to 5 s. Once clean the spot glints for 0.8 s and
the pile is gone. Only one pile at a time.

### Talking

The scene can carry a reply streaming in (`Mood::talking`): the mouth runs
syllables and the antenna bobs. Nothing in phase 1 makes it talk; it is
there for a later assistant.

### Its voice

Bubbly: short sentences that hop, the fact first, one exclamation mark at
most, a bounce or a bubble now and then, never in every line. Each kind
speaks its own way (see each kind's page); the jelly's reference lines and
how it speaks to an engine are in `src/modules/brain/voice.rs`
(`voice::JELLY`), the lines it says without one in
`src/i18n/voices/jelly.rs`: its bubbles ("Et hop, de retour en ligne !"),
what it tells of what the helpers notice (a low battery, a full disk, the
network gone, a meeting about to start, the Mac working hard or warm,
the coding agents' quota), the alert of a watch that fired, and the word it adds to a plain reading, the chat's small phrases ("C'est fait !", "Je
réfléchis…"), its empty pocket, its warning before a heavy model for
Claude Code and the welcome's hello (its title too: "Oh… bonjour." from
a caillou), hello again and tips, written by
hand for each kind in English and in French twice, tu and vous
(`i18n::voices::VOICED`, 42 keys; a test holds that no two kinds say one
the same way). In French every wibble says "tu" unless asked to say "vous"
(Settings › General › Language): what it says that no kind words its own
way (its troubles, its other glances, the whole welcome) has one tu form
for all (`i18n::voices::TU`). Settings stay in "vous", the app's voice;
error messages are the same for every kind.

It arrives after the welcome bouncing in, a ta-da as it lands
("Backstage and arrival").

### Its dance

When music plays it dances with its whole body, the one thing only a jelly
can: `dance_loop` is a phrase of four bars at 120 bpm (240 frames, 15 a
beat; `tools/blender/jelly_clips_dance.py`), played at the tempo
(`dance_speed`), down on every beat and up on the off-beat, squashed and
stretched further than the others can. The engine counts a beat every 15
frames of the clip and spins it, now and then, on the last of its 16 beats (rare: never in a dance's first phrase, once a dance at most, three minutes at least after the last one, `spins_in`; never with Reduce Motion), hopping over the floor on one arc as it turns (`spin_hop`), never rolled along it
(`dance_turns`, the whip, `JELLY_SPIN`): the phrase and the spin share one
clock, so the clip acts the spin and lands it on its frame 0. On every
beat the film pulses (mode 6) and the freckles light. The music starting,
it fades into the dance over a quarter of a second (half a beat at 120
bpm), so its first beat already dances. The music stopping in the middle
of the spin (or anything else taking over), it finishes the turn it began
as the dance fades, or lets go of its wind-up: it never unwinds the way it
came (`body.rs`, `dance_fade`).

| Beats | What |
|---|---|
| 1 to 3 | A bounce from side to side, down on the beat (squash 0.90) and up on the off-beat (1.07): the body 3.6 cm over the foot it leans to, tilted 10 degrees and its crown bending on 10 more, late (the jelly's curve); the nub on that side points up and out (the disco point), the other hangs; the free foot kicked out to its side on the off-beat; its eyes open on you for two beats, then happy squints |
| 4 | Square, both nubs up in a V, its eyes popping open, sparkling |
| 5 to 7 | The bounce again from the other side, looking at the nub it points with |
| 8 | An 11 cm hop off beat 7 (its shadow shrinking under it), landing with both nubs up in a V and a big smile |
| 9, 10 | Down in a deep squat (0.85), then a jiggle all over: the body wobbling side to side twice a beat (12 degrees), a squash ripple with it, the nubs shaking out at its sides, the crown and the antenna after it, eyes squeezed in the squat and open through the jiggle, a wobbly giggle |
| 11 | A tall stretch (1.14) with both nubs straight up to the sky, eyes wide, an "o" |
| 12 | A splat (0.84), nubs flung out, eyes squeezed a moment, wobbling back |
| 13, 14 | The bounce, then two hops growing (7.5 and 10 cm), the second landing with a V |
| 15 | Squeezed for the wind-up, nubs tucked in, eyes shut, a grin; it leaps into the turn |
| 16 | The whip turn, stretched, nubs and feet flung out, wheee; it lands on beat 1 |

Its window keeps every part in (no frame touches its edges in the reel's
`dance` shot); the build's motion check holds its planted feet, its nub
tips and the floor.

## Reactions

Reactions are short performances played over what it is doing
(`src/creature/reaction.rs`). Three sorts:

- **pulses** play once (a yawn, a pop of surprise);
- **holds** stay until something else happens (a sad droop, which no
  module plays: modules are offered nothing sad; waiting for what is
  dragged over it);
- **modes** switch a lasting state on or off (dance, quiet, focus).

| Reaction | Clip | What starts it in phase 1 |
|---|---|---|
| Curious | `idle_lookaround` | the apps module, on a switch to an app not used for half an hour |
| Sleepy | `sleepy_yawn` | the user stepping away; the presence module late at night |
| Wake | `sleep_enter` backwards (a stretch when awake) | the user coming back; the presence module ending a late drowse |
| Surprised | `surprised_pop` | offered to modules, unused yet |
| Delighted | a victory wiggle | offered to modules, unused yet |
| Remark | no clip: a glance up at the bubble over its head, then two little nods (the head; a kind without one nods its whole body) | the app, as a remark of its own shows in the speech bubble (`app::expression`), every kind |
| Nudge | `nudge_knock`: hops toward you, knocks twice on the glass | offered to modules, unused yet |
| Expecting (a hold), Catch, CatchMany, Gave | each kind's own (docs/animations.md, "Carrying"); the jelly: a film kept taut on its window, `idle_hop`, `come_back_tada`, `idle_wave` | the app, as something is dragged over it, dropped on it, taken back from it (`app::carry`) |
| Done | `proud_bubble`: blows one perfect bubble | offered to modules, unused yet |
| Dance (mode) | `dance_loop`, time-warped to the tempo, whenever it rests ("Dance") | the music module, while music plays |
| Quiet (mode) | `quiet_call_loop`: sits, a nub over its mouth | the calls module, during a call; the games module, during a game or a full-screen film |
| Focus (mode) | `focus_loop`: half lids, 6 s breaths, antenna still | the focus module, while a Focus is on |

The queue's rules: the same reaction pushed again while it waits or plays
counts once; each has a cooldown after it starts (Curious 10 s, Sleepy
60 s, Wake and Remark 5 s, Surprised 3 s, Nudge 8 s, Done and Delighted 2 s,
Gave 1 s, Expecting and the catches 0.3 s); nudges
come at most three in a row until a minute passes without one; the most
important waiting reaction starts when the stage is free and interrupts a
less important one (Done 7, Nudge 6, Surprised and the catches 5,
Delighted, Wake and Gave 4, Expecting 3, Curious and Remark 2, Sleepy 1); a reaction that waited more than 4 s is dropped. In
Quiet or Focus mode only reactions of importance 6 or more play, so a call
or a Focus is never interrupted by a yawn or a glance.

### Nudge

The knock on the glass (`nudge_knock`): a hop toward you, two knocks with
its berry hand, the antenna jingling. It is the creature's way of saying
something waits for you, so it never insists: three in a row at most.

## Over its head

A small pebble floats over its head when there is something to say
(`behavior::Overhead`): hearts while it glows from petting, z's while it
dozes, a `!` for the first moment of a chase or while something waits for
the user, three dots while something works for the user. Nothing while it
is carried or hangs. With Reduce Motion the pebble holds still.

When it has nothing of its own there, it tells what the modules noticed,
one thing at a time, each once (ARCHITECTURE.md, Glances), the way "How it
tells you" says: a speech bubble with its words (the default), where it
also says a short sentence of its own now and then (Remarks); or a small
pebble with an icon and a figure ("18%", "12 min"), on `loop` when it
cannot wait, for a few seconds; or nothing. Never a pebble and a bubble
together, and nothing because the pointer is on it: hovering it only
plays its reactions. Nothing while it is carried, falls, clings or
sleeps, in a call, or while its pocket, its window or its menu is open.

## Looks

### Themes

Four themes (`creature::palette::THEMES`), Periwinkle first and default:

| Theme | Body | Freckles | Lining | Cheeks | Feet | Loop | Eyes |
|---|---|---|---|---|---|---|---|
| Periwinkle | `#8C9BF2` | `#5560D0` | `#FFC9A8` | `#FF8FA3` | `#3D3A8C` | `#C8F06B` | `#F5B83D` |
| Matcha | `#9CCB8A` | `#4F8A5B` | `#FFE6B8` | `#FF9F9F` | `#2F4F3A` | `#FFD36B` | `#C29152` |
| Apricot | `#F7B27A` | `#C8663A` | `#FFF0D6` | `#FF7F8A` | `#6A3550` | `#8FE3E0` | `#3E8FD8` |
| Midnight | `#4A4E8F` | `#9AA4FF` | `#F2C7E8` | `#FF8FB8` | `#1E1C3D` | `#FFE08A` | `#8CF0C8` |

Eight colour slots (`creature::Palette`): the body (also the antenna stem
and eyelids), the freckles, the lining of the hole, the cheeks (and the
tongue), the feet (and the nub tips), the antenna loop, and each iris. A
new theme washes over the jelly from its hole outward (`recolor_wash`);
picked during a wash, the next one follows when it ends.

### Sizes

Tiny 0.6, Small 0.8, Standard 1, Large 1.3, Huge 1.7 (`WIBBLE_SIZE` takes
any factor from 0.5 to 3). Its window grows or shrinks around its middle,
its feet stay on the ground, and every distance and speed above scales with
it.

### Look of the render

A gummy body lit through (thickness measured by a depth pass, tinted
subsurface colour), soft wrap lighting, crisp shaped highlights, a fuzz
sheen and a rim that follows the theme; eyes and mouth drawn by the shader;
freckles that glow; a soap film with thin-film colours over the hole; a
contact shadow; at most 24 particles alive (pet bubbles, z bubbles,
sparkles, droplets, pop rings). The window is sacred: whatever a clip or
the squash does, the hole never closes below 0.6 of its rest size.

How each material is shaded comes from the asset, never from the kind's
id: the meta's `palette.material_slots` names the slot each material
wears, and a slot names a surface (`render::look`). The jelly's slots keep
the gummy shading above. A mineral kind's `stone`, `limbs` and `crystal`
(docs/caillou.md, "Its look") get a matte stone, a matte clay and faceted
crystals, a furry kind's `fur`, `nose`, `whisker` and fixed colours
(docs/tiggy.md, "Its look") a plush velvet fur, a glossy nose, hairline
whiskers and a matte prop, a fruity kind's `rind`, `limb`, `stem`,
`leaf`, `frame`, `fixed.lens` and `fixed.juice` (docs/melow.md, "Its
look") a waxy rind, vine limbs, a stem, a leaf lit through, a glossy
frame, mirror lenses and a juice box, a potted kind's `pot`, `soil`,
`petal` and its bud's stem and heart (docs/sprig.md, "Its look") a clay
pot glazed as its variant says, crumbly soil, clay limbs, a satin stem,
leaves with two faces lit through, a bud and soft petals, under the same light rig, ramp, edge,
tonemap, shadow and particles, so every kind belongs to the same app. A kind with nothing to
see through skips the thickness pass.

## Footprint

Its place on screen (`creature::footprint::Footprint::jelly`, its
`footprint::JELLY` shape; a caillou's is in docs/caillou.md, a tiggy's
in docs/tiggy.md), at the
standard size (multiply by the size factor):

| Part | Meters | Points |
|---|---|---|
| Window | 1.2 × 1.5 | 180 × 225 |
| Pad under the window's bottom (dangling feet, shadow) | 0.18 | 27 |
| Body (what touches the ground and walls) | 0.64 × 0.77 | 96 × 115.5 |
| Physics step | 0.02 | 3 |
| Roll radius | 0.33 | 49.5 |

The origin is the middle of the window's bottom, on the ground between the
feet. Hit boxes, where the pointer touches it (its hole counts: that is
where you grab it): the body; the antenna, 0.10 × 0.23 m above it; and the
band the arms reach out in, 0.78 m wide from 0.12 to 0.42 m up. What
swings out of those boxes takes the pointer where it is drawn: the antenna's
loop (0.075 m round), its stem (0.04 m round its top and its foot) and the
hands (0.06 m round). Clicks anywhere else in the window reach the apps
below.

Anchors, given facing right and mirrored when it faces left:

| Anchor | Where (sideways, up), meters | Socket |
|---|---|---|
| grab | (0, 0.432) | `socket_grab` |
| left screen edge contact | (-0.316, 0.26) | `socket_cling_R` |
| right screen edge contact | (0.316, 0.26) | `socket_cling_L` |
| top edge contact | (0, 0.948) | `socket_cling_top` |
| carry and strike (its hand) | (0.372, 0.25) | `socket_hand_L` |
| speech point over the head | (0, 1.06) | `socket_chat` |

The pocket, the detail view and the speech bubble open from 6 cm over
the top of what a kind shows (its body or what grows over it: the
jelly's antenna, the caillou's crystals, the tiggy's ears, the melow's
stem, the sprig's leaves and bud), `Footprint::opening`: the jelly's
speech point, and as near the head for every kind.

## The asset

`assets/creatures/jelly/` holds `jelly.glb` (the creature), `jelly_masks.png`
(a sidecar texture, not embedded), `jelly.meta.json` (its clips, events,
sockets, data-bone contract, palette and mask layout),
`jelly.validation.json` (the build's checks) and the props `prop_dish.glb`,
`prop_marble.glb` and `prop_foam.glb`. The app looks for them in the app
bundle's `Resources/creatures/jelly/`, then in the checkout;
`WIBBLE_CREATURE` names another GLB for the jelly. Every other kind has its
folder of the same shape ("Kinds" above), with its own toys' props
("Toys").

### Toys

Each kind plays with its own toys (`creature::kind::Kind::toys`), its own
way where it declares a play ("Own play" below), else each one
plays as the jelly's dish (set down, three bites eaten), marble (rolled
in, chased, batted, balanced, dropped) or suds (a hiccup, a pile to
scrub), is drawn from its prop (`ToyLook::prop`, a GLB in the kind's
folder, else the jelly's of that name) and has its row in the Play
submenu (a string of the `creature` module, its glyph by its look):

| Kind | Toy | Plays as | Prop | Menu |
|---|---|---|---|---|
| Jelly | the bubbleberry dish | dish | `prop_dish.glb` | Serve a bubbleberry / Servir une bullebaie |
| Jelly | the marble | marble | `prop_marble.glb` | Roll a marble / Lancer une bille |
| Jelly | the suds | suds | `prop_foam.glb` | Soap hiccup / Hoquet de savon |
| Caillou | a slate of three crystal shards | its own (docs/caillou.md, "Its play") | `prop_crystals.glb` | Offer crystal shards / Offrir des éclats de cristal |
| Caillou | a river pebble | its own (docs/caillou.md, "Its play") | `prop_pebble.glb` | Roll a pebble / Lancer un galet |
| Tiggy | a ball of yarn | its own (docs/tiggy.md, "Its play") | `prop_yarn.glb` | Roll a ball of yarn / Lancer une pelote de laine |
| Tiggy | a feather | its own (docs/tiggy.md, "Its play") | `prop_feather.glb` | Float a feather / Faire voler une plume |
| Melow | a beach tray of three juice boxes | its own (docs/melow.md, "Its play") | `prop_juice.glb` | Serve some juice / Servir un jus |
| Melow | a beach ball | its own (docs/melow.md, "Its play") | `prop_beachball.glb` | Toss a beach ball / Lancer un ballon de plage |
| Sprig | a saucer of three tiny watering cans | its own (docs/sprig.md, "Its play") | `prop_watering_can.glb` | Bring the watering can / Apporter l’arrosoir |
| Sprig | a dandelion puff | its own (docs/sprig.md, "Its play") | `prop_dandelion.glb` | Blow a dandelion puff / Souffler un pissenlit |

A prop stands in for the jelly's in shape: a dish's saucer
`prop_dish_saucer` (its top 0.016 m up) and its three bites where the
berries sit (`prop_bite_0` to `_2`), a ball one top node 0.08 m across
centred 0.040 m up with its parts parented to it (`tools/blender/creature_props.py`).
The toy shader shades each part by its material's name
(`render::toys::material::of`): Caillou's in its variant's stone and
crystal (the shards lit from inside, the pebble's quartz band), Tiggy's in
its cream and its eyes' colour (the wound yarn, the feather's barbs),
Melow's in fixed colours (a rattan tray, each juice box its flavour,
orange, mango and berry, with a label band and a pink straw; a beach ball
of red, yellow and blue gores between white ones, white caps at its
poles, painted in its own space so they roll with it); Sprig's are
shaded as the jelly's glaze for now (its render step). A
ball rolls as it goes; the feather skates along rocking (`ToyLook::turn`).

### Own play

A kind may play with a toy its own way rather than re-act the jelly's
scripts (`creature::play`, run by `behavior::own_play`): it declares, in
`<id>.play.json` beside its GLB (written by its Blender build), for each
toy it has, the beats it plays through. A kind without the file, a toy it
does not list, or a file that does not parse (said on stderr) plays as the
jelly does; the jelly declares nothing.

- **The beats.** `notice` (once, standing, as the toy comes out, turned
  its way; without it the jelly's startled look), `approach` (to the toy,
  `stand_m` from its middle, `face` `toward` it or `away`, its berry hand
  to it; after a ball, once it hurries it keeps hurrying until it is well
  within reach, so a ball rolling off about as fast as it walks never has
  it change pace every step), `settle` (once, the first time it gets there, before the first
  act: it sits down by its tray, and the acts start from there), `acts` (one
  picked by `weight` among those whose `needs` hold: `free`, the toy at its
  feet, `held`, still in its hold from the act before, or `any`; played
  `repeat` [min, max] times in a row; one that lets go of the toy in its
  hold, sideways, is played with its back to an edge closer than 1.5 m
  ahead when there is more room behind it: the toss, the header, the kick
  goes off into the room, not into the edge), `rounds` [min, max] acts in all,
  then `finish`; `give_up` when it has not reached the toy in 25 s. Between
  acts, a toy left free is gone after again; one still held goes on to a
  `held` act (none: dropped at its feet). A dish's play ends with its last
  bite, whatever its rounds.
- **A beat** is one clip played through once (`clip`: a clip the engine
  knows, or one of the kind's own the meta lists, up to 16, each in a slot
  of `ClipId::OWN`), as long as its `frames`, else its clip's in the meta.
  The scene carries it (`SceneToy::beat`: the beat, its count, its time,
  the hold), and the director plays it as `Base::Beat`, from the start for
  each new beat, at once and at the beat's time (a walk's stop is not
  waited for: the cues run on the beat's clock); a clip the asset lacks
  stands breathing. The values are bounded as they are read: a let go
  at most 10 m/s on each axis, an offset 1 m, a spin 60 rad/s.
- **Cues** on its clock, at a `frame` or at an `event` of its clip in the
  meta, each one of: `hold` (a socket, or a list whose middle it is: two
  hands), with `offset_m` from it and `spin_rad_s` about the toy's up axis
  (a ball on a fingertip); `release_m_s` [x, y] (let go at that velocity,
  then it flies, bounces and rolls on the toy's own physics and lands: a
  toss, a header, a kick; with nothing held, a ball lying on the floor
  where `at_m` is, give or take its width, is pushed off at that velocity,
  a poke or a flick, and one elsewhere is left be, so a finish can let go
  of a ball an act may have sent off already); `eat` (a dish's bite
  in the hold is gone). A dish's `hold` takes its next bite off it into the
  hold.
- **Where.** Creature space, meters from the origin between its feet, glTF
  axes as it faces right (x the way it faces, y up, z toward you), mirrored
  facing left. Each cue's `at_m` is the toy's centre at that moment, the
  socket's place in the clip plus the offset: the behaviour lets go of the
  toy from there. Without it, the socket's rest place.
- **Drawn.** Held, or flying inside the creature's window (a dish: in a
  beat, inside its window; noticed from afar, its own window has it), the toy is
  drawn with the creature (`SceneToy::held`): in its hold at the live
  socket (it glides there over 0.18 s from where it was, from another hold
  too; the gap at a let
  go closes over about 0.08 s); elsewhere its own window draws it (1.25 m
  tall: a toss that leaves the creature's window keeps under it).
- **Sockets** a play may hold at: any the GLB has, by name. Beyond the
  jelly's nine (`socket_hand_L`, `socket_hand_R`, `socket_mouth`...), a
  kind adds what its play needs, named this way: `socket_finger_L` and `_R`
  (a fingertip), `socket_foot_L` and `_R` (the top of a foot or shoe),
  `socket_head` (the top of its head), `socket_belly`, `socket_paw_L` and
  `_R` (a cub's), `socket_palm_L` and `_R` (the middle of a mitten),
  `socket_nose`, `socket_tail_tip`, `socket_toy` (on a bone of its own the
  clips key where the toy is, frame by frame).

```json
{ "toys": { "beach_ball": {
    "notice": { "clip": "glasses_peek" },
    "approach": { "stand_m": 0.40, "face": "toward" },
    "acts": [
      { "name": "spun on its hand", "clip": "shaka", "needs": "free",
        "cues": [ { "frame": 4, "hold": "socket_hand_L", "offset_m": [0, 0.07, 0],
                    "spin_rad_s": 14, "at_m": [0.377, 0.436, 0.097] } ] },
      { "name": "a lazy bat away", "clip": "lazy_high_five", "needs": "held",
        "cues": [ { "frame": 0, "hold": "socket_hand_L", "offset_m": [0, 0.07, 0],
                    "at_m": [0.389, 0.336, 0.091] },
                  { "event": "high_five", "release_m_s": [1.3, 1.9],
                    "at_m": [0.414, 0.653, 0.058] } ] } ],
    "rounds": [4, 4],
    "finish": { "clip": "finger_guns" },
    "give_up": { "clip": "remark_cool" } } } }
```

That was Melow's first placeholder, on clips it already had; its build now
writes its real play (docs/melow.md, "Its play"), each toy's place in its
clips on a bone of its own (`toy`, `socket_toy`) the clips key frame by
frame.
`tests/own_play.rs` checks each kind's: its clips in its GLB at the beats'
lengths, its sockets there, each `at_m` within 2 cm of where the clip has
the toy (`Animator::own_play_point`, the reference a build bakes against).

### Parts

Seven materials, each shaded its own way by exact name: `M_body`, `M_feet`,
`M_eye_L`, `M_eye_R`, `M_antenna_stem` (shaded like the body),
`M_antenna_loop`, `M_film`. The body's vertex colours (`COLOR_0`) carry
ambient occlusion, thickness, sheen and the distance to the hole. The mask
texture's channels: R the lining, G the cheeks, B the freckles' coverage, A
each freckle's id. No morph targets.

### Sockets

Empties parented to a bone:

| Socket | Bone | Rest position (Blender x, y, z) |
|---|---|---|
| `socket_mouth` | `crown` | (0, -0.16, 0.518) |
| `socket_hand_L` | `hand_L` | (0.372, -0.01, 0.25) |
| `socket_hand_R` | `hand_R` | (-0.372, -0.01, 0.25) |
| `socket_grab` | `hole` | (0, 0, 0.432) |
| `socket_cling_L` | `pillar_L` | (0.316, 0, 0.26) |
| `socket_cling_R` | `pillar_R` | (-0.316, 0, 0.26) |
| `socket_cling_top` | `antenna_loop` | (0, 0, 0.948) |
| `socket_bubble` | `film_center` | (0, 0, 0.31) |
| `socket_chat` | `crown` | (0, 0, 1.06) |

The cling sockets also carry the normal they press the edge with.

### Mirroring

Facing left, the jelly is drawn mirrored on x (the front face winding
flips). Its `_L` and `_R` sides swap with it: drawn mirrored, its `_L`
socket is the one on the `_R` side (`CreatureAsset::socket_mirrored`).

### Data-bone contract

Six bones carry data instead of geometry. A parameter is the delta of the
bone's glTF local translation from its rest translation, in its parent's
glTF axes; enum channels are keyed constant and rounded at run time. A
missing bone leaves its parameters neutral; all zero is the rest face.

| Bone | x | y | z |
|---|---|---|---|
| `ctrl_gaze` | gaze x, -1..1 | gaze y, -1..1 | wet look, 0..1 |
| `ctrl_lid_L`, `ctrl_lid_R` | upper lid, 0..1 | lower lid, 0..1 | eye shape (open, happy, closed, dizzy, wide, sparkle) |
| `ctrl_mouth` | shape (smile, o, wobbly, open smile, yawn, chew, flat, pout) | open, 0..1 | width and curve, -1..1 |
| `ctrl_fx` | blush, 0..1 | freckles, 0..1 (above 1: a chase) | inner light, 0..1 |
| `ctrl_film` | coverage, 0..1 | bulge, -1..1 | mode (calm, think, sad, muted, glassy, flash, beat) |

Besides translations, `ctrl_gaze`'s local scale x is the pupil size (1 at
rest) and a lid bone's twist about its local Z axis is the lid's tilt. The
antenna chain, the cheeks and the film's centre are moved by the motion
engine's springs, not by the clips.

### Clips

51 clips at 30 frames a second, each in place and starting at 0; reactions
hit in 3 to 5 frames and settle over 15 to 25. Loops: `idle_breathe`,
`walk_waddle`, `roll_loop`, `sleep_loop`, `pet_loop`, `grabbed_dangle`,
`fall_tumble`, `cling_wall_loop`, `hang_top_loop`, `think_loop`,
`dance_loop`, `focus_loop`, `quiet_call_loop`. Once: `sleep_enter`,
`grabbed_kick`, `land_bounce`, `wall_hop_down`, `hang_snap_drop`,
`chase_hoop_jump`, `eat_berry`, `suds_hiccup`, `proud_bubble`, `sad_droop`
(holds its last frame), `nudge_knock`, `surprised_pop`, `idle_lookaround`,
`dizzy`, `sleepy_yawn`, `play_marble`, `recolor_wash`, the antics
`idle_stretch`, `idle_wave`, `idle_sneeze`, `idle_peek`, `idle_hop`,
`idle_hum`, `idle_trip`, `idle_balance`, `idle_slow_blink`,
`idle_check_time`, and `come_back_tada`, `hide_burrow`, `hide_dive` (both
played backwards to come back); loops `peek_loop` and `peek_side_loop`;
and its own idle scenes `film_poke`, `speck_catch`, `antenna_propeller`,
`freckle_piano`, `melt_puddle` and `jiggle_startle` ("Idle"). Their events
(`impact`, `berry_toss`, `foam_drop`, `beat`...) and descriptions are in
`jelly.meta.json`. Every kind has the first 45 under the same names and
lengths; the engine also knows a kind's own clips (`ClipId`: Caillou's 20,
docs/caillou.md, and the others'), of which the jelly has only its six
idle scenes.

### Blender

The jelly is built from scratch by the scripts in `tools/blender/`, headless
and deterministic, then exported to glTF with fixed exporter settings (GLB,
Y up, skins, actions sampled at every frame, extras on, no morph targets,
no compression); the build fails if the exporter renamed a setting or any
check fails. `tools/blender/README.md` gives the command.
