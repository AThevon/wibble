# Hold this

Module id `shelf` (`src/modules/shelf/`).

## What it does

Drop files on your wibble: it catches them and holds them in its arms,
with their number, until you take them back to wherever they go. A place
to put things down while you look for where they belong: in another
Space, in a window that is not open yet, over a full screen app.

**Giving.** Drag one file or many from the Finder (or a folder, which
stays one thing and is never opened), an attachment from Mail, a photo
from Photos, a picture from a web page, a link, or some selected text, and
let go on the wibble. It gets ready as the drag comes over it and catches
what you drop, each kind its own way (a jelly through the window of its
belly, a tiggy in its jaws, a melow under its arm, a sprig between its
leaves, a caillou in its mitten: docs/animations.md, "Carrying"), one
sheet after the other, the number counting up. Up to
three sheets are drawn, the first one showing what it is (a small picture
of a picture, a folder, a link, text) and a small paper pebble says how
many it holds ("99+" past 99); there is no limit to how many. Dropping
again adds to the lot. The same file dropped twice is held once (it only
looks at you); two files of the same name from two folders both stay.

**Taking back.** Press on what it holds (the pointer is an open hand
there) and drag: the whole lot comes out as files, to the Finder, Mail, a
chat, an upload field, a terminal. What takes the press is the sheets as
they are drawn, never more than two fifths of its body's width: a press
anywhere else on it still picks the wibble up, also when it holds them on
its belly or under its chin. With Command held, a drag from anywhere on
it takes the files (handy when it is small). By default a file dragged
out is only ever offered as a **copy**: your original never moves, to a
folder of the same disk or to the Dock's Trash either, whatever key is
held. Dropped where something takes them, it lets go of what that drag
carried; a drag you cancel (Esc, nowhere to drop) slides back to it and
it keeps everything. Hold Option as you drop and it keeps them too, to
give them again.

**The stall.** A click on what it holds opens the pocket on its card, **In
its arms** (a second click closes it, as a click on the wibble does): a
tile per thing, its small picture (every picture it holds gets one, made
one at a time) or a drawing of its kind (a document a white page), its
name and where it comes from, the tiles falling into place as it opens. A click on a tile shows it in the Finder; under the pointer, **Copy**
(that file alone, then Cmd+V where it goes: how one file of a lot is
given) and **Let go** show in its corner. Under them, **Show in the
Finder**, **Copy the files** (the same as a drag, from the keyboard) and
**Let everything go**. The right-click menu has the same three for the
whole lot, and **Take back what it let go**, which brings back everything
it let go or gave in the last day (things let go one by one all come
back), also after a restart.

**What it keeps.** A reference, not a copy: for a file or a folder it
remembers where it is, and follows it when you rename or move it. A file
you put in the Trash or deleted (or whose disk is gone, or a link whose
file is gone) is said **Missing** in the list, leaves the count and is
not dragged out; put back, it is held again; no error, no dialog. What has no
file of its own is kept as one in Wibble's folder: a promised file as it
is, a picture as `Image.png`, a link as a `.webloc`, text as a `.txt`
named by its first words. Those go to the Trash, never deleted, once they
can no longer come back (a day after it let them go or gave them: a
destination may only have noted where the file was, as Preview or a
terminal do). A promised file is waited for ten minutes (a film coming
down from iCloud); given up, or failed by its source, it says so, and a
file that comes after all is held all the same.

It holds them after a restart, lets nothing go on its own unless you ask
it to, and after a day with its arms full says so once.

VoiceOver reads how many it holds after its name; its menu (VO-Shift-M)
has every action. With Reduce Motion nothing flies or drifts: what it
holds fades in, with its number, and it only looks glad.

## What it uses

- macOS's drag and drop on the creature's own window, and only while this
  is on: off, the window takes no drag at all. Before a drop only the
  drag's change count and types are looked at, never what it carries.
- Bookmarks (no security scope), resolved without a dialog and without
  mounting a disk, when the list opens, when Wibble starts and after a
  drag out.
- `shelf.json` in the support folder (the list: for each thing its kind,
  name, last path, bookmark, whether the file is Wibble's own, when it was
  given; and what can still come back) and `shelf/<id>/` beside it (the
  file itself when it only exists here, and a small picture of each
  picture it holds, for the stall and its arms). At launch
  the folders no list names are removed, a file found in one going to the
  Trash. A `shelf.json` that does not read is put aside as
  `shelf.unreadable.json` and nothing is removed. Nothing outside these
  is ever written, moved or removed.
- No network, no permission, no thread but a short one for that small
  picture, one at a time.

## Privacy

The files stay on this Mac. The AI (the brain) reads every helper's card,
glance and menu: this card says how many it holds, never a name nor a
path, and a test holds it so. After a restart no original is opened:
only its bookmark is asked where it is.

## Settings

Settings › Services › Hold this:

- **Hold what I drop on it** (on by default), the page's main switch.
  Off, drops are not taken; what it held stays in its right-click menu.
- **Take text and links too** (on).
- **Keep them after a restart** (on). Off, it lets everything go when
  Wibble quits.
- **Lets go on its own**: Never (the default), After a day, After a week.
- **Keep them after giving them** (off).
- **Move files as the Finder does** (off): on, dropping a file in a
  folder of the same disk moves it there. Never to the Trash by a drag.

Settings › Privacy › Outgoing says where what it holds goes: nowhere.

## Permission

None.

## Not yet

A pose of its own while it holds (a caillou's two mittens round the
pile, a tiggy's paw on it) and its number with what it holds: they need
new clips and a lasting layer in the motion (docs/animations.md,
"Carrying"). Also later: one sheet taken alone from
a fan over its head, Quick Look and a drag from a line of the list, a
drop on the half of it that is over the next display, giving while it
hides, giving from the keyboard (VoiceOver can take back, not give), and
a big drop's bookmarks made off the main thread (a thousand files from a
slow or sleeping network disk hold the app while they are noted).
