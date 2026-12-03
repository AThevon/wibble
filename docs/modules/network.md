# Network

Module id `network` (`src/modules/network/`).

## What it shows

Whether your Mac is online, and how fast data comes and goes:

- **Online**, with the speed under it ("↓ 1.2 MB/s ↑ 80 KB/s": the arrows, no words, so the line keeps its length), or
  "All quiet" when almost nothing moves (under 2 KB/s both ways);
- **Offline**, "Watching for it to come back": a gentle notice that asks
  for the pocket's free place until the connection is back.

Online, the card draws what came down over the last minute as a small
chart across it (once there are two readings, gliding on with each), and
wears a globe before its title.

A click on it opens its sheet over the pocket, 402 pt wide: what comes
down and goes up now, each big with its arrow (down in the accent, up in
amber) and its unit small, then the last minute of both as a mirrored
chart, down over a line and up under it, each against the most of both
on a log scale (so a trickle up still shows beside a flood down, the
larger always the larger), the line set where both halves fill the chart
(no empty band under a small upload), growing out of the line as the sheet opens and
gliding on by a step with each reading; "Online" and "The last minute"
under it. Offline, the sheet says since when.

The speeds are Wi-Fi and Ethernet together (`en0`, `en1`...), in powers of
1000 (1 MB/s is 1000 KB/s). VPN tunnels, bridges and AirDrop's link are
left out: they carry the same bytes again.

A change counts once it has held about 3 seconds, so a Wi-Fi hopping
between access points says nothing. When the connection drops, the jelly
gives a little start (`Surprised`); when it comes back after more than a
minute offline, it is delighted. Offline already at the first reading is
no surprise.

Over the jelly's head while the Mac is offline, waves and "offline"
("coupé" in French), worth a look ("Offline for now. I'm watching for it to
come back."). Back after more than a minute away, the jelly may say "And
we're back online!".

## What it reads

Every 2 seconds, on a thread of its own, while the switch is on:

- whether the internet can be reached, as macOS judges it from the routes
  it knows (`SCNetworkReachability` for the address 0.0.0.0). No packet is
  sent, no name is looked up, no server is asked;
- the byte counters of the Wi-Fi and Ethernet interfaces (`getifaddrs`),
  against the reading before.

It never reads the network's name (that needs Location), what is sent or
to whom; it keeps only the last minute of speeds, down and up (for the
card's chart and the sheet's, forgotten offline), writes nothing and
sends nothing.

## Settings

Settings › Services › Network (under Advanced, the last heading of the
Services page):

- **Keep an eye on the connection** (off by default), the page's main
  switch. Off, nothing is read and the card is gone.
- **React when the connection drops** (on by default): the start and the
  delight. Off, the card still says it.

## Permission

None.
