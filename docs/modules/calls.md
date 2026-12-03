# Calls

Module id `calls` (`src/modules/calls/`).

## What it reacts to

While you are in a call or share your screen in one, Wibble gets out of
sight. When any app uses a microphone or a camera for 5 seconds (a video
call, a screen share with sound, a voice memo), the jelly leaves at the
nearest edge, as when you hide it (the `Out` stance; docs/creature.md,
"Hiding"), and its pocket, its bubble and what it shows over its head
close with it. Fifteen seconds after both are off again, it comes back.
Nothing here depends on a setting of macOS: it is the wibble itself that
goes, so no recording or shared screen can show it.

- It waits for Settings, the welcome or the pocket to be closed before
  it goes: a page you are reading is never shut under your eyes, nor a
  question you are typing or dictating to it (dictation turns the
  microphone on).
- Call it back during the call (a click on its peek, "Show" in the menu
  bar, the pocket's shortcut) and it stays for the rest of that call,
  quiet. Hidden by you before the call, it is left where you put it.
- With **Out of sight meanwhile** off, it stays in sight in its quiet
  mode (the `Quiet` stance): it sits still with a nub over its mouth
  (`quiet_call_loop`), makes no mess, takes out no toy, and only the
  most important reactions get through. That is the setting for filming
  it while you talk.

Either way it says nothing during the call, and the modules are told a
call is on (`Host::in_call`): the clipboard card shows nothing in clear
meanwhile (docs/modules/clipboard.md).

If the Mac can no longer tell (5 failed readings in a row, about 20
seconds) while a call is under way, the call ends for the jelly: it never stays
away on a call nobody can see.

## What it reads

Every 4 seconds it asks macOS (Core Audio and Core Media I/O) whether a
microphone or a camera is running, for any app. On macOS 14.2 and later it
asks per app whether it records, so music playing through a headset does
not count; before that, it asks whether the default input device runs.

It never opens a microphone or a camera itself, never hears or sees
anything, and does not know who you are talking to.

## Settings

Settings › Wibble › Reactions and calm › Calls:

- **Quiet during calls** (on by default), the page's main switch. Turning
  it off during a call ends the quiet mode at once; nothing is read while
  it is off. Its bubble on that page is "…" (`Bubble::Hush`).
- **Out of sight meanwhile** (on by default, for settings saved before
  it existed too): it leaves at the nearest edge during the call and
  comes back after; off, it stays in sight, still and silent. Changed
  during a call, it applies at once. Saved as `leave`.
- During a call, a line says since when and what is in use ("In a call
  since 14:05: the microphone is used by zoom.us."), so a jelly that went
  away is never a mystery.
- Under it, **Not a call: ignore** *the app*, for an app that keeps the
  microphone open all day (a noise filter, a voice chat left open, an
  always-on dictation): its microphone no longer counts. **Count every app
  again** forgets them all.

## Limits

- A screen share or a recording that uses no microphone and no camera
  (a silent QuickTime screen recording, a share in a chat app without a
  call) is not noticed: macOS tells no app, without a permission, that
  the screen is being watched. The wibble stays in sight then, which is
  also what lets you film it; "Hidden from screenshots and screen
  sharing" (Settings › Privacy) is the switch for that case.

- Dictation and very short recordings (under 5 seconds) are ignored on
  purpose.
- Before macOS 14.2 Wibble cannot tell which app records, so nothing can be
  ignored; turn the switch off instead.
- A camera cannot be ignored: macOS does not say which app uses it.

## Permission

None: asking whether a device runs needs no permission.
