# Watches

Module id `watches` (`src/modules/watches/`).

## What it does

"Tell me when X happens." A watch is a rule you set from a fixed list of
conditions; Wibble checks it itself, in code, on what its other services
already read. The AI never checks a watch: a watch costs nothing and
sends nothing.

A watch tells **once** and ends (the default), or **every time**: it is
then armed again only once the condition went away, so a value that
hovers at its line tells once, not on every wobble.

| Watch | Reads | Tells when | Tells again (every time) once |
|---|---|---|---|
| A coding agent's quota fills up | Coding agents | one quota window of Claude Code or Codex (any of them, the 5-hour ones or the week's) comes to the share you chose (90 % by default, 50 to 100). Each account's windows are followed one by one: an account already full does not hide the one in use, and is not told again | that window is 2 points back under it, or started afresh |
| A quota starts afresh | Coding agents | a window seen at 20 % or more falls under 5 % | the next window got full |
| A coding agent goes quiet | Coding agents | the agent was replying, then said nothing for 1, 2, 5 or 10 minutes: its task is over, or it waits for you | it replied again |
| The battery runs low | Battery | on battery, at the level you chose or under (20 % by default) | it is 3 points above, or on the charger |
| The battery is charged | Battery | on the charger, at the level you chose or above (80 % by default; at 100 %, when macOS says it is full) | it is 3 points under, or unplugged |
| The disk is nearly full | Disk space | less room than you chose is free (10 GB by default, 1 to 500) | a tenth more than that is free again (1 GB at least) |
| The processor stays busy | System | it was above the share you chose (80 % by default) for the minutes you chose (5 by default) on end; a dip of less than 20 s does not start the count again | it was 10 points under for a minute |
| The Mac runs hot | System | it has been hot for 30 s | it has been cool for 2 minutes |
| The network is lost | Network | offline for 10 s | back online |
| The network is back | Network | online after a loss of 10 s or more, seen while Wibble ran | the next loss |
| A meeting is about to start | Agenda | a meeting starts within the minutes you chose (5 by default, 1 to 60); once per meeting, never once it began | the next meeting |
| The Focus ends | Focus | a Focus that was on has been off for 5 s | the next Focus |
| The call ends | Calls | a call that was under way is over | the next call |
| At a time of day | the clock | that time comes, today if still ahead, else tomorrow, with the few words you wrote | the same time each day |

The timer and the reminders tell when they are due by themselves: there
is no watch for them.

Two limits worth knowing:

- Claude Code reports a 5-hour window and weekly ones, not one per
  model: a watch on "the Fable quota" is a watch on Claude Code's quota.
- Wibble does not see a coding agent's task end; it sees its last reply,
  read again every minute. "Goes quiet" is told one to three minutes
  after the last reply, and a long tool run looks quiet too.

## From the chat

With the brain on, ask in your own words: "tell me when my Claude quota
reaches 98%", "préviens-moi quand la batterie est chargée à 80 %",
"remind me at 5 pm to call Paul". The AI only picks one rule of the list
above; Wibble then asks you, in its own words made from that rule
("Shall I watch for this: Claude Code quota at 98%?" Yes / No), and
nothing is set before your yes. After it, Wibble checks again that the
watch can be set and says what happened: set, set but so already (it
tells the next time), watched already, twelve already, or the service
it needs is off. When nothing of the list fits what you asked, it says
it cannot watch for that; it never says "I'll tell you" without a watch
set. From then on the AI has no part in it.

## When a watch fires

Wibble calls for your attention and says what happened in a speech
bubble, in its own voice (each kind its own way, "tu" or "vous" in
French): a start and a knock on the glass for a level reached (a quota,
a low battery, a full disk, a busy or hot Mac, the network lost), its
antenna ringing for a time or a meeting, a little cheer for good news
(the battery charged, the network back, a quota afresh, an agent done,
a Focus or a call over).

That bubble does **not** go by itself as the others do: it stays until
you click Wibble, or the one button of the bubble (**Got it**), which
is what tells it from a remark. That click only says "seen": the
pocket does not open that time. With VoiceOver the alert is announced,
Wibble's value reads it followed by "Press to say you saw it", and its
press action is that click.

- While you have not seen it, Wibble knocks once every two and a half
  minutes for half an hour (a setting), then the bubble just stays.
- Several watches firing together, or while one waits, make one bubble:
  the last one, "and 2 more, in the Watches card". One click sees them
  all.
