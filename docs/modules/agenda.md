# Agenda

Module id `agenda` (`src/modules/agenda/`).

## What it does

A card in the pocket tells your next event in words:

- "Design review in 12 min", with its time and calendar under it ("2:30 pm,
  Work"), when it starts within the hour; "Design review starts now" at
  its start;
- "Lunch with Camille, until 1 pm" while one is under way;
- "Free until 3 pm", with the event's name and calendar, when the next one
  is further away;
- "Nothing else today", with tomorrow's first event ("Tomorrow at 9 am:
  Standup"), today's all-day events ("All day: Holiday"), or "Free
  tomorrow too".

An event starting within 5 minutes asks for the pocket's free place (a
`Notice`). A few minutes before an event (5 by default), the jelly looks up
at you once (`Curious`). It does not go quiet during the meeting: the
Calls module does that when the microphone or the camera starts.

A click on the card opens it in place in the pocket, to read only: today
hour by hour from the first event not over (five hours at least, ten at
most), each event at its time with its calendar's name and colour (read
from Calendar), a line for now across the day and its events, today's all-day events in a line, then
tomorrow's first three. A card placed big lists the rest of today and
tomorrow instead, a row each with its time and calendar, five rows at
most, and under a day how many more are in Calendar ("2 more in
Calendar"). The panel's "Settings"
link opens its page in Settings.

All-day events never lead the card, they only show under it. Events you
declined and cancelled ones never show.

Over the jelly's head, the next event within the hour with a calendar
("12 min", its words "Design review in 12 min"), worth telling once, then
again when it cannot wait, in its last five minutes, and once more in its
last one; each meeting is its own thing to tell. Else, a reading: the end
of the event going on or the time free until the next one.

## What it reads

The Calendar app's events through EventKit, from every calendar it holds,
which includes the Google, Exchange and other accounts added in System
Settings › Internet Accounts. Only today's and tomorrow's, read on a thread
of its own: when the calendar says it changed, and every 3 minutes. Nothing
is written, nothing leaves the Mac.

## Settings

Settings › Services › Agenda:

- **Show my next event** (off by default), the page's main switch. Turning
  it on asks macOS for access right away. Off, nothing is read and what
  was read is forgotten.
- **Remind me before an event**: off, 5 min (the default) or 10 min, how
  long before an event the jelly looks up.
- **Open Privacy & Security**, only while macOS refuses access.

Choosing calendars is not offered yet: every calendar counts.

## Permission

Full access to the calendar's events (`NSCalendarsFullAccessUsageDescription`),
asked by macOS once, right when the switch is turned on. Refused or
restricted, the switch stays on, the card says it cannot see the calendar
and the page says how to allow it (System Settings › Privacy & Security ›
Calendars); Wibble sees the calendar within a few minutes of being
allowed. A build run from the source (`cargo run`) has no Info.plist to
explain the question, so it never asks and says so.

While it is on, its page says what macOS allows now (allowed, waiting
for your answer, not allowed with where to allow it, or not for this
copy) with **Open System Settings**, which opens Privacy & Security ›
Calendars (`modules::access`, shared by every helper that needs a
permission). The welcome asks for it on its own step, and turns the
helper on once macOS allows it.
