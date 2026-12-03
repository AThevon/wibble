# Reminders

Module id `reminders` (`src/modules/reminders/`).

## What it does

A card in the pocket shows the most pressing of your reminders:

- the ones still to do from an earlier day first ("Pay the tax, since
  yesterday", "..., still to do"), then the ones whose time today has
  passed ("Call Mum, was due 9:30 am");
- then today's, by time ("Call the bakery, due 4 pm"), then today's
  without a time ("Water the plants, today");
- under it, how many more are due today ("2 more today"), else how many
  are for later ("3 for later"); "Nothing due today" when nothing is.

**Done** on the card ticks the reminder off in Reminders, and the jelly is
pleased (`Done`) once Reminders saved it. If it could not be saved (a
shared list you may only read), the page says so and the reminder comes
back. Done ticks off the reminder its card showed, never the next one: a
press made on a card that showed another reminder is dropped, and so is a
second press within 0.8 s (the rest of a double click, which would land on
the next reminder's card).

A click on the card anywhere else opens it in place in the pocket: the
reminders due, a line each with its round check, its time and "late" when it
is, and how many are for later ("2 more for later, in Reminders"). A
press fills the check with a tick, then ticks the reminder off as Done on the card
does; the list follows. A card placed big lists them, to read only. The panel's "Settings" link opens its page in
Settings.

A reminder due within 15 minutes, or whose time came in the last 30
minutes, asks for the pocket's free place first (a `Notice`, urgency 2);
one later than that, or from an earlier day, asks for it after those
(urgency 1). When a reminder's time comes while Wibble watches, the jelly
gives you one nudge (`Nudge`); the ones already late at launch get none.

Over the jelly's head, the most pressing reminder with a tick in a
circle and its time (or how many are left today), in the card's words:
needed soon (`Soon`) when it comes due within 15 minutes or did in the
last 30 (fresh news then), worth a look (`Notice`) when later than that
or from an earlier day, ambient for the rest of today's. So a reminder
from this morning does not outrank a meeting in 3 minutes all afternoon.

## What it reads

The Reminders app's incomplete reminders through EventKit, from every
list, read on a thread of its own: when Reminders says something changed,
and every 3 minutes. The only thing written is a reminder marked done,
when you press Done. Nothing leaves the Mac.

## Settings

Settings › Services › Reminders:

- **Show what is due** (off by default), the page's main switch. Turning
  it on asks macOS for access right away.
- **Nudge me when one is due** (on by default).
- **Open Privacy & Security**, only while macOS refuses access.

## Permission

Full access to the reminders (`NSRemindersFullAccessUsageDescription`),
asked by macOS once, right when the switch is turned on. Refused, the
switch stays on, the card says it cannot see the reminders and the page
says how to allow them (System Settings › Privacy & Security › Reminders).

While it is on, its page says what macOS allows now (allowed, waiting
for your answer, not allowed with where to allow it, or not for this
copy) with **Open System Settings**, which opens Privacy & Security ›
Reminders (`modules::access`, shared by every helper that needs a
permission). The welcome asks for it on its own step, and turns the
helper on once macOS allows it.
