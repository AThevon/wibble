# Animations, by kind

Every moment a wibble can be in, and what plays for it on each kind: a
clip of its asset, or code of the motion engine. Then what belongs to one
kind alone, what a new kind has to bring, and where each thing is in the
code. The pages of each kind say how a clip is acted (docs/creature.md for
the jelly, docs/caillou.md, docs/tiggy.md, docs/melow.md, docs/sprig.md);
this page says which one plays when. The code is the reference:
`src/motion/director.rs` picks the clips, `src/motion/meta.rs` names them.

## How a moment becomes motion

1. The behaviour (`src/behavior/`) does one thing at a time (`Doing`) and
   hands the motion engine a scene (`creature::scene::CreatureScene`: an
   activity, a mood, an antic, a hide, a reaction, a toy's beat).
2. The director (`src/motion/director.rs`) picks a base clip for what it
   does (`Base`, `Base::clip`, `Director::choose`) and an overlay clip for
   the reaction on stage (`reaction_clip_in`), the mixer blends them
   (`src/motion/mixer.rs`).
3. The procedural layers go on top (`src/motion/body.rs` and its
   neighbours): they are the same code for every kind, fed by the kind's
   meta.

The engine knows 167 clips by name (`ClipId`): the 45 shared ones every
kind has under the same names and lengths (`ClipId::shared`), then 122
that belong to one kind or a few, plus 16 slots for the clips of a kind's
own play (`ClipId::OWN`, named by its meta). What a kind plays is decided
by what its asset has (`Library::has`), never by its id: a kind's own clip
takes over where its GLB has it, and the shared clip plays otherwise.
Only three things in the motion read the id: the way it arrives
(`behavior::arrival_of`), how far it peeks during the welcome
(`behavior::peek_reach`), and its hatch in the welcome
(`src/ui/welcome/art.rs`).

## The matrix

How to read it: the second column is what every kind plays, re-acted by
each one in its own body (the 45 shared clips, or engine code). A kind's
column says what it plays instead or besides; "shared" means it has
nothing of its own there; "-" means nothing plays.

### At rest

| Moment | Every kind | Jelly | Caillou | Tiggy | Melow | Sprig |
|---|---|---|---|---|---|---|
| Resting | `idle_breathe` | shared | shared | shared | shared | shared |
| A fidget, every 20 to 60 s (`Director::choose`, `director::IDLES`) | half of them one of its idle scenes, drawn like a deck (each once before any again, never the same twice in a row; the lively ones left out with Reduce Motion, `LIVELY_SCENES`); the other half `idle_lookaround`, or a scratch or a weight shift by code (`Animator::fidgets`) | scenes `film_poke`, `speck_catch`, `antenna_propeller`, `freckle_piano`, `melt_puddle`, `jiggle_startle`; the rest a look round 40%, a film bubble 20% (`motion/film.rs`), a scratch or a shift | scenes `idle_polish`, `idle_rock_back`, `idle_crystal_count`, `idle_nod_off`, `idle_rumble_blame`, `idle_wave_mistake`, `idle_growth_spurt`, `idle_just_a_rock`; the rest a look round 35%, a scratch or a shift | scenes `groom_paw`, `snub_turn`, `sniff_stink`, `crab_hop`, `knead_biscuits`, `fly_snap`, `loaf_doze`, `tail_scold`; the rest a look round 30%, a scratch or a shift; `ear_twitch` over its ears now and then (`motion/tail.rs`) | scenes `hands_behind_head`, `sunbathe`, `shades_polish`, `belly_bongos`, `doze_catch`, `air_coin_flip`, `nail_buff`, `cloud_gaze`; the rest a look round 30%, a shift (no scratch: it has real arms) | scenes `leaf_shake`, `stem_twirl`, `leaf_flop`, `soil_check`, `leaf_fan`, `bud_sniff`, `root_wiggle`, `leaf_polish`; the rest a look round 30%, a scratch or a shift |
| An antic | see "Antics" | | | | | |
| Something works for the user | `think_loop`, three dots over its head (`behavior::Overhead`, drawn by the window) | shared | shared | shared | shared | shared |
| A reply streams in | code: syllables on the mouth, a bob of the antenna (`motion/talk.rs`) | shared | shared | shared | shared | shared |
| Music plays (Dance mode) | `dance_loop` at the tempo (`dance_speed`), a beat every 15 of its frames whatever its length (a kind's own phrase, 2 to 16 beats), a spin now and then on the last of its 16 beats by code (rare: never in a dance's first phrase, once a dance at most, three minutes at least after the last one, `spins_in`; never with Reduce Motion), hopping over the floor on one arc as it turns (`spin_hop`), never rolled along it (`dance_turns`: the jelly's whip, a stone's heavy turn, a melow's lazy one, a plant's gust); faded in over a quarter of a second as the music starts, and cut short in the middle of the spin it finishes the turn, never unwinds it | its own phrase, four bars (240 frames), all bounce: down on every beat and up on the off-beat from side to side, the crown bending on after the lean, a nub pointing up on that side, a foot kicked out, a V, a hop; a deep squat and a jiggle all over, a tall stretch with its nubs to the sky, a splat that wobbles back; two hops growing into the whip spin (`JELLY_SPIN`), nubs and feet flung out (docs/creature.md, "Its dance") | its own phrase, four bars (240 frames): heavy stomps from foot to foot tipped over the landing foot, the other lifted out and that arm up, both arms up as it gets into it, a near topple and a clumsy catch, a shy glance, its whole shell rocked like maracas on every half beat, the heavy spin (`STONE_SPIN`) arms out like a tightrope walker (docs/caillou.md, "Its dance") | its own phrase, four bars (240 frames): bats from foot to foot, raise the roof, a pounce, a tease, a leap, a boxer's skip, the air boxed, the spin a cartwheel star (docs/tiggy.md, "Its dance") | `slow_dance` once as the music starts (`Director::groove`), then its own phrase, four bars (240 frames) at half time: a step out to one side every two beats leaning over it, the other foot touching in and a snap out by its head on the backbeat, a nod on every beat, a slow wave of the arm into the snap, a glide leaning back, the melon dipping on every beat, a look at you over its glasses (a finger on the frame's corner) and a ting as it pushes them up, the lazy spin (`LAZY_SPIN`) lying back with its hands behind its head, the elbows out wide, and its ankles crossed (docs/melow.md, "Its dance") | its own phrase, four bars (240 frames): a plant in a breeze, rocking from foot to foot with the wave travelling up its stem to its leaves and its bud, a mitten floating up like a dancer's, a hop and a giggle each bar, a bar danced for you (its face turned side to side, a leaf raised like a hand, a mitten held out), a gust, the spin (`GUST_SPIN`, eased over the beat) holding its rim (docs/sprig.md, "Its dance") |
| A call (Quiet mode) | `quiet_call_loop` (`focus_loop` for an asset without it) | shared | shared | shared | shared | shared |
| A Focus (Focus mode) | `focus_loop` | shared | shared | shared | shared | shared |
| Its pocket or its window open | no clip: it stays at rest and turns to it (`behavior/doing.rs`, `Mood::panel_open`) | shared | shared | shared | shared | shared |
| A new colour | `recolor_wash` over what plays (`Director::recolor`) | shared | shared | shared | shared | shared |

