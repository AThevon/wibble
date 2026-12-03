# Battery

Module id `battery` (`src/modules/battery/`).

## What it shows

The battery, in words and a few figures:

- its **level** ("82%");
- what it is doing: **on battery**, with the time left when macOS has an
  estimate ("On battery, about 3 h 10 min left"), **charging**, with the time
  until full ("Charging, full in 40 min"), **plugged in and full**, or
  plugged in while macOS holds the charge to spare the battery ("Plugged
  in, the charge is taking a break");
- its **health**, what it holds when full compared with what it held new
  (as System Settings shows it), and its **charge cycles**, when the Mac
  gives them.

In the pocket, one card, **Battery**: the level, and what it is doing under
it. Under 20 % on battery it becomes a gentle notice ("A little hungry,
about 25 min left") and asks for the pocket's free place, a little more
under 10 %. Never a warning: a low battery is just a nudge to find a
charger. A click on the card opens its sheet over the pocket, 320 pt
wide: the battery drawn as full as it is (its charge springing in from
empty as the sheet opens, a sheen crossing it every seven seconds, a bolt
cut out of it while it charges; green, or the warm attention colour when
it is low), the level big with what it is doing beside it ("On battery,
about 3 h 10 min left"), then, when macOS gives them, two small tiles:
the maximum capacity and the charge cycles. A card placed big shows the
same readings as facts.

The jelly is delighted when you plug the charger in, and gives one little
nudge when the battery drops under 20 % on battery; not again until it
has been plugged in or back above 25 %.

On a Mac without a battery there is no card, and the Settings page says
so.

Over the jelly's head (ARCHITECTURE.md, Glances), the level with a
battery or, on the charger, a bolt: ambient while all is well ("Battery at
64%, about 3 h 10 min left"), worth a look under 20 % on battery ("Battery at
18%, about 50 min left. A charger, before I lose my bounce?" from a
jelly: each kind asks in its own words, `i18n::voices`), needed soon
under 10 %. When the
charge ends full, the jelly may say "Battery full! We’ll bounce off whenever you like."
(Remarks).

## What it reads

Every 5 seconds, on a thread of its own (every minute on a Mac without a
battery):

- the power sources macOS describes (`IOPSCopyPowerSourcesInfo`): the
  internal battery's level, whether it is on the charger, whether it
  charges, and macOS's own estimate of the time left;
- every 10 minutes, the battery's cycle count and capacities from the
  IORegistry (`AppleSmartBattery`: `CycleCount`, `DesignCapacity`,
  `NominalChargeCapacity`).

Nothing else: no app, no process, no location. Nothing is written or sent
anywhere.

## Settings

Settings › Services › Battery:

- **Show the battery** (on by default), the page's main switch. Off,
  nothing is read, the card is gone from the pocket and the rest of the page
  goes.
- **Wibble reacts to the charger** (on by default): the happy wiggle and
  the low-battery nudge. Off, the card stays and the jelly says nothing.
- Under them, the last reading in sentences: the level and what it is
  doing, then the health and the cycles.

## Permission

None: the battery's state is open to every app.
