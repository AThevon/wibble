# Apps

Module id `apps` (`src/modules/apps/`).

## What it reacts to

The jelly keeps half an eye on what you do. When you switch to an app you
had not used for half an hour, it looks around, curious (the `Curious`
gesture, `idle_lookaround`). Going back and forth between the apps you
work in is not news: it glances at most once every 3 minutes. Kept subtle
on purpose.

It stays calm for calls, slides and videos (Zoom, Teams, FaceTime, Webex,
Keynote, PowerPoint, QuickTime Player, TV, IINA, VLC, Photo Booth):
switching to them never makes it look up. Nor does a game that says it is
one (its category, or a place in a Steam library): games are the games
module's (docs/modules/games.md). Wibble itself, the login window,
the screen saver, the Dock, Spotlight, Control Center and other parts of
the system that take the focus for a moment are not counted as switches.

During a call or a Focus the glance is skipped: only what matters gets
through then.

## What it reads

Only the frontmost app's bundle identifier, every 2 seconds, from the list
macOS keeps for every app (`NSWorkspace`), and whether it says it is a game
(the category its `Info.plist` gives, where it lies). Never a window title,
never what is in the window, never which file is open.

## Settings

Settings › Wibble › Reactions and calm › Apps › **Look up when I switch apps** (on
by default), the page's main switch. Off, the frontmost app is not read at
all. Its bubble on that page is "!" (`Bubble::Look`).

## Permission

None.
