# Creature

Module id `creature` (`src/modules/creature/`): how the jelly looks and
plays. It reads nothing of the Mac's and asks no permission; it sets the
jelly's setup (`module::Setup`, the pocket's cards included), which the app
applies at once, without a restart. Every choice is saved and kept across launches.

## Settings

Its sections land on the pages of several groups (`module::Page`): Looks,
Character and Hiding in the Wibble group, the three pages of the Pocket
group, Screenshots and screen sharing in Privacy, and Language, Startup, Energy
and About in General. A choice of more than two options is one row with its
value, its options in a sheet.

Settings › Wibble › Looks:

- **Your wibble** / **Votre wibble** (`Control::Kinds`, at the top, only
  while two kinds or more have their asset): the chosen kind's portrait
  breathing beside the options (it blinks when the theme or the kind
  changes, docs/design.md "The window's touches"), one option per line, each
  with a small still portrait of the kind drawn at launch by the real
  renderer (`ui::portraits`, its first colour, a quiet pebble until it is
  in) and its character under its name: Jelly, "Curious and playful";
  Caillou, "Shy and clumsy"; Melow, "Super chill"; Sprig, "Curious and
  sunny"; Tiggy, "Cocky and mischievous". Choosing one swaps the wibble on the desktop
  (docs/creature.md, "Kinds"). Saved as `kind` (the kind's id, `jelly`
  by default); a saved kind whose asset is missing shows the jelly and
  stays saved. The name stays whatever the kind.
- **Name**: what the jelly is called, empty by default (then it is
  Wibble), in a box of one line at the row's end (200 pt, narrower on a
  small window; a long name slides along, never wraps): Return or leaving
  the box saves it, and "Saved." shows right under it. Saved trimmed, on
  one line, at most 24 characters; a name that tidies to the one in use
  shows tidied again. Every text that names it follows at once: the
  menus, the Settings page, the pocket and VoiceOver's label for the
  jelly.
- **Theme**: the chosen kind's colour variants, as swatches of one size,
  the one worn with a check: for the jelly Periwinkle (the default),
  Matcha, Apricot or Midnight (saved as `theme`, as before); for the
  caillou Amethyst (the default), Citrine, Aquamarine or Rose quartz; for
  the melow Honeydew (the default), Watermelon, Cantaloupe or Canary; for
  the sprig Terracotta (the default), Glazed, Moss or Dusk; for the tiggy Amber (the default), Snow, Golden or Midnight
  (saved under `variants`, by kind id, so each kind keeps its own). A new theme washes
  over the jelly from its hole outward; the window's colours follow.
- **Size**: Tiny, Small, Standard, Large or Huge (0.6, 0.8, 1, 1.3 and 1.7
  times the standard size, where the jelly stands about 115 points tall,
  150 with its antenna). Its window grows or shrinks around its middle, its
  feet stay on the ground, and it walks and runs at a pace that matches its
  size.
  The sheet draws each size as a silhouette that grows.

Settings › Wibble › Character:

- **How lively**: Calm, Lively (the default) or Very lively: little
  antics of its own every few minutes.
- **Plays with the pointer**: Off, Chase (the default: it runs after a
  jiggled pointer and pounces, never holds it) or Catch (a pounce that
  reaches the pointer holds it still for a moment).
- **How it tells you**: Bubble (the default: what the helpers notice in
  a speech bubble, in its own words, and a remark now and then), Pebble
  (the figure alone over its head, about six seconds, once; it says
  nothing) or Never (nothing over its head). One thing at a time, each
  told once and again only when it really changes; pointing at it tells
  nothing. Saved as `tell` (`bubble`, `pill` or `never`), handed to the
  core in `Setup::tell`.
- **How often**, shown only with Bubble: Urgent only, Quiet (the
  default: a bubble an hour at most) or Often (one a quarter of an hour
  at most). What cannot wait is said at once whatever the pace; nothing
  during a call, no chatter in a Focus or a timer, nor on the first day
  but its hello. Saved as `talk` (`never`, `rarely` or `often`, the codes
  of the former "Talks on its own": `never` is now Urgent only).
