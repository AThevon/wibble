# System

Module id `system` (`src/modules/system/`).

## What it shows

How your Mac is doing, in words and a few figures:

- **The processor**: how busy it is, from "Resting" (under 15 %) through
  "Humming along" and "Busy" to "Working hard" (75 % and up), with the
  percent of the whole Mac in use.
- **Memory**: how much is in use out of the whole ("9.8 GB of 16 GB"),
  counted the way Activity Monitor does (app memory, wired and
  compressed), and how tight macOS judges it: plenty of room, getting a
  bit full, or quite full.
- **Warmth**: cool, a little warm, hot or very hot, as macOS rates it.
- **Who is using the processor**: the three busiest of your apps over the
  last few seconds, by name ("Google Chrome (24%), Code (8%), Slack (3%)").
  An app's helpers count for the app (Chrome's renderers count as Chrome),
  and a tool counts for the app it was started from (a compiler run in
  Terminal counts as Terminal). A background process with no app around
  it shows under its own name. Each share is of the whole Mac, like the
  processor's figure, so they add up.

In the pocket, one card, **Your Mac**: the reading in words with the
processor's figure ("Busy, 62%", or the warmth when the Mac is warm:
"Hot, 30%"), a small chart of the processor's last two minutes under it
(once there are two readings; it glides on with each new one), and the
busiest app under that ("Google Chrome is the busiest"), with a chip
before its title. The card asks for the pocket's free place while the Mac
is hot, or once the processor has stayed above 80 % for two minutes.

A click on it opens its sheet over the pocket, 402 pt wide, the pulse of
the Mac, everything flat on the sheet, every colour from the theme:

- **The processor's pulse**: its figure big ("62 %") with its words beside
  it ("Busy"), "Processor · the last minute" in small capitals, then its
  last minute as a chart with a dotted line at half, which draws itself
  in as the sheet opens and moves on as each reading comes, its newest
  reading a dot that pops in.
- **Memory** ("11.2 of 16 GB") and, on a Mac with both kinds of cores
  (Apple silicon), the **cores** ("Perf. 74% · eff. 41%", the bar the fast
  cores'), as two flat bars side by side, springing to their fill one
  after the other; under them, side by side the same way, the **disk**
  ("39 MB/s · Busy", what the disks read and write together) and the
  **network** ("↓ 1.2 MB/s ↑ 105 KB/s"), each its last minute drawn small
  in place of a bar (the network's down over a line and up under it); a
  line of advice when the Mac is hot.
- **What keeps it busy**: each app's name, a bar against the busiest and
  its share.

A card placed big shows the former readings, as gauges and charts on
quiet pebbles.

While the panel shows it reads every second; closed, every five seconds as
always. A long panel scrolls inside the pocket, cut between two blocks.

When the Mac turns hot, the jelly gives a little nudge, at most once every
half hour. Nothing else: a busy processor is no reason to fuss.

Over the jelly's head, the processor's share with a chip: ambient
("Processor: 12% busy"), worth a look while the card asks for the free
place ("Your Mac is working hard, 92% busy, mostly Xcode", or "running
warm"). After ten minutes of hard work in a row, the jelly may say "Your
Mac has been sprinting for a while. A little break, maybe?", once a spell.

## What it reads

Every 5 seconds, on a thread of its own (the first sample about 5 seconds
after the switch is on), every second while its panel shows (the pace
changes at once when it opens):

- the processor's tick counters (`host_statistics`), compared with the
  sample before;
- the memory page counts (`host_statistics64`), the size of the memory
  (`hw.memsize`) and macOS's memory pressure level
  (`kern.memorystatus_vm_pressure_level`);
- the thermal state (`NSProcessInfo.thermalState`);
- each core's tick counters (`host_processor_info`), on a Mac with two
  kinds of core (`hw.nperflevels`, `hw.perflevel1.logicalcpu`: macOS
  numbers the efficiency cores first);
- while **Show what the disks read and write** is on: the bytes every
  disk read and wrote since the Mac started (the `Statistics` of each
  `IOBlockStorageDriver` in the IORegistry), compared with the sample
  before;
- while **Show what the network carries** is on: the byte counters of
  Wi-Fi and Ethernet (`getifaddrs`, as the `network` module reads them);
- while its panel shows: the battery's level (IOKit's power sources, as
  the `battery` module reads them), for a card placed big;
- while **Say who is using the processor** is on: the list of processes,
  the processor time each of yours used (`proc_pid_rusage`), and the path
  of its executable and of its parents (`proc_pidpath`, `proc_pidinfo`),
  to name the app and find its icon. macOS answers only for your own
  processes, so the system's (the window server, the kernel) are never
  named.

It never reads what an app shows or does, its windows, its files, where
its network goes or its arguments; it keeps the last two minutes of
figures in memory for its charts (forgotten when it is turned off),
writes nothing and sends nothing anywhere.

## Settings

Settings › Services › Your Mac:

- **Keep an eye on your Mac** (on by default), the page's main switch.
  Off, nothing is read, the card is gone from the pocket and the rest of the page
  goes.
- **Say who is using the processor** (on by default). Off, no process is
  looked at and the card shows no app.
- **Show what the disks read and write** (on by default). Off, the disks
  are not read and the panel has no Disk chart.
- **Show what the network carries** (on by default). Off, the counters are
  not read and the panel has no Network chart.

## Permission

None: these counters are open to every app.