### On the move

| Moment | Every kind | Jelly | Caillou | Tiggy | Melow | Sprig |
|---|---|---|---|---|---|---|
| A stroll | `walk_waddle`, at the pace of its travel | shared | shared; `stumble_catch` past 2.5 s of walking, about once in 25 s | shared; `strut` for 25 s after a petting, a Done or a Delighted; `prowl` with the pointer still within 1.2 m (`Director::gait`) | shared (its stroll), `walk_start` from a standstill | shared, `walk_start` from a standstill |
| In a hurry | `roll_loop` (the jelly's roll, faster than 1 m/s or the behaviour's `Rolling`) | shared, dizzy 1 time in 2 after 1 s of it (`dizzy`) | `roll_start`, `roll_loop`, `roll_stop` | `gallop_drop`, `gallop`, then `gallop_rise` back to a walk or `gallop_skid` to a stop (`Director::travel_fours`, `stop_fours`); never rolls | `jog` (`Director::stroll`); never rolls | `jog`; never rolls |
| Turning round | code: a little hop and squash as the model is mirrored (`turn_hop`, `turn_squash`) | shared | shared | shared, its tail swung across behind it (`motion/tail.rs`) | `walk_turn` under way, its stem swung round | `walk_turn` under way |
| Stopping | the walk ends on a foot down (`stop_delay`) | shared | shared | shared | `walk_stop`, or `walk_stop_right` from its right foot | `walk_stop` |

### In the hand and in the air

| Moment | Every kind | Jelly | Caillou | Tiggy | Melow | Sprig |
|---|---|---|---|---|---|---|
| Picked up | `grabbed_kick`, 0.7 s | shared | shared | shared | shared | shared |
| Held | `grabbed_dangle`, swung as a pendulum by code (layer P) | shared | shared | `grabbed_cool` | `grabbed_chill` | `hug_rim` |
| Carried fast (`panic_clip`) | - | - | `grabbed_panic_loop` past 0.6 m/s | `grabbed_flail` past 1.3 m/s | `grabbed_spin_grab_glasses` past 1.3 m/s | - |
| Falling | `fall_tumble`, spun by code | shared | shared | shared | shared | `parachute_fall` on a long fall that is not a throw (under 1.5 m/s sideways, 0.12 s in, the floor more than 0.3 s away) |
| The last 0.2 s before the floor | - | - | `fall_brace` | `fall_brace` | `fall_brace` | `fall_brace` |
| Landing | `land_bounce` | shared | shared | shared | shared | shared; `leaf_shake` after it when it was held before |
| Landing at 6 m/s or more | `land_bounce` | shared | `land_heavy` | `land_cat`, or `land_overdo` 1 time in 3 | `land_cool` | `plop_land` |
| Landing at 10 m/s or more | `land_bounce` | then `dizzy` | `land_heavy` then `dust_off` | `land_overdo` | `land_cool` | `plop_land` |
| Holding on to a side | `cling_wall_loop` | shared | shared | shared | shared | shared |
| Off a side | `wall_hop_down`, or a slide or a drop (`fall_tumble`) | shared | shared | shared | shared | shared |
| Hanging from the top | `hang_top_loop` | shared, the antenna stretched by code | shared | shared | shared | shared |
| Off the top | `hang_snap_drop` | shared | shared | shared | shared | shared |

### Asleep

| Moment | Every kind | Jelly | Caillou | Tiggy | Melow | Sprig |
|---|---|---|---|---|---|---|
| Falling asleep | `sleep_enter` | shared | shared | shared | shared | shared |
| Sleeping | `sleep_loop`, z's over its head (`behavior::Overhead`, the `snore` event) | shared | shared | shared | shared | shared |
| Stirring, after 40 s then every 35 to 80 s (`stir_clip`) | - | - | `sleep_turn` | `sleep_curl` | `sleep_lounge` | `sleep_fold` |
| Waking (`own_wake`) | `sleep_enter` backwards at 1.5x | shared | `wake_shy` | `wake_up` | `wake_up` | `wake_up` |

