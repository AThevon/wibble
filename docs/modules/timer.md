# Timer

Module id `timer` (`src/modules/timer/`).

## What it does

A focus timer: start it, work, and the jelly tells you when the time is
up. Two ways to use it:

- the **Timer** card in the pocket, first of the cards: "25 min", "Ready
  when you are", with **-** and **+** right after the length (five
  minutes less or more, from 5 to 120 minutes, for this run only) and
  **Start** under it; while it runs, the time left ("24:59", updated
  every second) with **Stop**, and **-** and **+** take or add five
  minutes (never below a minute left, never past two hours). Once it is
  over, only **Start again**. A click on the card anywhere else opens its
  panel in place: a ring that drains as the run goes, the time in big
  figures inside it with what it is doing ("Ready when you are", "Focus
  time left"), and **-**, **Start** or **Stop** and **+** under it;
- **Start a focus timer** (or **Stop the timer**) in the jelly's
  right-click menu, above Settings and Quit.

A start or a stop within 0.8 s of the last one is dropped: a double click
on the card's Start, which turns into Stop at once, starts the timer
without stopping it.

While it runs, the jelly stays calm (`Stance::Calm`: damped, fewer
reactions), unless you turn that off. When the time is up it plays its
joyful `Done`, and the card says so ("All done!", "25 min of focus, time
for a break") with a **Start again** button; for three minutes the card
asks for the pocket's free place, then it is back to waiting.

A timer never carries on after Wibble quits, and never starts by itself:
each launch starts waiting. The time the Mac sleeps (lid closed) counts
like any other: a 25-minute timer started at 10:00, the lid closed from
10:10 to 11:00, is over at the wake, with its `Done` (once) and its card
for three minutes from then.

While it runs its glance is a reading (the time left with a stopwatch,
"11:12", its words "Focus timer: about 12 min left"): you started it,
nothing is told over the jelly's head. When it ends, for the minutes the
card asks for its place, a check and the length, fresh news, told once:
the jelly says "That's a wrap! Time for a stretch?" (even with Urgent
only, you were waiting for it), or shows the pebble.

## What it uses

Nothing but a clock that counts the Mac's sleep (`CLOCK_MONOTONIC_RAW`,
which `std::time::Instant` is not on macOS): no thread, nothing read,
written or sent anywhere besides its settings.

## Settings

Settings › Services › Timer (only settings: the timer itself is used from
its card and its panel, whose "Settings" link leads here):

- **Offer a focus timer** (on by default), the page's main switch: the
  card, its panel and the menu item. Off, they go, and a running timer
  stops.
- **Usual length**: 15, 25 (the default), 45 or 60 minutes, what a timer
  starts with (one row, its options in a sheet). The card's - and +
  change it for one run.
- A link to its calm, which is a line of Settings › Wibble › Reactions
  and calm: **Wibble stays calm while it runs** (on by default), its
  bubble there "…" (`Bubble::Hush`).
- **Its card in the pocket**, a link to Pocket › Layout (the pocket's
  edit mode puts it there).

The main switch, the usual length and the calm switch are saved; the run
and a length changed on the card are not.

## Permission

None.