- Settings saved before "How it tells you" have no `tell`: it is made
  from the former `glances` ("Shows what it notices": `off`, `quiet`,
  `all`) and `talk` each time they are read, until a way is chosen.
  `glances` `off` gives Never; else `talk` `never` gives Pebble (it
  showed pebbles and never spoke); else Bubble, at the saved pace.
  `glances` is left as it was for an older Wibble sharing the folder.
  The first change of **How often** saves `tell` as it is then, so the
  pace alone never changes how it tells; the first choice of a way from
  pebbles made this way sets `talk` back to `rarely` (its `never` was
  "never speaks", not a pace chosen for its bubbles).
- With the brain on, the brain's **Its own words for remarks** joins this
  page (`docs/modules/brain.md`).

Settings › General › Energy:

- **Quality**, how much the Mac may spend drawing it:
  - **Saver** (saved as `battery`): two samples of antialiasing, no thickness pass (the
    jelly's glow comes from the baked thickness), fewer particles, its
    motion drawn 30 times a second in your hand (carried, thrown,
    falling, petted, and a moment after) and 15 on its own (it breathes,
    walks, plays, reacts), and a still jelly redrawn 6 times a second
    for its shimmer;
  - **Balanced** (the default): the full jelly (four samples, the
    thickness pass), its motion at every frame (60 a second when it
    moves, 30 at rest) and its shimmer redrawn 15 times a second when it
    holds still;
  - **Effects**: the same, with the shimmer 30 times a second. Not 60:
    the shimmer drifts slowly, and 60 would keep the app ticking at 60
    all day for it.
- **Battery in Low Power Mode** (on by default): switches to Saver while
  macOS is in Low Power Mode, whatever was chosen, and back when it ends.

These rates are for a 60 or a 120 Hz display; on another they are whole
divisions of its own (50 and 25 on a 50 Hz display), never above it
(ARCHITECTURE.md, the tick). A Mac that runs hot (thermal state serious)
moves at the pace of Saver (30 in the hand, 15 on its own) with the look
chosen; critically hot, it takes Saver whole. The window's pacer (`ui::creature_view::Pacer`)
counts every rate in ticks of the pace the tick tells it
(`creature_view::Tempo`), so the tick that is due draws.

Settings › General › About: the version, and **Run the welcome again**
(a note and its button): the welcome (`docs/using.md`) once more, run by
the core (`app::welcome`): the one left half-way where it stopped, else a
new one whose modes start on **As it is now**, so nothing changes unless
it is changed there.

The three pages of Settings › Pocket (Layout, Pockets, Shortcut) are
drawn by the core itself: each of the module's sections there names its
part (`Control::Pane(CorePane::Pocket(part))`) and holds no other
control. Its editor (`ui::pocket_editor`, ARCHITECTURE.md, the pocket's
page) holds the behaviour: **Edit the pocket** (the pocket's edit mode),
density, where it opens, the Ask field; the pockets (the one in use, its
name, its Focus modes, a new one, reset, delete); the shortcut (on by
default, ⌃⌥Space, its keys typed anew; when another app holds them, the
page says so). Following a Focus with a pocket is not offered while
nothing tells which Focus is on. The pocket itself (its tiles, their
places and sizes, the chat's tile, Wibble's choice, the grid) is edited
in place, in the pocket's edit mode.

On a first launch (no settings at all) the module saves the first pocket
at once (`Pocket::fresh`): the everyday profile holds `ESSENTIALS`,
Battery, Timer and Sticky note (Keep awake in Battery's place on a Mac
without a battery, asked once of IOKit, no permission; a card whose module
is shipped off by default left out), and its last cell for what matters
now. The welcome's pocket step then sets the profile in use to the cards
picked there (`welcome::chosen_pocket`, a `PocketEdit::Restore` of the
profile `Profile::holding` them). No pocket starts with a plain tile
"Wibble's choice": one comes only from the edit mode ("Let Wibble pick").
An install that ran before keeps its pocket, saved or not: `pocket` stays
`None` until it is first changed, read as the four tiles "Wibble's
choice" it always was; the core makes such tiles cards once at launch
(`Profile::pinned`, a `PocketEdit::Pin` of the helpers on in pocket
order, each profile's version then 3).

Its menu (the creature's right-click menu): **Edit the pocket**, which
opens the pocket's edit mode (its key is the core's `EDIT_MODE`: the core
takes it before the module), and **Visible in screenshots**, the switch
of Screenshots and screen sharing the other way round.

All of it is saved here, under `pocket`, and changed through
`module::pocket::PocketEdit` inputs from that page (ARCHITECTURE.md, the
pocket). A pocket saved before profiles
(`pocket_cards`, `pocket_suggest`) becomes the first profile: two columns,
as many rows as its cards took, an odd count kept as a limit; those two
values are left as they were for an older Wibble.

Asleep, the jelly is redrawn at most 4 times a second, as the light jelly
of Saver, whatever the quality: it only breathes.

The very first time Wibble runs, the module keeps the day (`met_at` in
its settings, written at once unless the settings could not be read) and
the jelly says hello: "Hi, I'm Wibble! Click me to see my pocket." For a
day after it says nothing else of its own. An install from before the day
was kept (a settings file with something in it, but no `met_at`) is not a
first launch: the day is set two days back, with no hello, so an update
does not bring a welcome and a day of silence.

Settings › General › Startup (with the `login` module's switch):

- **Show Wibble in the menu bar** (on by default): a small icon at the
  top of the screen, the silhouette of the kind on the desktop, with a
  menu to show or hide it, send it to sleep for an hour, open its pocket,
  open Settings, check for updates and quit (`docs/using.md`, "The menu
  bar icon"). Off, the right-click menu on the wibble is the only way
  in. Saved as `menu_bar`, handed to the core in `Setup::menu_bar`.

Settings › General › Language:

- **Wibble speaks**: System (the default), English or Français.
- **Tu ou vous**, shown only while Wibble speaks French: "Wibble tutoie"
  (the default, for an install from before it too) or "Wibble vouvoie".
  The wibble says "tu" or "vous" in everything it says itself (its
  remarks, its answers, its little lines in the chat, the welcome); the
  Settings pages keep "vous", they are the app speaking. Saved as
  `address` (`tu` or `vous`), handed to the core in `Setup::address`.

Settings › Privacy › Screenshots and screen sharing:

- The shared screen (`Control::Scene(Scene::SharedScreen)`): your screen
  and what others see, the wibble of your kind on both, gone from theirs
  while it is hidden; it fades out or back once as the switch turns.
- **Hidden from screenshots and screen sharing** (off for a new install,
  a choice saved staying as saved), a plain switch (no main switch: the
  scene shows either way): on, macOS is asked to leave every Wibble
  window out of screenshots, recordings and screen sharing
  (`NSWindowSharingType::None`: a request, macOS and the capturing app
  decide); off, Wibble shows in them as any window, which is what lets it
  be filmed. The windows opened later follow the switch too. What must
  hold in a meeting does not rest on it: the wibble leaves during a call
  (docs/modules/calls.md), the clipboard card reads as dots
  (docs/modules/clipboard.md) and the API key is never shown
  (docs/modules/brain.md).

The right-click menu has the same choice the other way round: **Visible
in screenshots**, checked while Wibble shows in them; unchecking it turns
the switch on, and the switch unchecks it.

Wibble is drawn only when something moves (its shimmer included, at the
rates above), and nothing is drawn while no one can see it: a window that
is covered, or on a display asleep or locked.

## Environment variables

| Variable | Effect |
|---|---|
| `WIBBLE_SIZE` | a size factor from 0.5 to 3 that wins over the saved size; the Settings page says so |
| `WIBBLE_QUALITY` | `battery`, `balanced` or `effects`, winning over the saved quality; the Settings page says so |
| `WIBBLE_THERMAL` | `serious` or `critical`: the pace and the look of a Mac that runs hot |
| `WIBBLE_LANG` | `en` or `fr`, winning over the saved language; the Settings page says so |

## Permission

None.