### The hand and the pointer

| Moment | Every kind | Jelly | Caillou | Tiggy | Melow | Sprig |
|---|---|---|---|---|---|---|
| Petted | `pet_loop`, hearts over its head | shared | `blush_shy` first, `happy_glow` after (`Director::petted`) | shared, then it struts | shared, `leaf_flick` after | shared, `leaf_shake` after |
| A jiggled pointer: the hunt | a run (`walk_waddle`), then a leap timed to the pounce (`chase_hoop_jump`, `Animator::time_pounce`) | shared | shared | `stalk_crouch` to creep, `butt_wiggle` coiled, `swat` in reach of a paw, `pounce`, then `pounce_catch` with the pointer caught | shared | shared |
| A pointer resting overhead: the hoop | `chase_hoop_jump` whole, a victory wiggle or a puzzled tilt at its end | shared | shared | shared | shared | shared |
| A pointer resting near it | - | - | `shy_peek`, `shy_hide_loop`, `dare_touch` (`Director::shy`) | - | `finger_guns` and `shaka` in turn, `lazy_high_five` where its hand reaches (`Director::cool`) | `lean_to_light` then `bask_loop` on its sunny side, `leaf_high_five` by its leaf, `sun_hop` over its bud (`Director::sunny`) |
| Left alone 8 minutes, then the pointer back | - | - | - | - | - | its leaves wilt by code (`motion/light.rs`), then `perk_up` |
| Where it looks | code: eyes, head, body after the pointer, blinks (`motion/look.rs`) | shared | shared, the whole stone turns (no `crown`) | shared | shared | shared, and its stem, bud and leaves lean to the pointer as to the light (`motion/light.rs`) |

### Reactions

Played over what it does (`reaction_clip_in`, `Director::direct_overlay`):
on the whole body at rest, the upper body on a walk, the face alone in the
air, nothing in its sleep (`Base::reaction_mask`).

| Reaction | Every kind | Jelly | Caillou | Tiggy | Melow | Sprig |
|---|---|---|---|---|---|---|
| Curious | `idle_lookaround` | shared | shared | shared | shared | shared |
| Sleepy | `sleepy_yawn`, heavy lids after by code | shared | shared | `yawn_big` | `yawn_stretch_cool` | shared |
| Wake (awake already) | no clip: a stretch by code (`Animator`, `stretch`) | shared | shared | shared | shared | shared |
| Surprised | `surprised_pop` | shared | shared | shared | shared | shared |
| Delighted | no clip: a victory wiggle by code (`delight`) | shared | `delighted_bristle` | shared, then it struts | shared | shared |
| Remark | no clip: a glance up at its bubble and two nods by code (`REMARK_NOD`) | shared | shared | shared | `remark_cool` | `remark_leaf` |
| Nudge | `nudge_knock` | shared | shared | shared | shared | shared |
| MeetingSoon | `nudge_knock`, the antenna ringing where there is one (`ring_antenna`) | shared | `watch_glance` | `watch_glance` | `watch_glance` | `watch_glance` |
| Done | `proud_bubble`, a soap bubble with a `!` | shared | shared (its crystals light, no change in the engine) | shared, then it struts | shared, without the bubble | `bloom` |
| Failed | `sad_droop`, held, a sniff after (no module plays it) | shared | shared | shared | shared | shared |
| Thinking | `think_loop` | shared | shared | shared | shared | shared |

### Hiding, the swap, the welcome

| Moment | Every kind | Jelly | Caillou | Tiggy | Melow | Sprig |
|---|---|---|---|---|---|---|
| Into the floor | `hide_burrow` | shared | shared | shared | shared | shared |
| Off a side | `hide_dive` | shared | shared | shared | shared | shared |
| Peeking at the bottom or the top | `peek_loop` (at the top, turned over by code) | shared | shared | shared | shared | shared |
| Peeking at a side | `peek_side_loop` | shared | shared | shared | shared | shared |
| Coming back | the going clip backwards, then `come_back_tada`; its face says "coucou" by code (`coucou_of`) | shared | shared | shared | shared, peeking over its glasses by code (`motion/shades.rs`) | shared |
| Another kind chosen | the burrow, the new kind loaded out of sight, the way back (`src/app/swap.rs`) | shared | shared | shared | shared | shared |
| A peek during the welcome (`app::welcome::peeks`) | `peek_loop`, `peek_side_loop`, as far out as `peek_reach` | 0.7 | 0.7 | 0.1 | 0.3 | 0 |
| Arriving after the welcome (`behavior::entrance`, `arrival_of`) | - | bounces in (`land_bounce` on each) | rolls in (`roll_start`, `roll_loop`, `roll_stop`) | gallops in (`gallop`), coils (`butt_wiggle`), pounces (`pounce`) | slides in at rest (`idle_breathe`) | grows up out of the floor where it arrives |
| Its flourish once in (`arrive_clip`) | `come_back_tada` | shared | `shy_peek` | `land_overdo` | `glasses_peek` | `bloom_show` |
| Its hatch in the welcome's window | drawn in 2D, not a clip (`src/ui/welcome/art.rs`) | a cream egg | a stone nodule cracked open like a geode | a striped egg clawed open | an egg split along a lazy wave | a seed it sprouts out of |

With Reduce Motion the hides, the peeks and the arrival are fades, without
a clip.

### Antics

The behaviour picks the antic (`behavior::antics`, `Antic::IDLE`); the
director plays the shared clip, or every other time the kind's own for
that slot (`OWN_ANTICS`, `own_antic_clip`). An own clip is as long as the
shared one, since the behaviour times the antic by its slot
(`Antic::seconds`).

