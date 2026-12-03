# Sticky note

Module id `note` (`src/modules/note/`).

## What it does

One short note, a few words you want to keep in sight: "Call the
plumber", "Tea at four", a shopping list. The **Sticky note** card in the
pocket shows its first line as the reading (cut between words with an
ellipsis when long) and the lines after it under it, a dot between them,
an ellipsis when there is more still (the whole note is kept).

A click on the card (or Space or Return) opens the note over the
pocket as a sticky note: the card grows into a note of the habitat's
spark colour, a little turned, and the keyboard is in it at once. Return
starts a new line; Cmd and Return, Esc or a click elsewhere keep what you
wrote. A ring at the bottom fills with the characters used (280 at most,
the count beside it), and **Clear** empties the note and keeps it so.
Its page in Settings has its switch.

With nothing written, the card says "Nothing noted yet" and "Click to
write one".

The jelly does not react to it: a note is yours, not a reason to fuss.

## What it uses

Nothing: the note is kept in Wibble's settings file on this Mac
(`settings.json`, under `note`), so it is still there after a restart. It
is never sent anywhere.

## Settings

Settings › Services › Sticky note:

- **Keep a sticky note** (on by default), the page's main switch: the card
  and its panel. Off, they go; the note is kept for when it is back on.

The note itself is written in its panel, not in Settings: trimmed, at most
280 letters, its lines kept.

## Permission

None.
