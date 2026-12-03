# Games

Module id `games` (`src/modules/games/`).

## What it reacts to

While you play, Wibble gets out of the way. When a game has been in
front for 2 seconds, the jelly leaves at the nearest edge, as during a
call, and its pocket, its bubble and what it shows over its head close
with it. Once it is out of sight nothing of it stays on screen (the
`Gone` stance; docs/creature.md, "Hiding"): no peek at the edge, nothing
to click by mistake, and nothing drawn, so the game has the Mac to
itself. About five seconds after another app came in front, it comes
back, as from any hiding: a quick look at a chat and back to the game
does not bring it out.

- It waits for Settings, the welcome or the pocket to be closed before
  it goes, as for a call.
- Call it back during the game ("Show" in the menu bar, the pocket's
  shortcut, or a click on its peek when it waits at the edge) and it
  stays until you leave that game, quiet. Hidden by you before the game,
  it is left where you put it, peek and all.
- Wibble itself in front (its Settings opened from the menu bar, its
  pocket), Spotlight, Control Center, the lock screen and the other
  parts of the system that take the focus for a moment do not end the
  game.
- **While you play** can keep it waiting at the edge instead, peeking as
  when you hide it (the `Out` stance), or in sight in its quiet mode
  (the `Quiet` stance): it sits still with a nub over its mouth, makes
  no mess, takes out no toy, and only the most important reactions get
  through.

While a game is under way, the modules are told a call is on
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

## What it reads

The frontmost app, every 2 seconds, from the list macOS keeps for every
app (`NSWorkspace`), as the apps module does: its bundle identifier (or
its executable's name when it has none), its name, where it lies, and
the category its `Info.plist` gives. Never a window, never what is in
it.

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

  Changed during a game, it applies at once. Saved as `meanwhile`
  (`vanish`, `edge`, `stay`).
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
- A game in a browser is the browser: it is never one.
- Waiting at the edge (its choice, or hidden by you before the game),
  its peek shows over the game too and rises when the pointer comes
  near; a click on it calls it back, and that click does not reach the
  game.

## Permission

None.