| Slot | Shared clip (frames) | Jelly | Caillou | Tiggy | Melow | Sprig |
|---|---|---|---|---|---|---|
| Stretch | `idle_stretch` (75) | - | - | `stretch_cat` | `yawn_stretch_cool` | `morning_stretch` |
| Wave | `idle_wave` (60) | - | - | `flex` | `shaka` | `leaf_wave` |
| Sneeze | `idle_sneeze` (66) | - | - | `tiny_roar` | `snap_nod` | `pollen_sneeze` |
| PeekAround | `idle_peek` (84) | - | `idle_roll_fun` | `strut_lap` | `moonwalk_lap` | `ladybug_peek` |
| Hop | `idle_hop` (36) | - | - | - | `leaf_flick` | `leaf_shake` |
| Hum | `idle_hum` (120) | - | - | - | `slow_dance` | `breeze_sway` |
| Trip | `idle_trip` (78) | - | - | `tail_chase` | `air_guitar` | `bloom_show` |
| Balance | `idle_balance` (90) | - | `idle_juggle` | `knock_off` | `sip_juice` | `leaf_count` |
| SlowBlink | `idle_slow_blink` (54) | - | - | - | `glasses_peek` | `sun_soak` |
| CheckTime | `idle_check_time` (72) | - | - | - | - | - |
| Tada | `come_back_tada` (40) | - | - | - | - | - |

### Toys

The jelly's three scripts are the engine's (`src/behavior/toys.rs`,
`src/behavior/foam.rs`, `src/motion/toys.rs`); every other kind declares
its own play in `<id>.play.json` (`creature::play`, `behavior::own_play`),
each beat a clip in a slot of `ClipId::OWN`. A toy a kind does not
declare plays as the jelly's, on the shared clip.

| Kind | Toy (plays as) | Notice | Acts | Finish | Give up |
|---|---|---|---|---|---|
| Jelly | the dish (dish) | - | `eat_berry`, three times | - | - |
| Jelly | the marble (marble) | - | `play_marble`, three rounds | - | - |
| Jelly | the suds (hiccup) | - | `suds_hiccup` | - | - |
| Caillou | crystal shards (dish) | `shards_notice` | `shard_nibble`, `shard_light`, `shard_secret` | `shards_glow` | `toy_sigh` |
| Caillou | a river pebble (marble) | `pebble_notice` | `pebble_poke`, `pebble_roll`, `pebble_polish`, `pebble_cuddle` | `pebble_bye` | `toy_sigh` |
| Tiggy | a ball of yarn (marble) | `yarn_notice` | `yarn_pounce`, `yarn_bat`, `yarn_kick` | `yarn_done` | `groom_paw` |
| Tiggy | a feather (marble) | `feather_notice` | `feather_leap`, `feather_swats`, `feather_sneeze` | `feather_trophy` | `groom_paw` |
| Melow | juice boxes (dish) | `juice_notice`, then `juice_settle` once by its tray | `juice_sip`, `juice_toast` | `juice_done` | - |
| Melow | a beach ball (marble) | `ball_notice` | `ball_flick_up`, `ball_headers`, `ball_backhand`, `ball_foot_lounge` | `ball_done` | `hands_behind_head` |
| Sprig | watering cans (dish) | `can_notice` | `can_water`, `can_drink`, `can_shower` | `can_done` | `droop` |
| Sprig | a dandelion puff (marble) | `puff_notice` | `puff_blow`, `puff_toss_catch`, `puff_sneeze`, `puff_flick` | `puff_done` | `idle_lookaround` |

### Carrying

What it holds for the user (files dropped on it, `docs/modules/shelf.md`).
Its body acts four moments as reactions (`Reaction::Expecting`, `Catch`,
`CatchMany`, `Gave`, sent by `src/app/carry.rs`), each with the first
clip of its row its asset has (`director::CARRY_CLIPS`, `carry_clip`),
all of them clips the kinds already had. What it holds is drawn over it in
code (`src/ui/held.rs`), where and how its body offers (`held::Style`,
read from its sockets by `creature_view::grips`, never from its id), and
the sheets land on the beat of the clip that catches them
(`held::timing`). The second column is what a kind with the 45 shared
clips and hands does: a new kind has all of it for nothing.

