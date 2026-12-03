# Presence

Module id `presence` (`src/modules/presence/`), shown as "Away and back".

## What it reacts to

Wibble notices when you step away from the Mac and when you come back, and
reacts the way a pet on the desk would.

- **Away**: after 5 minutes without a key press, a click or a mouse or
  trackpad move, you count as away (the `Away` stance). The jelly yawns,
  and 5 minutes later, once it is resting or strolling, it lies down and
  sleeps until you are back (not while its window is open).
- **Back**: the first touch after that wakes it, with a stretch.
- **Late at night** (23:00 to 05:00), while you keep working, it yawns once,
  then again every 45 minutes or so. It stays drowsy a little after each
  yawn, and your next touch, 20 seconds or more later, shakes it off: you
  are not away, so nothing else would.

The yawns go through the jelly's queue like every other reaction: during a
call or a Focus, a yawn is skipped.

At the first late yawn of a night the jelly may also say "Getting late,
isn't it? I'm a little sleepy." (Remarks in ARCHITECTURE.md).

## What it reads

Only how long the keyboard, the mouse and the trackpad have been still,
every 3 seconds (one call to the window server). It never sees what you
type or where you click.

## Settings

Settings › Wibble › Reactions and calm › Away and back:

- **Doze off when I step away, wake when I'm back** (on by default), the
  page's main switch. Off, nothing is read at all, late at night
  included;
- **Yawn late at night** (on by default), while the main switch is on.

Their bubbles on that page: "z" for the doze (`Bubble::Doze`), "o" for
the yawn (`Bubble::Yawn`).

Settings saved before the main switch, with the away switch off and the
late one on, now read as the module turned off: the late-night yawns stop
until the main switch is turned on again.

`WIBBLE_AWAY_MINUTES` sets how long without input counts as away (default
`5`; `0` never counts you away, the late-night yawns still happen).

## Permission

None.