- **Away, it waits.** A watch that fires while the session is locked,
  the display asleep, or the keyboard, mouse and trackpad still for
  five minutes (`WIBBLE_AWAY_MINUTES`, 0 for the lock and the sleep
  alone) plays nothing: the whole alert plays at your return. Once its
  bubble is out, a still keyboard no longer takes it back (you may be
  reading): only a locked session or a display asleep does, and it
  plays again when you are back. No permission is needed for this, and
  nothing of what you type is read. One small thread asks the window
  server those three things every three seconds, only while a watch is
  set or an alert waits.
- **Said late, it says so.** Five minutes after a watch fired, its
  bubble no longer says "it is": "The Claude Code quota is at 98%. That
  was at 1:55 pm.", "It was 5 pm: call Paul." A meeting is always said
  as it stands when you read it: "starts in 2 min", then "began at
  2 pm". A time of day that came due while the Mac slept is noted at
  its own time.
- It comes before anything else Wibble would tell: no remark, notice or
  pebble shows meanwhile, they wait their turn. An answer to what you
  ask still shows, the alert comes back after it. During a call it
  waits for the end of the call; a Focus does not hold it back, it
  only shortens the call to its one strong beat (the knock, the ring,
  the cheer). Hidden, Wibble comes back to show it. A watch that fires
  while the pocket or the Watches panel is open shows once it is shut.
- **It tells you even with "How it tells you" on Never**, on the first
  day and whatever "How often it speaks" says: you asked for this one.
  The settings say so in both places.

It is also written in the list under **Already told**, with its time,
until you clear it, and the card says what happened and asks for the
pocket's free place until it is seen (the click, or the panel opened).
The list keeps twenty lines: the oldest one seen goes first, so a watch
that keeps telling never pushes out one you have not seen.

## In the pocket

One card, **Watches**: how many are set, and the last one that fired.
Wibble's own choice of cards puts it last (with no watch it says
little, so it does not take a free place from the battery or the Mac);
once a watch fired it is urgent and comes forward. A click opens its
panel:

- Each watch is a sentence, its settings as pills: "Tell when: battery
  charged to [80%] [every time]", with what it reads now under it, or
  that it waits for its service ("Waiting: Disk space service off"), and
  a small cross that takes it away. A pill opens the sentence to change
  it, in place.
- Under them, a sentence to finish, "Tell me when…" with a blinking
  caret, and the conditions that can be watched now, a pill each: those
  whose service is on, and the time of day; a line names the services
  that would bring more.
- A condition chosen, its sentence in a dashed outline, its pills lit:
  a number between − and +, a choice (the tool, the quota window, how
  long) going to the next option on a click, **once** or **every time**.
  **Watch for it** sets it, **Back** leaves it. When the condition holds
  already, the panel says so: the watch then tells the next time, once
  it went away. For a time of day, − and + move it by 5 minutes, −1 h
  and +1 h by an hour, a line under it takes its message, and "every
  time" is every day at that time.
- **Already told**, and **Clear**.

Twelve watches at most; the same condition is not watched twice.

## What it reads

Nothing of its own, but whether you are there while it matters (above:
its one thread, three questions to the window server).
For its watches: while a watch reads a service, Wibble gathers what
its services hold every five seconds (every second while the panel
shows), from memory: no file, no question to macOS for that, and no
gathering at all while only clock watches are set, or none. A watch whose service
is off waits: it neither tells nor ends.

## Across launches

The watches and what they told are kept in `settings.json`, under
`watches`. A launch makes nothing up:

- nothing tells before its service read once;
- a level (a quota, the battery, the disk) that holds at the first
  reading, and was not told before, tells once: it came while Wibble was
  closed and is still so. One told before the quit stays told;
- an event (the network back, a call or a Focus over, an agent gone
  quiet, a quota started afresh) needs its first half seen again while
  Wibble runs: what happened while it was closed is not guessed;
- a time of day that passed up to an hour before the launch is told,
  late; more than an hour, it is only written under Already told as
  missed (a daily one goes on to the next day);
- a meeting that began is never told;
- what fired and was never seen is still news for a day: one alert at
  the launch for all of it (never a burst), then only in the list.

After the Mac slept, a spell that was being timed (the processor busy,
the Mac hot) starts again, and a time of day that came due meanwhile is
told at the wake, as past. A time of day follows the Mac's clock: after
a change of time zone it is that hour there.

A rule is read strictly wherever it comes from (the form, the chat, the
settings file): a kind that is not of the catalog, a parameter missing,
of another type or **out of its range** makes no watch, never one near
what was asked.

## Settings

Settings › Services › Watches:

- **Watch what you ask for** (on by default), the page's main switch.
  Off, nothing is checked and the card is gone; the watches are kept.
- **A small sign now and then until you have seen it** (on by default):
  off, the bubble stays without the knock every two and a half minutes.

## Permission

None.