| Moment | Every kind | Jelly | Caillou | Tiggy | Melow | Sprig |
|---|---|---|---|---|---|---|
| A drag comes over it (Expecting, held until the drop or until the drag goes away) | code: it gathers itself low (a squash), stands still, does not hunt the pointer | code: a soap film tightens on its window and quivers (`motion/film.rs`, `taut`) | `shy_peek`, stopped at its peek (`director::expecting_hold`): hidden behind its mittens, one eye out | `butt_wiggle`, looping: coiled, its rear wiggling | `glasses_peek`, stopped at its long look over its lowered glasses (`expecting_hold`) | `lean_to_light`, held at its end: leant to what comes, leaves open |
| The catch of one thing (Catch) | `idle_hop` and a glad wiggle; the sheet arcs to its hand | caught at the top of its hop: the sheet tumbles into its belly through the film, which pops, a ring spreading on the window | `delighted_bristle`: its crystals flash as the sheet lands over its raised mitten, where it shivers (nearly dropped) | `swat`: batted out of the air on the paw that leads at the tap, then snatched into its jaws | `lazy_high_five`: lobbed over its raised palm, shown a moment, then brought down that side and across under its face (never over its glasses) to its other arm | `leaf_high_five`: it falls like a leaf, side to side, and its leaf meets it |
| The catch of several (CatchMany) | `come_back_tada` and a glad wiggle; the sheets one by one, the number counting up | arms up, they tumble in one after the other | `happy_glow`: the pile held up at its side, clear of its face, crystals glowing | `pounce_catch`: the sheets fall in a pile on the floor where it strikes (`Footprint::strike`; what it held already is dropped there too), it dives on it and keeps it under its paws while it gloats, then takes it in its jaws as it sits up | `finger_guns`, the lot over its palm, then under its arm | `perk_up`: its leaves shoot up round them |
| Holding (`held::Style`) | `Hand`: up to three sheets and their number over the hand that leads (`socket_hand_L`, `_R`), a little late behind it; with no hand, at the footprint's carry point | `Belly`: small, afloat in the window of its belly (`film_center`), rocking slowly, the number on the rim | `Mitten`: held up from under by the mitten that leads (`socket_palm_*`), out past its side: the mitten shows below it | `Jaws`: by their top in its mouth (`socket_mouth`, for a kind with `socket_tail_tip`), hanging askew and swinging as it moves | `Arm`: between its body and the arm that does not lead (`socket_hand_*`, for a kind with `socket_glasses`), leaning out, its hand showing under it, so its gestures stay free | `Leaves`: between its two leaves (`socket_leaf_L`, `_R`), tipping as they do |
| The pointer comes for what it holds | code: held out a little, a little bigger | same | same | it does not hold it out: it grips | same | same |
| It is taken (Gave) | `idle_wave` | shared | `blush_shy`: a blush, mittens together, a look away | `groom_paw`: it plays it off | `shaka` | `leaf_wave` |
| More dropped on a lot it holds | the sheets fly straight to the lot, which stays where it is held | same | same | one: the same; several: its pile on the floor | same | same |
| It turns round | code: the lot changes hands over a third of a second (`held::turn`): its lean and its number never jump | same | same | same | same | same |
| A drag out cancelled | macOS slides the drag's pictures back to it; the lot fades back in where it is held, no reaction | same | same | same | same | same |
| It has them already | `Curious` | same | same | same | same | same |
| Reduce Motion | a fade where it is held, no flight, no drift; `Curious` as the drag comes, `Delighted` on the catch, nothing as it is taken | same | same | same | same | same |

While it holds, it lives as usual (its fidgets, antics and reactions go
on, what it holds riding the point it is held at): a caillou hiding its
face hides it behind the sheet. What it holds is never cut by its
window's edge nor drawn under the ground (`held::kept_in`), its paper is
light in both appearances (it lies on the desktop), and a small creature's
sheets and number are small with it. In a call or a Focus the four reactions
are dropped like any pulse of their importance: the sheets still fly.

Not made yet: a lasting layer in the mixer for a pose of its own while it
holds (`carry_hold_loop`: a caillou's two mittens, a tiggy's paw on the
pile), its number with what it holds (`carry_fuss`), and sheets drawn in
its 3D drawing (they are always in front of it).

### The layers of code

On top of the clips, for every kind (`src/motion/mod.rs` lists the order).
A clip says which it takes in its meta (`layers`: L look, S springs, Q
squash, F feet, B breathing, M film, P pendulum, R ripples).

