# Disk space

Module id `disk` (`src/modules/disk/`).

## What it shows

How much room is left on your startup disk, in words first: **Plenty of
room**, **Getting full** or **Almost full**, with the figures under them
("212 GB free of 494 GB"). Sizes are counted as the Finder counts them
(1 GB is 1000 MB), and "free" is what the Finder calls available: it
includes what macOS would clear by itself to make room (caches, local
snapshots), so it is a little more than `df` says.

- **Almost full**: under the line you chose (10 % free by default);
- **Getting full**: under twice that line, at most 10 points more (under
  20 % for the default line, under 10 % for 5 %, under 30 % for 20 %);
- **Plenty of room**: above.

In the pocket, one card, **Disk space**, once the first reading is in.
While the disk is almost full the card is a gentle notice and asks for
the pocket's free place.

A click on it opens its sheet over the pocket, 402 pt wide: how much
room there is in words, big ("Plenty of room"), the figures under it
("212 GB free of 494 GB"), then a thick bar of what is used, springing to
its fill as the sheet opens, with a mark where it starts filling up
(amber) and one where it is almost full (red), both from the line chosen
in Settings; "Used 282 GB" under its start, the two lines' names under
its end.

When the free space drops under the line, the jelly gives one little
nudge. Not again until there is clearly more room (2 points above the
line), so a disk hovering at the line is not nagged about. Choosing
another line never nudges: the card says it at once.

Over the jelly's head, the free space with a drive: a reading ("200 GB
free of 494 GB"), worth telling once when almost full ("Your disk is
nearly full: 4 GB left. A little tidy-up, and we're off again?" from a
jelly: each kind asks in its own words, `i18n::voices`), and once more
under half the line (5% free for a line at 10%). A gigabyte more or less
in between tells nothing.

## What it reads

A first reading about 2 seconds after the switch is on, then one every
3 minutes, on a thread of its own: the startup
volume's available capacity for important use and its total capacity
(`NSURL` resource values), or `statfs` when Foundation does not answer.
Nothing else is looked at: no file, no folder, no other disk. Nothing is
written or sent anywhere.

## Settings

Settings › Services › Disk space (under Advanced, the last heading of the
Services page):

- **Keep an eye on the free space** (off by default), the page's main
  switch. Off, nothing is read and the card is gone.
- **Warn me below**: 5 %, 10 % (the default) or 20 % free.

## Permission

None: any app may ask how full a disk is.
