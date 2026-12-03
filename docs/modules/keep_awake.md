# Keep awake

Module id `keep_awake` (`src/modules/keep_awake/`).

## What it does

Keeps the Mac and its screen awake in one click, for a presentation, a
long download or a video call on a quiet keyboard: neither goes to sleep
on its own while it is on, even with nobody at the keyboard. Closing the
lid still puts the Mac to sleep.

Three ways to turn it on or off, all the same switch:

- the **Keep awake** card in the pocket ("Sleeps as usual", or "Wide awake"
  while on, with how long is left) opens its sheet: a cup in a ring, the
  ring emptying over the length chosen and the cup steaming while it
  holds. The cup is the switch (a click, or VoiceOver's press, turns it);
  under it, the lengths (No limit, 1 h, 3 h) and the low battery line
  with its switch;
- **Keep awake** in the jelly's right-click menu, above Settings and Quit.

Off, the card looks like any other card (no mark, the same shadow), so it
does not draw the eye; on, it is filled with color. Settings keep the
settings: there is no switch for it there.

It always starts off: a Mac kept awake by mistake after a restart would
be no fun. It lets go when you turn it off, when the time you chose is up,
and when Wibble quits. The time you chose is counted on a clock that
keeps going while the Mac sleeps: an hour from 10:00 is over at 11:00, so
with the lid closed past then it lets go at the wake, not an hour of being
awake later.

The jelly perks up (`Wake`) when you turn it on, and yawns (`Sleepy`) when
it lets go: when you turn it off, from wherever, and when a chosen hour
runs out (not when Wibble quits).

While it holds, an ambient glance over the jelly's head: a cup and the
time left ("1 h", or "on" until you turn it off).

## What it uses

One power assertion from macOS (`IOPMAssertionCreateWithName`, of the kind
`PreventUserIdleDisplaySleep`, named "Wibble keeps the Mac awake"), held
while it is on and released right after. `pmset -g assertions` shows it.
Nothing is read, written or sent anywhere, and no thread runs.

## Settings

Settings › Services › Keep awake:

- **Offer to keep the Mac awake** (on by default), the page's main
  switch: the card and the menu item. Off, they go, the rest of the page
  with them, and a Mac kept awake is let go at once.
- **For how long**: until I turn it off (the default), 1 hour or 3 hours.
- **Let go when the battery runs low** (on by default): on battery with
  about a fifth left (macOS's early warning, looked at once a minute while
  it holds), it lets go with a yawn and says so, so a Mac left awake never
  runs itself flat.
  The countdown starts when it is turned on; choosing another length
  while it is on starts it again from that moment. A countdown pauses
  while the Mac sleeps anyway (lid closed).

Only the main switch and the length are saved.

## Permission

None: any app may keep the Mac awake.