| Layer | File | Every kind | Only where the asset has it |
|---|---|---|---|
| Yaw, hops, pendulum, spin, the roll on its outline | `body.rs`, `outline.rs` | yes | a rigid body is lowered onto its shell (Caillou's `rigid`) |
| Breathing, squash and stretch | `body.rs`, `spring.rs` | yes | the window kept open (the jelly's `hole`); no ripples on a rigid body |
| The look and the blinks | `look.rs` | yes | the head (`crown`), else the whole body |
| Foot planting | `body.rs` (`FootHold`) | yes | the feet held through a melow's stroll and a tiggy's drop onto all fours |
| The antenna chain | `antenna.rs` | - | the jelly's `antenna_*` bones |
| The soap film | `film.rs` | - | the jelly's `film_center` |
| A tail's sway and swish, the ears | `tail.rs` | - | Tiggy's `tail`; Melow's and Sprig's `stem` |
| The lean toward the light, the wilt | `light.rs` | - | Sprig's `light_lean` and `leaves` |
| The peek over the glasses | `shades.rs` | - | Melow's `glasses` and `brows` |
| Arms blended as arms | `arms.rs` | - | Melow's `arms` |
| Talking | `talk.rs` | yes | |
| The face (data bones) | `creature/face.rs`, `body.rs` | yes | a kind's own data bones (Caillou's `ctrl_geode`...) |
| Particles and ripples, from the clips' events | `fx.rs`, `body.rs` | yes | each kind's events (below) |
| A toy in its hands | `toys.rs` | yes | |

## What is each kind's own

Counted from each `<id>.meta.json`: every kind has the 45 shared clips.

### Jelly

- Clips: the 45 shared ones only, no play file.
- Its body: the antenna chain, the soap film, the hole kept open, the
  ripples (`simulation_owned_bones`: `antenna_02` to `antenna_loop`, the
  cheeks, `film_center`).
- Fidget: the film bubble. Rolls when it hurries. Dizzy after a long roll
  or a landing at 10 m/s.
- Toys: `prop_dish.glb`, `prop_marble.glb`, `prop_foam.glb`, the three
  scripts.
- Arrival: `Arrival::Bounce`, then `come_back_tada`.

### Caillou

- 20 clips the engine knows: `roll_start`, `roll_stop`, `stumble_catch`,
  `fall_brace`, `land_heavy`, `dust_off`, `shy_peek`, `shy_hide_loop`,
  `dare_touch`, `happy_glow`, `blush_shy`, `delighted_bristle`,
  `grabbed_panic_loop`, `sleep_turn`, `wake_shy`, `idle_polish`,
  `idle_rock_back`, `idle_juggle`, `idle_roll_fun`, `watch_glance`.
- 12 clips of its play (the "Toys" table).
- Meta: `rigid`, `roll`, no simulated bone, `crystals`. Sockets of its
  own: `socket_palm_L`, `socket_palm_R`.
- Events: `dust_puff`, `sparkle`, `crystal_flash`, `tap`, `pat`, `clunk`,
  `sneeze_dust`; the dust is `ParticleKind::Dust`.
- Props: `prop_crystals.glb`, `prop_pebble.glb`.
- Arrival: `Arrival::Roll`, then `shy_peek`.

### Tiggy

- 28 clips the engine knows: `stalk_crouch`, `butt_wiggle`, `pounce`,
  `pounce_catch`, `swat`, `strut`, `prowl`, `gallop`, `gallop_drop`,
  `gallop_rise`, `gallop_skid`, `land_cat`, `land_overdo`, `grabbed_cool`,
  `grabbed_flail`, `sleep_curl`, `ear_twitch`, `groom_paw`, `tiny_roar`,
  `tail_chase`, `knock_off`, `flex`, `stretch_cat`, `strut_lap`,
  `yawn_big`, `wake_up`, and the two it shares with Caillou, `fall_brace`
  and `watch_glance`.
- 10 clips of its play.
- Meta: `tail`, `ears`, `gaits` (a speed for each travelling clip).
  Sockets of its own: `socket_tail_tip`, `socket_toy`.
- Events: `squeak`, `roar`, `pounce`, `pebble_drop`, `lick`, `snore`,
  `chomp`.
- Props: `prop_yarn.glb`, `prop_feather.glb`.
- Arrival: `Arrival::Bound`, then `land_overdo`.

### Melow

- 26 clips the engine knows: `walk_start`, `jog`, `walk_stop`,
  `walk_stop_right`, `walk_turn`, `grabbed_chill`,
  `grabbed_spin_grab_glasses`, `land_cool`, `finger_guns`, `shaka`,
  `lazy_high_five`, `snap_nod`, `hands_behind_head`, `sleep_lounge`,
  `glasses_peek`, `leaf_flick`, `yawn_stretch_cool`, `sunbathe`,
  `slow_dance`, `air_guitar`, `sip_juice`, `moonwalk_lap`, `remark_cool`,
  and `fall_brace`, `wake_up`, `watch_glance`.
- 11 clips of its play.
- Its props on its body: the sunglasses (the meta's `glasses` and `brows`,
  `socket_glasses`, lowered by `motion/shades.rs`), the juice box of
  `sip_juice` (hidden in every other clip), its leaf (`stem`,
  `socket_leaf_tip`), two-bone arms (`arms`, `fingers`).
- Events: `finger_snap`, `ting`, `glasses_push`, `sip`, `strum`, `pew`,
  `high_five`.
- Props: `prop_juice.glb`, `prop_beachball.glb`.
- Arrival: `Arrival::Glide`, then `glasses_peek`.

### Sprig

- 28 clips the engine knows: `bask_loop`, `lean_to_light`, `bloom`,
  `droop`, `perk_up`, `morning_stretch`, `pollen_sneeze`, `leaf_shake`,
  `leaf_wave`, `hug_rim`, `parachute_fall`, `plop_land`, `sleep_fold`,
  `leaf_count`, `breeze_sway`, `ladybug_peek`, `sun_soak`, `bloom_show`,
  `remark_leaf`, `leaf_high_five`, `sun_hop`, and `walk_start`, `jog`,
  `walk_stop`, `walk_turn`, `fall_brace`, `wake_up`, `watch_glance`.
  The engine plays `droop` only as its watering can's give up: the wilt
  left alone or at night is code (`motion/light.rs`).
- 11 clips of its play.
- Its props on its body: its bud that blooms (the meta's `bloom`,
  `socket_bud`), its leaves (`leaves`, `light_lean`, `socket_leaf_L`,
  `socket_leaf_R`), its soil (`socket_soil`); its watering can is a toy
  (`socket_toy`, `socket_spout`).
- Events: `bloom_pop`, `pollen`, `crumbs`, `drops`, `pour`, `blow`,
  `stretch`.
- Props: `prop_watering_can.glb`, `prop_dandelion.glb`.
- Arrival: `Arrival::Sprout`, then `bloom_show`.

## A new kind: the checklist

### 1. The 45 shared clips

Same names, lengths and loops as the table in `src/motion/meta.rs`
(`DEFAULTS`), at 30 frames a second, each in place and starting at 0,
acted in its own body. The behaviour times the antics, the hides and the
swap by these lengths. Frames in brackets, loops marked.

- Rest: `idle_breathe` (90, loop), `idle_lookaround` (72), `think_loop`
  (90, loop), `dance_loop` (240, loop, a `beat` event: a phrase of four
  bars, each kind's own; a kind may write a shorter one, any whole number
  of beats the spin's 16 divide: 30, 60 or 120, `ClipId::keeps_length`),
  `quiet_call_loop`
  (120, loop), `focus_loop` (180, loop), `recolor_wash` (48).
- Travel: `walk_waddle` (24, loop), `roll_loop` (16, loop), `dizzy` (45).
- Sleep: `sleep_enter` (60), `sleep_loop` (120, loop), `sleepy_yawn` (60).
- The hand: `pet_loop` (40, loop), `grabbed_kick` (30), `grabbed_dangle`
  (60, loop).
- The air and the edges: `fall_tumble` (20, loop), `land_bounce` (24),
  `cling_wall_loop` (60, loop), `wall_hop_down` (24), `hang_top_loop`
  (60, loop), `hang_snap_drop` (30), `chase_hoop_jump` (36).
- Reactions: `proud_bubble` (54), `sad_droop` (45, holds its last frame),
  `nudge_knock` (30), `surprised_pop` (24).
- The jelly's toys, kept as the fallback of a toy it does not declare:
  `eat_berry` (84), `play_marble` (120), `suds_hiccup` (48).
- Antics: `idle_stretch` (75), `idle_wave` (60), `idle_sneeze` (66),
  `idle_peek` (84), `idle_hop` (36), `idle_hum` (120), `idle_trip` (78),
  `idle_balance` (90), `idle_slow_blink` (54), `idle_check_time` (72).
- Hiding and the swap: `hide_burrow` (30), `hide_dive` (24), `peek_loop`
  (120, loop), `peek_side_loop` (90, loop), `come_back_tada` (40).

With these alone a kind is whole: every moment of the matrix has
something to play.

### 2. Clips of its own, with no change in the engine

The engine plays any of its 90 named clips for any asset that has one, at
the moment the matrix gives. The cheapest character comes from these
names, as Melow and Sprig took Caillou's and Tiggy's:

- `fall_brace` (8, holds), `wake_up` (84) or `wake_shy` (66),
  `watch_glance` (45);
- one stir in its sleep: `sleep_turn`, `sleep_curl`, `sleep_lounge` or
  `sleep_fold` (90 each, starting and ending in `sleep_loop`'s pose);
- one way to be held: `grabbed_cool`, `grabbed_chill` or `hug_rim`, and
  one panic: `grabbed_panic_loop`, `grabbed_flail` or
  `grabbed_spin_grab_glasses`;
- one hard landing: `land_heavy` (with `dust_off`), `land_cat` (with
  `land_overdo`), `land_cool` or `plop_land`;
- a stroll: `walk_start`, `jog`, `walk_turn`, `walk_stop`,
  `walk_stop_right`; or a gallop: `gallop`, `gallop_drop`, `gallop_rise`,
  `gallop_skid`; or a roll's ends: `roll_start`, `roll_stop`;
- an own act for an antic slot: any clip of the "Antics" table, of its
  slot's length;
- a remark its own way: `remark_cool` or `remark_leaf`; a yawn: `yawn_big`
  or `yawn_stretch_cool`; a Done: `bloom`; a Delighted:
  `delighted_bristle`.

Mind what a name brings with it, since the engine reads the kind from its
clips:

| Having this clip | Also means |
|---|---|
| `gallop` | it travels on all fours and never rolls (`travel_fours`) |
| `jog` | it never rolls, and its feet are held through its stroll (`holds_feet`) |
| `groom_paw`, else `sunbathe`, else `bask_loop` | which idle scenes it draws from (`scenes`) |
| `grabbed_cool` or `grabbed_chill` | it panics only past 1.3 m/s (`panic_speed`) |
| `land_cool` | a melow: no soap bubble on Done, drops of juice on a hard landing, the coucou carried by its grin (`body.rs`: `juicy`, `shaded`) |
| `bloom` | a sprig: pollen for soap, a toy turned at `socket_toy` (`body.rs`: `potted`; `toys.rs`: `toy_turn`) |
| `sip_juice` | the bite of its dish is carried by `eat_berry` itself (`toys.rs`) |
| `shy_peek` | the shy play with a resting pointer, and its arrival's flourish |
| `finger_guns` | the cool play with a resting pointer |
| `bask_loop` | the sunny play, and the wilt when left alone |
| `leaf_shake`, `leaf_flick` | played after a petting; `leaf_shake` after it is let go too |
| `remark_cool`, `remark_leaf` | no nod by code on a remark |

Its arrival's flourish is the first it has of `shy_peek`, `land_overdo`,
`glasses_peek`, `bloom_show` (`arrive_clip`).

### 3. Clips of its own that the engine must learn

A new name is a change in `src/motion/`: a `ClipId` variant, its place in
`ClipId::ALL` and its row in `DEFAULTS` (`CLIPS` goes up), then where it
plays in the director (a `Base` variant, or a row in `OWN_ANTICS`, in the
idle scenes, in `own_wake`, `panic_clip`, `stir_clip`, `arrive_clip`,
`reaction_clip_in`). A new event is an `Event` variant, its name in
`Event::from_name` and what it spawns in `body.rs`. The clips of its play
need none of this: up to 16, named in its meta, in the slots of
`ClipId::OWN`.

### 4. The asset

In `assets/creatures/<id>/`, written by its Blender build
(`tools/blender/build_<id>.py` and its `<id>_*.py`,
`tools/blender/README.md`):

- `<id>.glb`: the skeleton with the bones the layers look up by name
  (`src/motion/rig.rs`: `root`, `cog`, `eye_L`, `eye_R`, `leg_L`,
  `leg_R`, `foot_L`, `foot_R`, `arm_L_01`, `arm_R_01`, `hand_L`,
  `hand_R`; `crown` if it has a head apart from its body), the face's
  data bones (docs/creature.md, "Data-bone contract"), the nine sockets
  (`socket_mouth`, `socket_hand_L`, `socket_hand_R`, `socket_grab`,
  `socket_cling_L`, `socket_cling_R`, `socket_cling_top`,
  `socket_bubble`, `socket_chat`) and those its play holds at
  (docs/creature.md, "Own play").
- `<id>.meta.json`, read by `src/motion/meta.rs`: `fps`, `clips` (name,
  frames, loop, layers, events), `simulation_owned_bones`, `walk`,
  `squash`, `footprint` or `roll`, and where it applies `rigid`, `gaits`,
  `tail`, `stem`, `light_lean` and `leaves`, `glasses` and `brows`,
  `arms`; its `palette` (`material_slots`, its variants) read by
  `src/render/look.rs`.
- `<id>_masks.png`, `<id>.validation.json`.
- `<id>.play.json` and a `prop_*.glb` for each toy
  (`tools/blender/creature_props.py`).

### 5. The code around it

- `src/creature/kind.rs`: its `Kind` (id, files, name and character keys,
  four `Variant`s, its toys) in `KINDS`; `src/creature/temperament.rs`:
  its `Temperament`; `src/creature/footprint.rs`: its `Shape`.
  `src/creature/` is the shared contract: a change there is its own PR.
- `src/behavior/entrance.rs`: its way in (`arrival_of`, an `Arrival`
  variant for a new one); `src/behavior/backstage.rs`: `peek_reach`.
- `src/render/look.rs` and `src/render/shaders/`: a `Surface` and a
  shader for a new material; `src/render/toys.rs` for its props'.
- `src/ui/design/habitat/<id>.rs` and `<id>_tokens.rs`, in `habitat::ALL`
  (docs/design.md, "Habitats"); `src/ui/design/icons.rs`: its icon;
  `src/ui/welcome/art.rs`: its hatch.
- Its words: `src/modules/creature/strings.rs` (its name, its character,
  its colours, its toys' menu rows, in English and French),
  `src/i18n/voices/<id>.rs` (the 39 keys of `voices::VOICED`, in English
  and in French tu and vous), `src/modules/brain/voice.rs` (its `Voice`).
- Nothing to do for what it holds (`src/ui/held.rs`, "Carrying"): with
  `socket_hand_L` and `_R` it holds in its hand (else at its footprint's
  carry point, `Shape::hand`) and acts the catch with the shared clips.
  To give it its own way: a row in `director::CARRY_CLIPS` for clips of
  its own, and a `held::Style` (its geometry in `held::rest`, its flight
  in `held::flight`, its timing in `held::timing`) chosen in
  `creature_view::grips` from a socket only it has.
- Nothing to do for the chooser's portrait (`src/ui/portraits.rs`), the
  swap (`src/app/swap.rs`) nor the bundle (`scripts/bundle.sh` copies
  every folder that has its GLB).

### 6. Its page, its tests, its renders

- `docs/<id>.md` after the other kinds' pages; its row in
  docs/creature.md, "Kinds" and "Toys"; its habitat in docs/design.md; its
  columns and its section on this page.
- `tests/<id>_asset.rs` after `tests/tiggy_asset.rs` (the asset follows
  its reference, the engine reads its meta and drives it through every
  scene, its own clips play and the other kinds never play them, its toys
  its own way). `tests/own_play.rs` holds every kind of `KINDS` to its
  play file; the tests of `src/creature/kind.rs` keep its colours equal
  to its meta's, those of `src/i18n/voices/` that no two kinds say a
  line the same way.
- Renders, all offscreen: `render_jelly --kind <id>` (poses, colours),
  `toys_snapshot --kind <id>`, `kinds_snapshot` (the chooser and the
  swap), `welcome_reel --kind <id>` (peeks and arrival), `hide_reel`
  (antics and hiding), `jelly_reel` (the scenes as MP4), and the Blender
  previews (`--previews`, `--anim`).

## Where it lives

| What | Where |
|---|---|
| The clips' names, lengths, loops, layers, events | `src/motion/meta.rs` (`ClipId`, `DEFAULTS`, `Event`, `Meta`) |
| Which clip plays when | `src/motion/director.rs` (`Base`, `Director::choose`, `OWN_ANTICS`, `reaction_clip_in`) |
| The blend of base and overlay | `src/motion/mixer.rs` (`Library`, `Mask`) |
| The layers of code | `src/motion/body.rs`, `look.rs`, `antenna.rs`, `film.rs`, `tail.rs`, `light.rs`, `shades.rs`, `arms.rs`, `talk.rs`, `fx.rs`, `toys.rs`, `outline.rs`, `spring.rs` |
| What it does and when | `src/behavior/` (`doing.rs`, `antics.rs`, `hide.rs`, `backstage.rs`, `entrance.rs`, `carry.rs`, `flight.rs`, `hang.rs`, `drowse.rs`, `fondness.rs`, `pointer_play.rs`, `hoop.rs`, `roll.rs`, `toys.rs`, `own_play.rs`, `overhead.rs`) |
| The scene between the two | `src/creature/scene.rs` (`SceneActivity`, `Antic`, `Mood`, `SceneHide`, `SceneToy`) |
| The reactions and their queue | `src/creature/reaction.rs` |
| What it holds: the clips, the way of holding, the flights | `src/motion/director.rs` (`CARRY_CLIPS`), `src/ui/held.rs` (`Style`, `rest`, `timing`, `pose`), `src/ui/creature_view.rs` (`grips`), `src/app/carry.rs` |
| The kinds, their tuning, their shapes | `src/creature/kind.rs`, `temperament.rs`, `footprint.rs` |
| A kind's own play | `src/creature/play.rs`, `assets/creatures/<id>/<id>.play.json` |
| The assets and their builds | `assets/creatures/<id>/`, `tools/blender/` |
| The welcome's peeks, the hatch | `src/app/welcome/peeks.rs`, `src/ui/welcome/art.rs` |
| The swap, the hiding's windows | `src/app/swap.rs`, `src/app/hiding.rs` |
| The reels and the sheets | `examples/` (docs/development.md, "Examples") |

## Keeping this page true

A new moment (a new `Doing`, a new reaction, a new `Base`) adds its row to
the matrix in the same change, with what each of the five kinds plays for
it and the clip a new kind must bring, or the shared one it can lean on.
A new clip adds its name here where it plays.
