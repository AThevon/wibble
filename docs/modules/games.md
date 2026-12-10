# Games

Module id `games` (`src/modules/games/`).

## What it reacts to

While you play, or watch a film in full screen, Wibble gets out of the
way. When a game has been in front for 2 seconds (or a film has played
in full screen for 2 seconds, see "What counts as a film"), the jelly leaves at the nearest edge, as during a
call, and its pocket, its bubble and what it shows over its head close
with it. Once it is out of sight nothing of it stays on screen (the
`Gone` stance; docs/creature.md, "Hiding"): no peek at the edge, nothing
to click by mistake, and nothing drawn, so the game has the Mac to
itself. About five seconds after another app came in front, it comes
back, as from any hiding: a quick look at a chat and back to the game
does not bring it out. After a film it waits about ten seconds: a pause
for a word or a sip, or a moment out of full screen to pick the next
episode, does not bring it out either.

- It waits for Settings, the welcome or the pocket to be closed before
  it goes, as for a call.
- Call it back during the game or the film ("Show" in the menu bar, the
  pocket's shortcut, or a click on its peek when it waits at the edge)
  and it stays until you leave that game or the film ends, quiet. Hidden by you before the game,
  it is left where you put it, peek and all.
- Wibble itself in front (its Settings opened from the menu bar, its
  pocket), Spotlight, Control Center, the lock screen and the other
  parts of the system that take the focus for a moment do not end the
  game or the film.
- **While you play** can keep it waiting at the edge instead, peeking as
  when you hide it (the `Out` stance), or in sight in its quiet mode
  (the `Quiet` stance): it sits still with a nub over its mouth, makes
  no mess, takes out no toy, and only the most important reactions get
  through.

While a game or a film is under way, the modules are told a call is on
(`Host::in_call`, which follows the `Quiet`, `Out` and `Gone` stances): the
clipboard card shows nothing in clear meanwhile (docs/modules/clipboard.md),
which suits a game streamed too.

The apps module never looks up at a game coming in front
(docs/modules/apps.md).

## What counts as a game

The app in front, when one of these holds:

1. **It says so**: its `Info.plist` files it under a game category
   (`LSApplicationCategoryType` is `public.app-category.games`, or a
   kind of game such as `public.app-category.puzzle-games`). The App
   Store asks every game for it; most games from elsewhere set it too.
2. **It comes from Steam**: it lies in a Steam library, on any disk
   (`.../steamapps/common/...`). Steam itself is not a game.
3. **You count it as one**, on the Settings page.

Never full screen alone: many people work in full screen, and the
wibble would be gone all day.

## What counts as a film

Unless **Also during a full-screen film** is off, the app in front
plays a film when one of its windows fills a whole display (full
screen, in its own space or not) and:

1. **Something keeps the display awake for it.** Every player and every
   browser asks macOS to keep the display on while a video plays, and
   lets go at the pause (`pmset -g assertions` lists them). Seen on the
   Mac:
   - QuickTime Player holds `PreventUserIdleDisplaySleep` itself
     ("com.apple.coremedia...").
   - Safari holds `PreventUserIdleDisplaySleep` itself ("com.apple.WebCore:
     HTMLMediaElement playback"), for a video with sound that does not
     loop: YouTube, Netflix, a film. Its WebKit processes only hold
     system sleep assertions, which do not count.
   - Chrome holds `NoDisplaySleepAssertion` in its main process ("Video
     Wake Lock").

   The assertion may be held by the app, by one of its helpers (a
   process whose executable lies inside the app's bundle), or for it
   (`AssertionOnBehalfOfPID`). Never by Wibble: its own "keep the Mac
   awake" does not count. Never by another process: `caffeinate` run in
   a full-screen Terminal is no film.
2. **Or it is a video player** in full screen: QuickTime Player, TV,
   IINA, VLC, Infuse, Movist, mpv, Elmedia Player, Plex. A player
   counts even when nothing keeps the display awake for it, until it is
   seen doing so: from then on, its letting go is a pause.

Full screen alone, a video in a window, a paused film: none counts. A
game in front is a game first.

Under a camera housing (a MacBook with a notch) a full-screen window
sits below it, one point taller than a window filling the space under
the menu bar, and macOS keeps the menu bar's windows on screen: it
counts only while the desktop does not show on that display, as in a
full-screen space.

## What it reads

The frontmost app, every 2 seconds, from the list macOS keeps for every
app (`NSWorkspace`), as the apps module does: its bundle identifier (or
its executable's name when it has none), its name, where it lies, and
the category its `Info.plist` gives.

For films, at the same pace and only while they count and the app in
front is no game: the owner, level and frame of each window on screen
(`CGWindowListCopyWindowInfo`, the desktop's included; never a window's
name, never what is in it, which would need the screen recording
permission), the displays'
frames and camera housings (`NSScreen`), and, only when a window fills
a display, the power assertions by process
(`IOPMCopyAssertionsByProcess`) with the executable path of the
processes holding one. Measured on macOS 27: under a tenth of a
millisecond of processor time for each, every 2 seconds.

## Settings

Settings › Wibble › Reactions and calm › Games:

- **Step aside during games** (on by default), the page's main switch.
  Off, nothing is read and a game under way ends for the jelly. Its
  bubble on that page is "…" (`Bubble::Hush`).
- **While you play**, one of three:
  - **Out of sight, nothing left on screen** (the default): it leaves at
    the nearest edge and nothing of it shows until it comes back;
  - **Waiting at the edge**: it leaves and peeks from the edge, rising
    when the pointer comes near, as when you hide it;
  - **In sight, quiet**: it stays, still and silent.

  Changed during a game or a film, it applies at once. Saved as
  `meanwhile` (`vanish`, `edge`, `stay`).
- **Also during a full-screen film** (on by default): a video playing
  in full screen, in a player or a browser. Off, no window and no
  assertion is read, and a film under way ends for the jelly. Saved as
  `films`. During a film the page says since when ("A film in full
  screen since 21:05: Safari.").
- A line about the last app in front other than Wibble (Wibble itself
  is in front while you read its Settings): during a game, since when
  ("A game since 21:05: Hades."), and why it counts ("Hades comes from
  Steam: it counts as a game.").
  - For a game: **Not a game: ignore** *the app*, for an app that files
    itself under games and is not one for you (a launcher, a game
    engine's editor). The game under way ends at once. For an app you
    counted yourself, the button is **Not a game after all**.
  - For any other app: **Count** *the app* **as a game**, for a game
    that does not say so (an emulator, a game from another store).
- The apps you counted and the ones you ignored, and **Forget these
  choices**, which empties both lists. Saved as `marked` and `ignored`.

## Limits

- A game that does not say it is one, outside Steam, is not noticed
  until you count it.
- A game in a browser is the browser: it is never one (unless it plays
  in full screen and keeps the display awake, as a film does).
- A video that is muted or loops, in Safari, does not keep the display
  awake: it is no film (a background video, a preview). Chrome keeps the
  display awake for those too.
- A film in a window, not in full screen, is no film: the jelly stays.
- With the menu bar set never to hide, a full-screen window sits under
  it and is not seen as full screen (on a Mac without a notch).
- On a MacBook with a notch whose Finder shows no desktop at all
  (`CreateDesktop` turned off), a window filling the space under the
  menu bar while a video plays counts as a film.
- Waiting at the edge (its choice, or hidden by you before the game),
  its peek shows over the game too and rises when the pointer comes
  near; a click on it calls it back, and that click does not reach the
  game.

## Permission

None.
