# Focus

Module id `focus` (`src/modules/focus/`).

## What it reacts to

While a macOS Focus is on (Do Not Disturb, Work, Sleep…), the jelly keeps
calm (the `Calm` stance, `focus_loop`): it sits with half-closed eyes,
breathes slowly, takes out no toy and lets only the important reactions
through. When the Focus goes off, it is itself again.

## Stay calm, by hand

**Stay calm** in the jelly's right-click menu puts it in the same calm
until you turn it off there, whatever macOS's Focus does, followed or
not. It is kept across launches. It is an action, so it is in the menu,
with the others, not on a page of Settings.

## How Wibble knows

macOS gives apps no public way to read the Focus, so Wibble looks in two
places, every 10 seconds, on a thread of its own:

1. **A file you control**: `~/Library/Application Support/Wibble/focus`
   (in `WIBBLE_SUPPORT_DIR` when it is set). When it says `on`, the jelly
   is in focus; `off` (or an empty file) ends what the file started, and
   leaves the second place to say whether a Focus is still on.
2. **The database macOS keeps**, `~/Library/DoNotDisturb/DB/Assertions.json`,
   which only apps with **Full Disk Access** may read (System Settings ›
   Privacy & Security › Full Disk Access › add Wibble). It shows a Focus you
   turn on by hand or from Control Center; a Focus that starts on a
   schedule is not always in it. Without Full Disk Access, macOS refuses
   the read: Wibble then tries again only every 10 minutes, so giving the
   access later works without a restart.

A Focus is on when either place says so. When Wibble can see neither, the
Settings page says so under the switch.

### With Shortcuts automations

Where Shortcuts has automations (its **Automation** tab), two of them keep
the file current, for every kind of Focus, scheduled ones included:

1. **When** a Focus (or each one you use) **turns on** › **Run Shell
   Script**: `echo on > "$HOME/Library/Application Support/Wibble/focus"`;
2. **When** it **turns off** › **Run Shell Script**:
   `echo off > "$HOME/Library/Application Support/Wibble/focus"`.

Set them to run without asking. Anything else that can write the file works
the same (a script, a launcher). If Wibble stays calm after a Focus ended,
check the file (delete it, or write `off`), then the Focus in Control
Center.

## What it reads

Only those two places: whether a Focus is on, never which one, nor your
schedule, nor who may reach you. Wibble never writes the file itself.

## Settings

Settings › Wibble › Reactions and calm › Focus:

- **Keep calm while a Focus is on** (on by default). Off, nothing is
  read, and a calm under way ends (unless Focus mode is on). It is not
  the page's main switch: Focus mode by hand works without it, so the
  section has none. Its bubble on that page is "…" (`Bubble::Hush`).
- Under it, while it is on, what Wibble sees of the Focus.

Settings › Privacy › Permissions › Full Disk Access says whether Wibble
reads the Focus's database, with a link to this line.

## Permission

Full Disk Access, only if you want Wibble to read the database macOS
keeps. Wibble never asks for it with a prompt: you grant it in System
Settings, or use the Shortcuts automations instead.
While Wibble sees neither place, **Open System Settings** under that line
opens Privacy & Security › Full Disk Access.
