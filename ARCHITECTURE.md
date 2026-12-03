# Architecture

Wibble is one Rust crate, `wibble`. Everything lives in the library
(`src/lib.rs`); `src/main.rs` only calls `wibble::app::run()`. The examples
and the integration tests use the library the same way, with
`use wibble::...`.

## 1. Layers

```
src/lib.rs
  app        the running app: tick, windows, modules, menus (AppKit)
  behavior   the creature's behaviour (pure)
  creature   shared contracts: kinds, asset, scene, frame, reactions, footprint, temperament, physics
  daytime    local hour and minute, a clock that counts sleep (libc)
  env        WIBBLE_* variables
  i18n       EN and FR strings
  install    where the app runs from, the move to Applications (pure, std, libc)
  log        the local log, the panic hook, what a crash leaves (std, libc)
  module     the module contract (plain types and traits)
  modules    the modules (may use AppKit and watcher threads)
  motion     the animation engine (pure)
  paths      support folder, bundle id
  prefs      settings.json
  render     the Metal renderer
  report     "Report a problem": the report's text (pure)
  safe_boot  WIBBLE_SAFE_BOOT
  ui         AppKit views and windows
```

Who may use whom:

```
app      -> everything
modules  -> module, i18n, prefs (through Host only), creature::kind, behavior::PointerPlay, behavior::Liveliness,
            render::Quality, ui::creature_menu::Glyph, ui::design::Icon (as
            module::Icon), ui::open (to hand a file to macOS), daytime, env, install, log,
            paths, safe_boot
ui       -> module (types), i18n, behavior (types), creature, motion, render, daytime, paths
module   -> i18n, behavior::PointerPlay, behavior::Liveliness, render::Quality, ui::creature_menu::Glyph,
            ui::design::Icon, serde, serde_json
behavior -> creature
motion   -> creature
render   -> creature
creature -> std, glam, gltf, serde, env
report   -> log
log      -> std, libc, paths
```

Every layer but `creature` may print a warning through `log::warning!`
(section 10): it goes to stderr as before, and to the log once the app
started it.

`ui` never imports `app` or `modules`: views get closures and data, never
the core. Pure logic (behaviour, prefs, stances, the detail view's flow,
touch tracking, cadence, strings, display geometry) has no AppKit types in
its signatures and is unit tested.

## 2. The tick

The app is an accessory app (no Dock icon, no menu bar of its own, only
its icon in the menu bar: section 5, "The menu bar icon"). The
core (`src/app/core.rs`) lives in a thread-local on the main thread; the
display's frames or an `NSTimer` (`src/app/ticker.rs`) call `Core::tick`
(`src/app/tick.rs`). AppKit callbacks never
touch the core: they post a `Signal` (`src/app/signals.rs`) that the next
tick handles, so a callback that fires while the tick runs never finds the
core borrowed.

One tick, in order:

1. Find the room: the displays, the one the creature's body is on, its
   visible frame as a `behavior::World`, and which of its sides lead on to
   another display (`Openings`). When that display's floor differs from the
   one the creature stood on, the ground shifts by the difference.
2. Handle the signals: touches (a tap opens the pocket, or closes the pocket or
   the detail view when one is open; lift, carry, drop, rub, wipe and tap
   the suds go to the behaviour, a lift closing the pocket; a tap on what
   it holds opens the pocket on the card of the module that holds it), a
   drag over its body, a drop on it and what it holds dragged out
   (`Signal::Drag`, `src/app/carry.rs`), toys from the
   Play submenu, module inputs, opening and closing the detail view (which
   puts the cards back in the pocket), Esc (a card's panel first, then the pocket), focus loss
   (the pocket and the detail view hide when neither they nor the menu have
   the keyboard), quit.
3. Gather a survey of every module if one asked for it last tick, then
   poll every module, each through its own `Host`; ask the conversation
   again where a module said it changed, and do what the modules asked:
   another module's control used, an answer said, the Talk place opened
   (`src/app/talk.rs`); the body's window is told whether drops are
   taken and what the creature holds.
4. Apply the setup the `creature` module set, if any (`src/app/setup.rs`).
5. Express: the modules' gestures become reactions; the stances are
   merged (`src/app/stances.rs`) and their changes pushed as mode
   reactions; away on or off is told to the behaviour. The modules whose
   glance changed are asked for it again.
6. Animate: run the behaviour over the time elapsed since the last tick, in
   steps of at most 0.1 s (one second at most is caught up), then build
   the scene, run the motion engine, and show the body window, the spill
   window over the next display when the creature crosses one, the free
   toy and the suds pile, with the pebble of the glance being told, if
   any, over its head; then the speech bubble (an alert a module holds,
   a remark, what a module notices in its words) and VoiceOver's words. The pointer is held while
   the jelly has caught it.
7. Redraw the creature menu, the menu bar icon's menu, the Settings page
   and the pocket where a module said they changed (the page waits while a text box is being edited:
   only while it is typed in, since any other control used on the page ends
   that edit first, the box saving, so that what was chosen shows at once,
   and a page of the window that goes lets the keyboard go rather than hand
   it to a text box of the page shown;
   the page and the pocket are drawn anew when they open).
8. Let the detail view and the pocket follow the pointer, then pick the next
   interval.

The cadence (`src/app/cadence.rs`, pure) picks how the next ticks come:

| The creature | Ticks a second | Called by |
|---|---|---|
| moves and is seen: carried, thrown, falling, walking, rolling, hanging, playing, a reaction or an antic, petted, a toy that rolls, comes or goes (not one lying there: a dish waiting, a suds pile drying), hiding or coming back, and 1.5 s after (a landing settles) | 60: the display's rate divided by the smallest whole number that brings it to 75 or under (60 on a 60 or a 120 Hz display, 50 on a 50 Hz one, 72 on a 144 Hz one) | the display's frames |
| is awake at rest and seen: it breathes, looks around, dances to music; the pointer within 2 m, the detail view, the pocket or the menu open | 30: half of the above (every other picture of it), unless that falls under 24 | the display's frames |
| is busy with none of its windows seen | 30 | the timer |
| only breathes in its sleep, seen | 4 | the timer |
| cannot be seen | 2 | the timer |

Sparing the Mac (the Saver quality, chosen or taken in Low Power Mode,
or a Mac whose thermal state is serious or critical) keeps the first row
at the pace of the second: motion at 30, drawn on every tick in the
user's hand (carried, thrown, falling, petted) and on every other one,
15 a second, when it moves on its own, as it breathes. On battery alone nothing
changes: 60 lasts the seconds it moves, and Saver and Low Power Mode are
the user's two levers. A rate is always a whole division of the
display's: a picture stays for the same number of refreshes each time,
since an uneven pace (60 pictures on a 50 Hz display) judders, which
reads worse than a lower even one.

On the display's frames, a `CADisplayLink` of the creature's screen
(`src/ui/frame_link.rs`; the screen's link, since a view's stops while
its window is covered and the tick runs the whole app) calls the tick in
step with the refresh, and the tick runs the behaviour and the animator
for the time between the moments two frames show (`cadence::elapsed`),
exactly one period a picture however early or late the call came. An
`NSTimer` at 1/60 s would drift against the refresh and show a picture
twice now and then. The link is made anew when the creature changes
display or the display changes rate (the displays are asked again each
second), and drives from its first frame: the timer keeps the rate until
then. While it drives, a slow timer watches it, and a link that gives no
frame for a second is let go for the timer at the same rate; another is
tried on that display 5 s later, then twice as long after each failure
in a row, up to 5 minutes (a display that slept gets its frames back).
The link's decisions are `Links` in `src/app/ticker.rs`, tested apart
from the link.
When the body spills onto a neighbour display of another rate, the part
there can beat for the time the crossing lasts. Since the behaviour runs
over the real time elapsed, in steps of 0.1 s at most, and is written to
move the same at any rate (a throw bounces and lands at the moment it
touches, `src/behavior/tests/any_rate.rs`), a slow tick never slows its
naps, timers or reactions, and a fast one never changes a throw.

A window sits on whole points, and a walk goes half a point a tick at
60: while the creature is drawn on every tick, its picture is shifted in
its window by the fraction the window dropped, to the pixel
(`CreatureWindow::place`), so it glides a pixel a tick instead of
stepping a point every other tick.

Low Power Mode and the thermal state come from `src/ui/power.rs`
(`NSProcessInfo`, kept fresh by its two notices).

## 3. Modules

A module (`src/module/mod.rs`) reads its own settings, takes readings,
expresses itself through the creature, and describes its settings and menu
items as plain data. The core draws that data and routes what the user did
back as an `Input`.

```rust
pub trait Module {
    fn id(&self) -> &'static str;
    fn strings(&self) -> &'static Strings;
    fn name(&self, tr: &Tr) -> String;
    fn start(&mut self, host: &mut dyn Host);
    fn poll(&mut self, host: &mut dyn Host, now: Instant);
    fn input(&mut self, input: Input, host: &mut dyn Host);
    fn settings(&self, _tr: &Tr) -> Vec<Section> { Vec::new() }
    fn menu(&self, _tr: &Tr) -> Vec<MenuItem> { Vec::new() }
    fn cards(&self, _tr: &Tr) -> Vec<Card> { Vec::new() }
    fn catalogue(&self, _tr: &Tr) -> Vec<CardInfo> { Vec::new() }
    fn panel(&self, _tr: &Tr) -> Option<Panel> { None }
    fn glance(&self, _tr: &Tr) -> Option<Glance> { None }
    fn conversation(&self, _tr: &Tr) -> Option<Conversation> { None }
    fn readings(&self) -> Vec<watch::Reading> { Vec::new() }
    // For the module that takes what is dropped on the creature.
    fn catcher(&self) -> Option<Catcher> { None }
    fn caught(&mut self, _dropped: Dropped, _host: &mut dyn Host) {}
    fn gave(&mut self, _given: Given, _host: &mut dyn Host) {}
    fn carry_tapped(&mut self, _host: &mut dyn Host) {}
    fn quit(&mut self, _host: &mut dyn Host) {}
}

pub trait Host {
    fn prefs(&mut self) -> ModulePrefs<'_>;
    fn tr(&self) -> &Tr;
    fn gesture(&mut self, gesture: Gesture);
    fn stance(&mut self, stance: Option<Stance>);
    fn changed(&mut self, part: Part);
    fn problem(&mut self, text: Option<String>);
    fn setup(&mut self, setup: &Setup);
    fn remark(&mut self, remark: Remark);
    fn alert(&mut self, alert: Option<Alert>);   // held until seen, see "Alerts"
    // For the module the user talks to (default: nothing).
    fn survey(&self) -> Option<&Survey>;
    fn want_survey(&mut self);
    fn act(&mut self, module: &'static str, input: Input);
    fn answer(&mut self, text: &str);
    fn open_talk(&mut self);
    // For the module that takes the drops (default: nothing).
    fn carry(&mut self, carry: Option<Carry>);
}
```

The registry is `src/modules/mod.rs`: `modules::all()` lists `creature`
first (its setup applies before the others start), then the others in
alphabetical order. Each module has its folder under `src/modules/<id>/`
and its page in `docs/modules/`. `src/modules/sensing/` holds what the
watching modules share: a sampler thread that sleeps between readings, a
watcher that runs only while its switch is on, commands with a time limit,
a debounce, and the on/off switch section.

**Gestures and stances.** A gesture (`Curious`, `Surprised`, `Delighted`,
`Sleepy`, `Wake`, `Nudge`, `Done`) is a one-shot expression; the creature's
reaction queue decides if and when it plays. Nothing sad is offered to
modules. A stance (`Away`, `Quiet`, `Out`, `Calm`, `Dance { bpm }`) is a
lasting state a module holds until it sets `None`. The core shows the
union of every module's stance: quiet if any is Quiet or Out, out of
sight too if any is Out (section 5, "Hiding"), calm if any is Calm, the
tempo of the Dance set last, away if any is Away. No module can end what
another holds. When away starts the core plays `Sleepy`, when it ends
`Wake`. `Host::in_call` tells any module that one of them holds Quiet or
Out (as of the last tick), so it shows nothing private in clear while
others may be looking at the screen.

**Settings.** `settings.json` (`src/prefs.rs`) holds one object per module
id. A module keeps its settings in its own `#[serde(default)]` struct with
a hand-written `Default`, reads it in `start` with `host.prefs().read()`
and writes it right after an input changed it, then calls
`host.changed(Part::Settings)` (and `Part::Menu` when a menu item shows
it). Toggles carry the new value (`Value::Set(bool)`), never "flip", so a
repeated delivery changes nothing. Keys the app does not know are kept as
they are; every write reads the file again first and swaps it in whole.

**Off by default.** `modules::OFF_BY_DEFAULT` lists the modules shipped
off whatever their own `Default` says (empty today). One line there, and
a module with nothing saved reads its defaults with `on` off
(`Prefs::shipping_off`, set by the core), the welcome's pocket step neither
turn it on nor ask its permission, and the first pocket leaves its card
out. Nothing is removed (its tile, page and switch stay)
and what a user saved for it wins. Only a module whose settings have an
`on` switch can be listed (`modules::SWITCHED`, checked by a test).

**Cards.** A module may offer cards for the pocket (`Module::cards`), asked
again after `changed(Part::Cards)`: a title, a reading, an optional
detail, a `Tone` (`Calm`, `Notice`, `Active`: nothing sad, nothing
alarming), an `urgency` (0 for an ordinary card) and up to three actions
(`CardAction`: a press, or a switch that is then the whole card and its
only action, routed back as an `Input` like a menu item). An action may
show an `Icon` alone (`CardAction::icon`, its title then spoken and in its
tooltip: the timer's `-` and `+`), and may be dimmed for now
(`CardAction::enabled`, sending nothing). A module that has cards lists
them in its catalogue too (`Module::catalogue`: each card's key, title, a
line about it and the size it is added with, from its strings alone, on
or off), for the list a page offers to add to the pocket. The core picks
what the pocket shows and where (`src/app/pocket.rs`, pure, by the model
of section 5).

A card's `art` (`module::Art`, nothing by default) makes it known before a
word is read: an icon of its own over its module's (`Art::icon`: Codex's
braces beside Claude Code's prompt, a battery as full as it is) and a
`Gauge` of its figure, drawn by `src/ui/pocket/gauge.rs` in the card's
colour: `Ring { fill, label }` (the timer's time gone, a quota used, "5 h"
or "week" inside it) and `Battery { level, charging }` beside the reading,
`Bar { fill }` (the disk), `Spark(values)` (the processor's last minutes)
and `Span { from, to }` (the next meeting on the hours ahead) across the
card under it. A module whose panel is open in the pocket can tell
(`Host::panel_open`, false by default) and read more often while it is.
A module can also tell which page of Settings is on view
(`Host::page_shown`, `None` by default and while the detail view is
closed), to look something up again when its page opens: the brain reads
the Claude plan again then.

**Panels.** What a module's cards open into, in place in the pocket
(`Module::panel`, asked again with the cards after `changed(Part::Cards)`;
the core asks only the modules whose cards show). The big window is for
settings; a panel is for using the thing. A `Panel` is a title (the
module's name, in its header) and `Block`s, top down; its `per_card`
gives some of its cards a sheet of their own (one account's, under that
account's name), opened from those cards in its place:

- `Editor { key, label, hint, value, lines }`: a text written in a box
  `lines` tall (it grows into the room the panel has to spare); Return
  adds a line, leaving it, Esc, the way back or Cmd and Return save it as
  `Value::Text`, and "Saved" shows under it. It takes the keyboard when
  the panel opens.
- `Rows(Vec<Row>)`: a list, each `Row` a title, an optional detail and up
  to two small buttons at its end (`CardAction`s: "Done", "Copy").
- `Figure { figure, words, less, more, main }`: a big figure ("25:00",
  `words` read by VoiceOver) with `less` and `more` beside it and a main
  button under it.
- `Buttons(Vec<CardAction>)`: a row of small buttons (a few quick choices),
  on more lines when they do not fit.
- `Say(String)`: a line of its own; `Empty(String)`: a quiet line while
  there is nothing yet.
- `Graph(Graph)`: a reading over time on a quiet pebble, its name, its
  words then its figure, and a small area chart of its last readings (a
  second series as a line over it), which draws itself in as the panel
  opens and glides on by a step as each new reading comes
  (`src/ui/pocket/monitor.rs`).
- `Meters(Vec<Meter>)`: readings as gauges, two to a line, a smooth bar
  or a few pips (the heat), filling one after the other as it opens.
- `Shares(Vec<Share>)`: who takes what, a line each: the app's icon (from
  its bundle, else its initial), its name, a bar against the largest and
  its figure.
- `Cup(Cup)`: the keep awake's cup in a ring (`src/ui/pocket/cup.rs`): the
  ring the share of the length left, the cup steaming while it holds,
  the time left under it; the whole is its switch (`Value::Set` on the
  `toggle`'s key).
- `Segments { key, label, options, chosen }`: a few short options on one
  line, the chosen one marked (`Value::Pick`).
- `Switch { key, title, note, on }`: a line with its switch on a quiet
  pebble, flipped by a click anywhere on it (`Value::Set`).
- `Sentences(Vec<Sentence>)`: rules said as sentences, their settings as
  pills (`Piece::Pill`, with `-` and `+` beside a number being made), what
  each reads now under it and a cross to take it away; the one being made
  in a dashed outline (`src/ui/pocket/sentence.rs`).
- `Prompt { lead, suggestions }`: a sentence to finish, a caret after its
  start and the ways to go on, a pill each.
- The Mac's sheets, drawn flat on the sheet (`src/ui/pocket/mac_views.rs`):
  `Pulse` (a figure big with its words, a capitals caption, a chart with a
  dotted line at half), `Bars(Vec<FlatBar>)` (a label, a bar and a line,
  two to a line; a rate's `Trace`, its last minute drawn small, in place
  of the bar), `Busiest(Vec<Share>)` (a name, a bar, a figure),
  `Charge` (a battery drawn as full as it is, its figure and words under
  it), `Chips(Vec<Fact>)` (small tiles, a label over a value), `Flows`
  (two rates big with their arrows over a mirrored chart, down over a line
  and up under it, `Flows::soften` putting both on a log scale, the line
  where both halves fill the chart: `mac_views::mirror_split`) and
  `Capacity` (words big, a line, a thick bar with a mark at each line it
  crosses).
- `Checks(Vec<Check>)`: to-dos, a line each with its check (a `Check`
  button), its words and a warm "late" tag; a press fills the check, dims
  the words, and sends 0.32 s later (`src/ui/pocket/daily.rs`, as the
  three after it).
- `Day(Day)`: a day hour by hour, its events at their times (a stripe in
  their calendar's colour), a line for now across them (broken around
  their words) and its dot at its start.
- `Dial(Dial)`: a countdown as a ring that drains evenly between two
  seconds, its figure and caption inside, its buttons under it.
- `Pace(Pace)`: an account's quota windows, a bar each with a mark where
  an even use would be now, warm once a window runs ahead of it.
- `Note(StickyNote)`: the note as a sticky note filling its whole sheet,
  alone (no header): the sheet takes the habitat's `loop` paper and small
  corners, lands turned 1.2°, its text written large in `loopink` on it
  (a bare `TextBox`, saving as `Editor` does), a ring of the characters
  used and "Clear" under it (`src/ui/pocket/note_sheet.rs`).
- `Clips(Clips)`: the copies kept, as a pile: the last one on a `paper2`
  pebble with its action and when it was copied, the others a line each
  (an arrow for a link, a pilcrow for a text) that a press copies, how
  many are kept and "Clear the history" (`src/ui/pocket/clips.rs`).
- `Stall(Stall)`: what the creature holds, as a grid of tiles (three
  columns from 360 pt wide, else two): each its small picture or a
  drawing of its kind, its name, where it comes from; a press shows it,
  its small actions in its corner under the pointer, the actions on them
  all under the grid; the tiles fall in as the sheet lands, and made
  again while open (a thing that comes) only the new ones
  (`src/ui/pocket/stall.rs`).

Every button sends `Value::Press` with its `ControlKey` (an item number
for repeated ones), as the Settings page's controls do. A figure leads
the panel in its middle, a list from the top, an editor grows.

**Glances.** The creature tells what the modules notice, one thing at a
time, over its head: a bubble or a pebble, never both, and never because
the pointer is on it. A module may offer one glance (`Module::glance`,
asked again after `changed(Part::Glance)`, and once at the start): a key
(what it is about: another key is another thing to tell, so the agenda
keys each meeting), an icon (`module::Icon`), a short figure ("18%",
"12 min", "4:12", about seven letters at most so it fits over the tiny
creature), its words ("Battery at 18%, about 50 min left. A charger,
before I lose my bounce?" from a jelly), a `Priority` (`Ambient`, a
reading; `Notice`, worth telling once; `Soon`, cannot wait), whether it
is fresh news, and a `stage` (how far it went within its priority: a
disk under half the room it warns at, a meeting in its last minute). The
core keeps the last glance of each module, made once into the pebble
drawn for it (`ui::design::thought::Badge`, in an `Rc`: a tick allocates
nothing), and decides what to tell (`src/app/glance.rs`, `Teller`, pure).
A `Notice` or `Soon` glance is told once, and again only when it really
changes: another key, a higher priority or stage (a battery under 20%
then under 10%, a disk under 10% then 5% free), fresh news once more (a
timer that rings again), or back after 20 min away (`glance::RETELL`,
counted from when it went, not from when it was told). A figure that
drifts, a level that hovers at its line, however long after it was told,
or a charger plugged and pulled tell nothing. The most pressing is told
first, a fresh one before its equals. What was told is saved per module
under `told` in settings.json (`glance::Kept`: the key, how far it went)
and read at launch: what still holds within 20 min of a new launch is
not told once more.

`Setup::tell` (`module::Tell`, "How it tells you") says how:
- `Bubble` (the default): the glance's words in the speech bubble, alone,
  under the remarks' gate (`src/app/remark.rs`, `Gate::notice`): a `Soon`
  one at once, whatever `Setup::talk`, the first day and a Focus, never a
  call; a `Notice` one under the spacing, waiting for its turn instead
  of being dropped (not at all with `Talk::UrgentOnly`). It counts as
  told once its bubble stayed 2 s (`Teller::say`, `Teller::heard`) or was
  clicked away; cut short before (the creature picked up, an answer
  taking the bubble), it is said again once the creature is free and did
  not take its turn (`Gate::unsaid`). After twice the spacing without a
  word, it muses about a reading (an `Ambient` glance's words and a word
  of its kind's own, `creature.muse`, the modules in turn, `Teller::muse`,
  `Gate::muses`); a reading mused about holds the next remark back, never
  what a module notices (`Gate::mused`).
- `Pill`: the pebble alone, drawn in the creature's window by
  `creature_view` (on `loop` for `Soon`), for 6 s (8 s for `Soon`,
  `glance::PILL_FOR`), then gone whatever it says; cut short before 2 s
  (the creature picked up, gone backstage), it comes back once the
  creature is free. An
  `Ambient` glance is never a pebble: a reading does not change in a way
  worth telling, and would only take turns over its head again; the
  pocket has it. No remark is said. The pebble neither fades nor moves,
  so Reduce Motion changes nothing to it.
- `Never`: nothing over its head, no remark.

Nothing is told while the creature has something of its own over its head
(hearts, z's, dots, `!`), while it is carried, falls, clings or sleeps,
in a call or away, or while its pocket, its window or its menu is open:
it waits. VoiceOver hears a bubble as it is said and a pebble's words as
it shows (`ui::speech::announce`, from the creature's window), and reads
the words of the best glance (readings included) as the creature's
value, unless `Never`.

**Remarks.** A module may say something out loud (`Host::remark`): a short
sentence in a light tone, at a moment that called for it (a timer done,
the network back, ten minutes of hard work, the first late yawn of a
night). Only with `Tell::Bubble`; the core says at most one
(`src/app/remark.rs`, pure): `Setup::talk` is `UrgentOnly` (none but
`Remark::asked` and the welcome), `Rarely` (the default, an hour between
two bubbles of its own) or `Often` (a quarter of an hour); nothing but
the welcome during the first day after `Setup::met_at` (the `creature`
module keeps the day of the first launch and says hello then,
`Remark::welcome`, honoured only from it); nothing during a call, a Focus
or a timer (any Calm stance) or while the user is away. A remark that
cannot be said at once waits 30 s at most for the creature to be free
(the welcome as long as it takes), then is dropped; the newest one
waits, a waiting welcome is never pushed out. It shows about 6 s (longer
for a longer text, 12 s at most), goes away on a click, and is announced
to VoiceOver. A remark said counts as its module's glance told (a
timer's end is not said twice), and the other way round: while a
module's glance was told and still holds, its remark is dropped (a Mac
told busy is not said to sprint an hour later), but one the user waits
for (`Remark::asked`) and the welcome.

**Alerts.** What the user asked to be told, once it happened, is not a
remark: a module holds an `Alert` (`Host::alert`, kept in its slot as a
stance is, until it sets `None`): its words in the creature's voice, how
it calls (`Call::Knock`, `Ring` or `Cheer`), whether a small sign comes
again, and the key "seen" goes back to. The core shows the first
module's (`src/app/alert.rs`, pure, driven from `Core::speak`): the
bubble comes out with the call (two reactions 0.9 s apart: Surprised
then Nudge, MeetingSoon then Curious, Done then Delighted, each kind
playing them its own way; in a Focus only the beat of `QUIET_PRIORITY`
and up plays, one per call) and its one button ("Got it"), is announced
to VoiceOver, and it **stays** until the user saw it. Nothing of `Tell`, `Talk`, the first day or a
Focus holds it back (the user asked for it): `Never` included. It only
steps aside for a question waiting for a yes or no and for an answer,
and while it cannot show (the creature carried, a call, the pocket, the
window or the menu open); it comes back after, without the call.
Whether the user is there is the module's to say, not the `Away`
stance's: it lets go of its alert while they are away, and a still
keyboard alone does not take a bubble back in (`alert::room` says what
may be out: the alert, or anything ordinary, never both). Hidden, the creature comes back to show
it; napping, the call wakes it. While it is held, no remark, no notice,
no musing and no pebble shows: they wait by their own rules (a notice
stays due, a remark waits its 30 s, one the user waits for its 20 min).
While it is not seen, one Nudge every 150 s for half an hour
(`alert::RENUDGE`, never a loop, none when `Alert::renudge` is false),
then the bubble just stays. A click on the creature (`alert::tap`, also
VoiceOver's press, whose value then reads the alert and "Press to say
you saw it") or on the bubble's button says it seen: the bubble goes,
the pocket does **not** open that time, and the module gets a press on
`Alert::seen` (`alert::take_seen`, through the acts of the round). A module that lets go
and holds again (the user was away and is back) gets the whole call
once more; a new `serial` plays it again over the one out. No `Signal`,
no field on `Core`, no step of the tick: the alert held is in the
module's slot, its state in `Expression`.

**The speech bubble** (`src/ui/speech.rs`) is a generic component: a
floating window of its own holding a paper pebble with a tail pointing at
a spot, the text laid out as it was written (`speech::layout`: its line
breaks, a blank line as half a line, list items with a hanging mark, the
light markdown a model writes cleaned), a wall of text first parted at
its sentences into short paragraphs (`module::talk::aired`, which the
pocket's chat and the Talk place use too for the creature's turns), each paragraph in the pocket's
balanced wrapping at most 210 points wide for a short text of one
paragraph (three lines), else 320, kept on the screen. An answer asked
from the Ask field is long for it past ten lines, or with code or a table
(`speech::too_long`, decided in `app/talk.rs`; the pocket's chat and the
big window keep `module::talk::is_long`). Whoever owns it gives it the text and the spot; it
redraws only when the text changes, follows the spot, comes out with a
short fade and a 6 pt rise (a fade only with Reduce Motion), and takes the
click only when asked to. A later assistant can feed it short answers the
same way.

**Conversation.** One module at most holds a conversation with the user
(`Module::conversation`, asked again after `changed(Part::Conversation)`;
the core heeds the first that has one): the brain, while it is on
(`docs/modules/brain.md`). Its types are in `src/module/talk.rs`. While
one is held, the core shows an Ask field with the pocket's cards (under
them by default, nearest the creature; over them when the profile says
`AskAt::Top`), adds
the Talk place to the detail view (its nav then shows), draws the turns
there (`src/ui/talk_page.rs`: each turn's words selectable with the
mouse, `Paragraph::selectable`, a text view never edited nor reached
by Tab, AppKit's text menu without what edits, "Copy message" for the
whole turn, a key typed there handed on to the field), lets the pocket's shortcut open the
pocket on its Ask field while `Conversation::shortcut` is on (the
shortcut itself is the pocket's, section 5; the switch of that setting
is drawn by Pocket › Shortcut, beside the keys, and sent to the module
on its `shortcut_switch` key), and
shows the creature's three dots while it `thinking`. What the user writes (the Ask field, the Talk
field) goes to the module as `Input { key: ask, value: Text }`
(`Signal::Ask`); the shortcut posts `Signal::Summon` (the pocket out, its
field taking the keyboard when the pocket in use shows it). The module reads the others through
`Host::survey`: every module's cards, glance, menu items and readings, gathered by
the core before the polls of the tick after `Host::want_survey`, in the
user's language, read-only; `Survey::offers` turns their card actions and
menu items into offers with a stable id (`<module>.<control>`, `#<item>`
for a repeated one), the module's name, the side a switch is on (it
sends the other, fixed then) or what a card's action acts on (the card's
reading), and the `Input` that uses them. `Host::act` uses one of another
module's controls (never its own) after the polls, only for what the
user confirmed, and only once a fresh survey still offers the very same
thing (`Offer::same_as`: same control, value, target and side): the
conversation's `confirm` (a question the module writes from the offer
itself, never from an engine's words, Yes and No keys; or from a
watch's rule, `module::watch::Rule`, set after a yes with
`watch::ADD` on the Watches module, which reads it again strictly) shows in the
speech bubble with two buttons
(`SpeechBubble::ask`, generic) or at the end of the Talk place, and a
press comes back as `Signal::Reply`. `Host::answer` says an answer at
once, outside the remarks' limits since the user asked. Where an answer
shows is pure (`app::talk::shown`): where it was asked (`Origin`: the
bubble from the Ask field or the shortcut, the pocket's chat, the Talk
place) while it is short (`module::talk::is_long`: 220 letters, more
than three lines, or a list, code or a table); once long, on into the
Talk place (`Long::Move`), or its start where it was asked with a "Read
it all" button (`Long::Offer`, `module::talk::preview`); while the detail
view is open it opens on Talk. While `Conversation::streaming`, the last
turn is the answer coming: the pocket's chat and Talk show it as it
grows, and the core moves it on to Talk as soon as it is long
(`Core::follow_answer`). The bubble never shows it word by word: while
the answer the user asked for is on its way and will show there
(`Talking::awaiting`, `Core::tend_typing`), it holds three bouncing dots
(`Expression::set_typing`, `SpeechBubble::typing`, with the activity
beside them; the dots over the creature's head make way), and the answer
grows out of them whole once it came, where the rules for a long one
are decided on all of it; VoiceOver is told it once, and the dots go
cleanly when nothing came (stopped, a question waiting for a yes or no).
What the bubble owes is kept until it was seen (`src/app/owed.rs`, pure,
held by `Expression`): nothing done on the way loses it (the pocket
opened again or closed by a click elsewhere, the creature carried or
hidden, a call, the big window open on Settings, which only marks Talk):
while it cannot show it waits, and it shows again as soon as it can
(`Expression::put_away` hides the bubble for a window of Wibble's
without dropping it). The answer counts as seen once it was out for its
reading time (`owed::reading_time`, half again a remark's, plus 4 s)
while the user was at the Mac (some input within `owed::PRESENT`, 20 s,
`presence::idle_seconds`), when clicked, or once the conversation shows
where it is read whole (the big window on Talk, the pocket's chat); a
new question replaces it. The dots take no click: the pointer goes
through them, so a click meant for what is under them never loses the
answer; a held alert waits behind them as behind the answer. A `Turn` may be `trouble`
(a friendly note that something stood in the way), drawn led by a small
`loop` pebble, and may carry `sources` (`module::Source`, the pages an
answer drew on: by their hosts on a small line under it, links in the
Talk place). `Conversation::activity` says in a few words what it does
while an answer comes (a web search's words), drawn beside the three
dots, under an answer coming too. `Conversation::fresh` is where a press for a new
conversation goes (`Conversation::afresh`: once there is one to start
afresh from, something said, an answer coming, a question waiting): the
Talk place's "New conversation", the "+" of the pocket's chat and Cmd+N
(`Signal::NewTalk`, `Core::new_talk`: where a conversation shows, the
pocket's chat only in sight, not under a panel or the keys) send
it; the brain stops the answer coming and puts the conversation with
the past ones, or drops it when they are not kept.
`Conversation::history` lists past conversations (`Past`) with the keys
that reopen or forget one, each sent as `Value::Press`; the Talk place
shows them over its transcript; `None` when they are not kept.
While the pocket's shortcut is registered without Shift, the same keys
with Shift open the detail view on Talk (`Core::refresh_talk_shortcut`,
a second Carbon hotkey, `ui::hotkey::Hotkey::register_as` with its own
id). A conversation may name a
`voice` key: a remark the gate lets through is then sent to it as
`Value::Text` first (it counts as said), and the module's next
`Host::remark` is that remark in its words, said at once; after 12 s
without one the remark is said as it was.

**Readings and watches.** A module may also give what it reads as
values (`Module::readings`, `module::watch::Reading`: the battery's
level and charger, the disk's room, how busy and how hot the Mac is,
online or not, each quota window of the coding agents and their last
reply, the next meetings, a Focus, a call), from what it holds already,
nothing while it is off. The survey carries them (`Surveyed::readings`):
the one way a module checks a condition on what another reads, without
a watcher of its own. A watch's rule (`module::watch::Rule`) is one
condition of a fixed catalog (`Condition`, `Kind`: its parameters and
their bounds, the module it reads) with once or every time; it is
written as JSON by whoever sets one and read strictly
(`Rule::from_json`: an unknown condition or a parameter missing is no
rule, a number is brought within its bounds). The `watches` module
(`docs/modules/watches.md`) keeps the watches, takes a rule on its
`watch::ADD` control, asks for a survey every five seconds only while a
watch reads a module, and checks each in code (`watches/engine.rs`,
pure: levels with their hysteresis, events that need their first half
seen), never through an engine.

**Carrying.** Things can be given to the creature and taken back
(`src/module/carry.rs`, plain types). One module at most takes what is
dropped on its body (`Module::catcher`, asked every tick; the core heeds
the first that says so, `shelf` today): the body's window registers for
drags only then, and for links and text only when `Catcher::text` says
so. A drop is read once as one sort of thing (`ui::drag::pick`: promised
files first, then files, a picture, a link, text, so nothing comes
twice) and handed over as `Dropped` (`Thing::File` a path never opened,
`Promise` a source's files to ask for, `Link`, `Text`, `Image` a PNG)
through `Module::caught`. A source is never answered with a move
(`ui::drag::answer`: a copy, else the neutral operation, else a link),
and Wibble's own drags are refused. The module says what the creature
holds with `Host::carry` (`Carry`: the files a drag takes out, the count
drawn, what the first is and its small picture, whether a drag may move,
the words for VoiceOver; honoured only from the catcher). The core
draws it and starts the drag out, which offers its destination a copy
and nothing else unless `Carry::movable` (`creature_window::given_mask`:
the neutral operation is the Finder's leave to move a file); how that
ended comes back as `Module::gave` (`Given { files, taken, keep }`: the
files that drag carried, taken or cancelled, Option held), and the module
then says again what is held. A click on it is
`Module::carry_tapped`, the pocket opening on that module's card. The
module never sees AppKit, and what it holds is in no card's words: the
survey of the conversation reads a count, never a name.

**Strings.** Each module brings an EN and an FR table (`strings.rs`, keys
`<id>.<key>`); the core's are in `src/i18n/core.rs`. `i18n::Tr` merges
them, answers in the chosen language, falls back to English and then to
the key, and fills `{name}` (the creature's name) and other placeholders.
It never panics. It knows who speaks too (`set_kind`, `set_address`,
refreshed by `app::setup::restring`): a key of `i18n::voices::VOICED`
(its bubbles, the glances that ask something of the user, the chat's
small phrases, its empty pocket, its warning before a heavy model, the
welcome's hello, hello again and tips) comes from that kind's own table (`src/i18n/voices/<kind>.rs`,
English, French tu and French vous); else, in French said tu, from the
shared `voices::TU` (its troubles, its glances, the whole welcome); else
from the tables, in vous. Settings never take a tu text nor a kind's (a
test holds every module's settings the same either way and for every
kind): they are the app's voice. One line is the exception, held apart
by the brain's own test: the warning before Opus or Fable
(`brain.model_warn`), which the wibble says itself.

**Controls and input.** The detail view is seven groups (`module::Group`,
in nav order), each a question one asks, each with its pages declared
(`Group::pages`, `module::Page`):

| Group | Its pages |
|---|---|
| `Talk` (only while a module holds a conversation; nothing else moves when it goes) | `Talk` |
| `Wibble` (the creature's name) | `Looks`, `Character`, `Reactions` (and calm), `Hiding` |
| `Pocket` | `Layout`, `Pockets`, `Shortcut` |
| `Services` | `Services`: a page of tiles, one per module, each opening its own page |
| `Brain` ("AI") | `Mind` ("Brain"), `Memory`, `Memories` (reached from Memory by a link, `Page::parent`), `Conversations` |
| `Privacy` | `Captures` (screenshots and screen sharing), `Outgoing` (what is sent where), `Permissions` |
| `General` | `Language`, `Startup` (the menu bar icon, opening at login), `Energy`, `Updates`, `About`, `Licences` (reached from About by a link) |

Each group and page has its title in the core strings (`Group::title_key`,
`Page::title_key`, and the line that says what a page is for,
`Page::about_key`), a group its icon (`Group::icon`). A module describes
its settings as `Section`s (`src/module/ui.rs`), each landing on one page
(`Section::page`, whose group is `Section::group`); a module may give
several, on several pages, and a page gathers the sections of every
module that lands there, in registry order (`settings_page::arrange`):
the creature's go to Looks, Character, Hiding, the Pocket's three pages,
Captures, Language, Startup (with the `login` module's switch), Energy
and About (with the `licences` module's link to its own page, Licences,
and the `report` module's row); calls, Focus, games, the timer's calm,
presence, apps and music's dance gather on Reactions; every helper is a
tile of Services; the brain's are on Mind, Memory, Memories,
Conversations, Outgoing, plus a line on Character (its own words) and one
on Shortcut (it opens the Ask field). The module keeps owning its
settings: only where its section is drawn changes. A section on a page of
tiles (`Page::tiles`) carries its `Tile`: its icon, its `Shelf` ("Your
apps", "This Mac", "Little tools", then "Advanced" for what few need at
first: the clipboard, the disk, the network, off as they come and whole
otherwise), its `Status` (on, off, waiting for a
permission, `Status::of`) and its macOS permission in words (`None`: none;
`access::words`). A module that needs a permission also gives a section
on Permissions (`access::section`: its state and a link to the page that
uses it). `tests/settings_pages.rs` lists where each known setting lives.

A section may name its main switch (`Section::main`) and holds `Control`s:
`Switch`, `Pick`, `Write` (`lines: 1` for a field of one line at the
row's end, more for a box that many lines tall under the title), `Secret`
(a field of one line for an API key: what is typed is kept by the box
and shows as dots, `text_box::type_over`, with no way to show it), `Press`,
`Say` (a line of its own), `State` (where something stands in a few
words, what it means in quiet words under them, the `Press` that follow
as its buttons under it: a step of the brain's guide to Ollama), `Kinds`, `Options` (a choice whose options
each say what they are in a line under their name and where they stand
in a few words at its end, stacked on the page; `chosen: None` shows a
choice not made yet: the brain's "Who answers"), `Scene` (a little scene the core
draws on a card of its own from what the module says and plays once when
that changes: `Scene::SharedScreen { kind, hidden }`, the creature's on
Captures, above its switch), `Link` (a line that goes to another
page, `Link::Page`, or to a service's own page, `Link::Service`: one
setting, one place, the other page links to it; `Control::card_link`,
`Control::reaction_link`), `Fold` (rare settings, or what only some want
to read, folded under one line: "More settings" or its own title, "What
Wibble changes") and `Pane` (a pane the core draws itself in the
section's place, alone in it: `CorePane::Pocket(part)`, a part of the
pocket's page of section 5, one per page of the Pocket group; what the
user does there still comes back to the module as inputs). A `Pick` of
two options is `PickStyle::Segments` (stacked one per line); a choice of
more is `PickStyle::Row` (one row with the option chosen, its options in
a sheet, with their drawings, `Drawings::Silhouettes` for sizes), the
theme `PickStyle::Swatches`: no choice of more than two options is
stacked on a page. A section may also say, by a switch's key, what
that switch makes Wibble do (`Section::with_bubble`, `module::Bubble`:
`Hush` "…", `Look` "!", `Doze` "z", `Yawn` "o", `Dance` a note): on
Reactions and calm, its row shows that bubble once as the pointer comes
over it (apps, calls, Focus, games, music, presence and the timer's
calm give theirs). Each
control has a `ControlKey` (an id, and an item number for repeated
controls). Menu items are `MenuItem`s, each with its `MenuPlace` (Talk,
Tools, Itself, Pocket, More: the menu's groups). Whatever the user does comes back to the module's
`input` as an `Input { key, value }`, posted as `Signal::Module` from the
page or the menu.

**Permissions.** `src/modules/access.rs` is what the modules that need
macOS's permission share: each `Permission` (calendars, reminders,
pasteboard, Full Disk Access, automation), its anchor on System
Settings' Privacy & Security page (`x-apple.systempreferences:
com.apple.preference.security?Privacy_Calendars`, the anchors read from
the page's own extension), an `Access` (not yet, granted, denied,
unavailable), `access::controls` (the state in words and an "Open System
Settings" `Press` on the shared `access::OPEN` key, joining it) and
`access::open`. The welcome reads and asks through a `Gate`: `System`
(EventKit's status and request, the pasteboard's access behaviour) in
the app, `Fake` in the tests and snapshots.

**Tests.** `src/modules/testing.rs` has a `TestHost` that records every
gesture, stance, change, problem and setup, with settings in memory, and
helpers to list a module's controls (`outline`), find one and press it.
Watchers are fed by hand in unit tests, and never start in a safe boot.

## 4. The creature

- **Kinds** (`src/creature/kind.rs`, docs/creature.md "Kinds"): the
  kinds of wibble (`Kind`: id, asset folder and files, name and
  character keys, colour variants), one on the desktop at a time. The
  `creature` module saves the kind chosen and hands it in
  `Setup::kind` (an available one) with `Setup::theme` (a place in its
  variants); `app::setup` shows a new colour at once and starts a swap
  for a new kind (`src/app/swap.rs`: the burrow, `CreatureStage::load`
  underground, `habitat::set_current` with the windows cross-fading,
  `DetailWindow::take_habitat`, `PocketWindow::take_habitat`, the jump
  back). At launch the stage starts empty and only the kind saved is
  loaded and compiled. `ui::portraits` draws each kind's portrait for the
  chooser on a worker thread, on the integrated GPU, the first time the
  chooser is built (the core takes them in each tick).
  `scripts/bundle.sh` copies every `assets/creatures/<kind>/` folder that
  has its GLB.
- **Contracts** (`src/creature/`): the asset (`asset.rs`: the GLB, its
  bones, sockets, clips and materials), the scene the behaviour hands the
  motion engine (`scene.rs`), the frame the motion engine hands the
  renderer (`frame.rs`), the face's data bones (`face.rs`), the reactions
  and their queue (`reaction.rs`), the colours and themes (`palette.rs`),
  the footprint on screen (`footprint.rs`), each kind's tuning
  (`temperament.rs`) and the shared physics (`physics.rs`). All in meters and glTF space; `docs/creature.md`
  describes them.
- **Behaviour** (`src/behavior/`): a `Creature` has a body (its window's
  origin, speed, facing), does one thing at a time (`Doing`: rest, stroll,
  doze, carried, airborne, hang, eat, chase, play, hiccup, roll, leap,
  hunt, hide, backstage while the welcome runs, the entrance after
  it), and has senses shared by all of them: the pointer, petting, its
  toys and the reaction queue. Each `Doing` variant carries its own state
  and step. Tuning is per kind of creature (`Temperament::JELLY`,
  `Temperament::CAILLOU`, `Temperament::MELOW`, `Temperament::SPRIG`, `Temperament::TIGGY`: `Kind::temperament`, set again on a swap with
  `Creature::set_temperament`), in meters and seconds, turned into points with the footprint's points per
  meter (the size included). Gravity and the hoop leap's float live in
  `creature::physics`, shared with the motion engine. Chance comes from
  seeded `Dice`, so a run can be replayed.
- **Motion** (`src/motion/`): the director picks a base clip for what the
  creature does and an overlay for the reaction on stage; the mixer blends
  them; procedural layers go on top (the yaw, hops, pendulum and spin,
  breathing, squash and stretch, the look, springs, the antenna chain,
  foot planting, the soap film, a tail's or a stem's sway, a plant's lean
  toward the light (`motion/light.rs`), the face, a melow's peek over its
  glasses back from hiding (`motion/shades.rs`), ripples, particles and
  the shadow). Every layer is frame-rate independent. docs/animations.md
  maps every moment to the clip or the code that plays it on each kind,
  and lists what a new kind has to bring.
- **Render** (`src/render/`): Metal, shaders compiled at run time from
  `src/render/shaders/*.metal` (no Xcode needed). A thickness pass (except
  on Battery), a main pass with MSAA, then an encode pass into the window's
  `CAMetalLayer`. `ui::creature_view` draws only when something changed,
  compiles the shaders on a worker thread at launch, and falls back to a
  flat placeholder without an asset or a Metal device.
- **Windows** (`src/ui/creature_window.rs`): four floating panels, one per
  role. `Body` is the creature itself (taps, carries, rubs, the menu);
  `Spill` draws the part of it over the next display while it crosses;
  `Prop` shows a dish or a ball lying free; `Suds` shows the suds pile,
  which takes wipes and clicks. The body is also where things are dropped
  and taken back (section 3, "Carrying"): it is a dragging destination
  and source (`NSDraggingDestination`, `NSDraggingSource`), a drop
  counting on the creature and 12 points round it, never on the empty
  pixels; a drag in the air is seen from the mouse button and the drag
  pasteboard's change count (`ui::drag::Flight`, never its contents), so
  the window takes the mouse a little before the drag reaches the body.
  What it holds is drawn by `ui::held` in a view over the Metal drawing
  (up to three sheets and their number where its kind holds things,
  `held::Style`, read from its sockets by `creature_view::grips`; the
  flights and the landing posed from the time, pure; the creature's own
  catch is a reaction, `Reaction::Catch`, sent by `app/carry.rs`), and a
  press there is
  `Touch::TapHeld` or, once it moves, `Touch::Pull`: the window starts
  the drag itself (it needs the mouse event), one item per file, and the
  press is over (`TouchTracker::cancel`), since no release comes.
  A panel takes the mouse only where the
  pointer is on the creature (its footprint's hit boxes, plus the antenna's
  loop and stem and the hands where they swung to), so clicks on the empty
  pixels around it reach the apps below. Raw mouse events become
  `ui::touch::Touch`es (`src/ui/touch.rs`, pure). A panel may be moved to
  stay whole on one display (`ui::displays::fit`); the drawing is shifted
  by as much, so the creature stays where it belongs.
- **Displays** (`src/ui/displays.rs`): which display a point is on, which
  sides of it lead on to another at the creature's height (open sides it
  goes through instead of meeting a wall), and the neighbour a window
  overlaps.
- **Toys**: each kind's (`creature::kind::Kind::toys`, docs/creature.md
  "Toys": how each plays, its look, its menu row). The dish, the ball and
  the suds pile are owned by the behaviour (`src/behavior/toys.rs`,
  `src/behavior/foam.rs`), which takes out only its kind's
  (`Creature::set_toys`); a toy in its hands is drawn by the motion engine
  with the creature, a free one in its own window, from the kind's props
  (`render::toys`). A kind may play a toy its own way (`creature::play`,
  docs/creature.md "Own play"): `Kind::own_play` reads `<id>.play.json`
  beside its GLB once (handed over with `Creature::set_own_play` on a
  swap); the behaviour runs its beats (`behavior::own_play`, `Doing::Own`:
  the toy held and let go on the cues, flying on the toy's physics), the
  scene carries the beat (`SceneToy::beat`), the director plays its clip
  (`Base::Beat`; a kind's own clips beyond the engine's take the slots
  `ClipId::OWN`, by the meta's names) and `motion::toys` draws the toy at
  its socket. Without a play, the jelly's scripts.

## 5. The pocket and the window

**The pocket** (`src/ui/pocket/`): a left click on the creature opens it,
the creature pulling a few cards out of it, above its head. Which cards,
and where, comes from the pocket's model (below) and `src/app/pocket.rs`
(pure): every module's `cards()` in pocket order (the modules listed in
`RANK` first: timer, agenda, reminders, agents, watches, keep awake, battery,
system, note, network, disk, clipboard; the others after, in registry
order; a module that is off offers no card: a card the pocket holds
shows its stand-in then, below), shown by
`module::pocket::solve` in the grid of the profile in use. By default
that is the essentials (battery, timer, note) and a last tile "Wibble's
choice" kept for what matters now: the most urgent card (`urgency > 0`,
the first of a tie) that would not have been shown, else the next card
in order. A card a tile "Wibble's choice" took wears the sun of the day
in place of its module's icon (`Shows::picked`), so it reads as one that
changes. A plain tile "Wibble's choice" (not kept for what matters now)
comes only from the user, the edit mode's "Let Wibble pick"; for a user
from before (profiles of version 2, or no pocket saved: four of them, the
last for what matters now), the core makes each the card it would show,
once, at launch (`Core::pin_pocket`, `PocketEdit::Pin`,
`Profile::pinned`: the first card of each helper on, in pocket order,
not held yet; none left, the tile goes). In two columns a card alone on
the last row goes across both, a lone card stays in one; none shows an
empty state leading to Settings.

**The pocket's model** (`src/module/pocket/`, pure, unit tested): what
the user arranges, saved by the `creature` module in its settings under
`pocket` and handed to the core as `Setup::pocket`.

- `Pocket { profiles: Vec<Profile>, active, follow_focus, shortcut }`:
  never without a profile; `active` is the id of the one chosen by hand.
  The first four (`PROFILES`): `everyday` (the default pocket above; on a
  first launch `Pocket::fresh` puts the same `ESSENTIALS` there, keep
  awake in battery's place on a Mac without one, saved at once by the
  `creature` module; the welcome's pocket step then sets the cards
  picked),
  `work` (agenda, reminders, timer, Claude Code, note, 3 x 2; Focus "Work",
  "Travail"), `evening` (note, battery, keep awake; "Personal",
  "Personnel") and `minimal` (2 x 1, compact; "Sleep", "Sommeil").
- `Profile { id, name, v, mode, grid, density, position, slots, urgency,
  ask_field, open, focus }`. `name` is as written, empty for the first
  four (named in the user's language by `Profile::name`). `v` is 2 (a
  profile saved without it is from before tiles had places: below,
  Migration). `Grid { columns, rows }`: 1 to 5 by 1 to 4 as chosen
  (`Grid::CHOICES`, the seven grids of before, for the templates), within
  what the screen holds at render time. `GridMode`: `Free` (the grid
  grows as a tile is put past its edge and gives back an edge left
  empty) or `Fixed` (kept as chosen, its empty cells too). `Density`
  (`Compact`, `Comfortable`), `Position` (`Above`, `Left`, `Right`,
  `Auto`: `Position::resolve` by the room on each side). `slots`: the
  tiles, each a `Slot { card: CardId, at: Option<At>, size: Size, lead:
  Figure | Words, icon, tint: Plain | Accent | Loop | Moss | Soil, gauge,
  urgent, only_urgent }` (its icon and its gauge on unless turned off):
  its top left cell (`At`, saved "2,1"; a tile read without one takes
  the first free cell) and its span (`Size { columns, rows }`, saved
  "2x1": one cell, wide, tall, big, the grid's full width, or any span
  for the chat; `Size::name` in its grid). A tile is what its `CardId`
  says (`Tile`): a module's card ("module/key", "agents/claude#1" for a
  repeated card), the chat ("pocket/chat", one at most, two by two at
  least) or "Wibble's choice" ("pocket/choice", "pocket/choice#1"...: the
  next card in pocket order not shown elsewhere); one choice may be
  kept for what matters now (`urgent`, from the profile's `urgency`;
  `only_urgent`: nothing else, empty while nothing presses). A cell no
  tile covers is empty. `ask_field`: the Ask field with the cards while
  no chat is placed and the brain is on (`Profile::ask` says
  `Ask::None`, `Field` or `Chat`); `ask_at`: under them (`Bottom`, the
  default, nearest the creature whichever side the pocket opens on) or
  over them (`Top`). The edit mode lays the field out in the tray with
  the cards, as a piece of its own (`edit::FIELD` in a bubble: where it
  sits, a chat in its place, the brain's settings while it is off; its
  "−" sends `AskField(false)`, the picker's places offer it back). `open`: the card whose panel opens
  with the pocket. `focus`: the macOS Focus names that make it the
  pocket in use.
- `Shortcut { on, keys: Keys }`: the one keyboard shortcut, the pocket's
  (Control, Option and Space by default, saved as
  "control+option+space", drawn "⌃⌥Space"; a letter, a digit or Space,
  with two of Control, Option and Command at least, and not keys macOS
  keeps, `Keys::valid`: one modifier alone would take ⌘C, ⌘Q, a letter
  typed with Option or a caret move from every app). The core registers it while
  it is on (`Core::refresh_shortcut`, `ui::hotkey::Hotkey::register`
  with the keys); pressed, the pocket comes out on its Ask field when the
  profile in use shows the chat and the conversation's `shortcut` lets it
  ask, else on its cards, the first one taking the keyboard
  (`PocketWindow::focus_card`). When another app holds the keys, the core
  keeps it (`Talking::shortcut_taken`, said on the pocket's page) and
  tries again only when the shortcut is let go or its keys change.
- Every value is saved by name and read leniently: an unknown name falls
  back to its own default, a profile that cannot be read is left out,
  ids are made unique, the active one always exists (`Pocket::tidied`).
  Saved before profiles, `pocket_cards` and `pocket_suggest` (also read
  as `nest_cards`, `nest_suggest`) make the first profile
  (`Pocket::migrated`: two columns, as many rows as the cards took, a
  cell left empty for an odd count, the place for what matters now or
  not, read as a profile of then is, below); they stay saved as they
  were, and `pocket` wins once it is saved. The shortcut of a
  pocket never saved stays on only for a user whose brain was on with its
  shortcut (the keys were the brain's then): `app::pocket::first_shortcut`,
  read by the core as it starts, turns it off for anyone else.
- **The solver** (`module::pocket::solve(profile, room, offered, How {
  brain, editing }) -> Solved`): the grid of the moment is the
  profile's within `room` (the columns the screen cuts give their cells
  back as rows where the height holds them, `solve::grid_in`), the tiles
  fitted to it when it is smaller (each at its place when it fits, else
  the nearest free place to where it comes in reading order, down to its
  least size, else left out: `LeftOut::NoRoom`; nothing saved). Without
  the brain and outside the edit mode, the chat is not there and its rows
  and columns holding no other tile go with it (`place::collapse_chat`).
  Each card shows at its place; one its module does not offer is a ghost
  there (`LeftOut::NotOffered`), its cells empty outside the edit mode
  until something is drawn on them: `app::pocket::pick_how` draws its
  stand-in there (`app::pocket::stand_in`, from `Core::stand_ins`), a
  card of its own on `paper2` within a dashed edge, flat, its texts in
  `ink2`, its reason in a line and one button that fixes it
  (`why_missing`): helper off, "Turn on"; off and asking a permission,
  "Allow" (its module asks macOS as it turns on); on without access,
  "Settings"; on with nothing to show, what fixes it for that helper
  (agents: "Connect", its page; the battery, none on this Mac: "Remove";
  else its page). Its button sends a key of `app::pocket::fix`, which the
  core acts on itself (`Core::fix_card`), never the module. A stand-in
  keeps its row, opens no panel, is never what a choice picks, and
  stays when its helper is turned off in Settings: nothing leaves the
  pocket unless the user takes it out. The edit mode draws its own
  ghosts instead ("Its helper is off", or "Nothing to show yet" with its
  helper on). The tiles
  "Wibble's choice", in reading order, take the cards not shown
  elsewhere in pocket order; the one kept for what matters now takes the
  most urgent card of the profile's urgency or more that would not show
  otherwise (the first of a tie), the others the next ones, or with
  nothing urgent the next one as they do. No card twice. `Solved { grid,
  placed: Vec<Placed { card, column, row, size, source: Chosen(slot) |
  Choice(slot) }>, chat, empty, ghosts, left_out }`, row-major;
  `Solved::spots` keeps the lone last card across two columns outside the
  edit mode. `module::pocket::step_spans(spans, from, Direction)` is where
  an arrow key goes from a tile or a cell (the nearest on that side, those
  sharing its row or column first; `step` over the cards placed).
- **The geometry** (`module::pocket::place`, pure): which cells a tile
  covers, the free cells and the holes, the nearest free place (across
  and down counted alike, down a shade more, reading order breaking a
  tie), each tile's sizes (`allowed`, `snap`, `least`), a tile put on
  others sending them to the nearest free place, the biggest first,
  shrunk to their least size if they must (`push_place`), the grid grown
  by a row on top or a column on the right (`grow`, within the screen's
  room), a card, the chat or a choice put at a cell (`put`: a card
  already there moves), a tile resized (`resize`, growing a free grid),
  the tiles fitted to another grid (`fit_into`), Tidy (`compact`: the
  holes closed in reading order), the empty edges given back (`trim_all`
  on Done; `fold` after each gesture: only the rows and columns the edit
  mode's gestures added, `Grown`, go at once when they are empty again;
  an edge a move emptied waits for Done), the chat taken out without the
  brain (`collapse_chat`: its rows and columns, then the others closing
  up over what is left of its place), what found no room taking the
  room it gave back (`take_room`), and every free cell a choice
  (`fill_with_choices`). `solve::fit_to` brings a profile into the grid
  a smaller screen draws it in, each tile kept in its turn (one without
  room keeps no place). Templates
  (`module::pocket::template`): the seven grids, then the chat on the
  right, on top, in the middle, alone; `template::plan` says what a
  template keeps and takes out.
- **Changes** (`module::pocket::edit::PocketEdit`): every change a page
  or the edit mode can make (activate, rename, add, remove or reset a
  profile; its grid, grid mode, template, density, position, Ask field;
  the conversation as the line (`BarForChat`: the chat's tile out, the
  field on) or as a tile `size` big (`ChatAt`), one gesture each;
  add a card without a place, put a card, the chat or a choice at a
  cell, take a tile out, place it (a drag, the keys), its size, lead,
  icon, gauge and tint; a choice kept for what matters now and the
  urgency; Tidy; Done's trim; `Fold` of what a gesture added; `Fit` to
  the grid a smaller screen draws; restore the profiles as they were, the
  edit mode's undo; the card to open; the Focus names; following the
  Focus; the shortcut and its keys). A page sends `edit.input()` to the
  `creature` module, as any control (`Signal::Module`); the module reads
  it back with `PocketEdit::from_input`, applies it (`PocketEdit::apply`,
  false when nothing changed), saves the whole pocket and hands the
  setup over. The keys are `pocket_*` (`edit::key`; `EDIT_MODE` is the
  core's, not an edit); a profile is its place in `profiles`, a tile its
  place in `slots` (both packed in the item number), as the page last
  drew them; a grid travels as its code ("3x1"), a cell as "2,1", a put
  or a size with the screen's room. The edit mode's undo
  (`module::pocket::session`): a snapshot of the profiles before each
  gesture (80 at most, never twice the same: a gesture that changed
  nothing is none) with what its gestures had added to the grid, and the
  pocket on entry; Annuler and "Tout remettre" send `Restore`, which
  never turns a module on (the edit mode turns off a helper it turned on
  for a card once that card is undone, `EditHandlers::input`).
- **Migration** (`module::pocket::migrate`, data only): a profile saved
  without `"v"` is read as the solver of then laid it out, everything
  offered: the cards chosen at the places it gave them (the cell for
  what matters now kept, as with something urgent), each free cell it
  filled a choice, the cell for what matters now that choice kept for it
  (showing only that when the free cells were not filled), a limit's
  cells empty, a card it had no room for left out, the chat a tile of two
  columns where its arrangement put it (in the middle, one side, on top,
  alone), the grid around them all; with the chat, what the pocket
  showed without the brain and the arrangement had no room for (cards
  chosen, cells filled) kept without a place, taking the room the chat
  gives back when the brain is off; in two columns a last card alone on
  its row two wide, as it was drawn; then saved with `"v": 2`, its old
  fields (`arrangement`, `fill`, `limit`, `dynamic`) never again. Tests
  compare the solver of then, kept verbatim in the tests, with the
  solver of now. Known differences: a card chosen that its module does
  not offer now leaves its cells empty where the next card moved up; the
  chat is two columns wide (402 points comfortable, 336 compact) where it
  was 320 to 420; a place for what matters now put before the cards
  chosen keeps them around it even while nothing presses; with the brain
  off, a pocket holding the chat shows the cards it showed then, those
  beside the chat where they were and the others after them. `migrate::arrangement_of` names the
  arrangement of before a chat's tile makes (the tests compare with it).
- **Availability**: `module::pocket::available(modules, profile)` lists
  every card of every module's catalogue, with its module's name,
  whether that module is on and whether the profile holds it already.
  Adding the card of a module that is off turns that module on: after a
  new setup, the core finds the cards added since the last one
  (`Pocket::added_since`, profile by profile), keeps those a page added
  by hand that tick (`AddCard`, `app::pocket::cards_asked`: a new pocket
  copied or one reset brings cards nobody asked for) and sends each of their
  modules its first main switch, on (`app::pocket::switch_on`), as if
  the user had turned it on in Settings (a module that asks a permission
  asks it then). Switching profiles turns nothing on.
- **The Focus**: `Pocket::in_use(focus)` is the profile in use: while
  `follow_focus` is on, the first whose `focus` names the macOS Focus on
  (any case), else the one chosen. Nothing tells the Focus's name yet: the
  `focus` module knows only whether one is on, so `Core::focus_name`
  gives `None` and the pocket in use is the one chosen. To follow it, the
  `focus` module would read the mode's name (with Full Disk Access, the
  `assertionDetailsModeIdentifier` of `Assertions.json` and its name in
  `ModeConfigurations.json` next to it; or the Shortcuts automation
  writing the Focus's name into its `focus` file instead of `on`) and
  hand it to the core through a `Host` method; `Core::focus_name` is the
  one place that reads it.

How it is drawn, all in `app::pocket::draw` (the core's one way to
draw it, which `examples/pocket_editor_snapshot.rs` calls too: its
`live-*` shots press the pocket's page, hand each change to the
`creature` module and draw the pocket from the setup it gives back):
the core hands the pocket its look first
(`app::pocket::look_of` -> `PocketWindow::set_look`: `PocketLook {
compact, position, ask }`, where the conversation goes) and the
creature's body on screen (`set_body`), then asks the room
(`PocketWindow::grid_room`: columns, five at most, and rows of cards
where it opens, the Ask field left out, a row counted for the shortest
card), keeps a row less while the tiles it would show would not fit the
height at their real heights (`app::pocket::room_held`, four rows at
most unless a grid cut beside the creature gives its cells back as more;
`PocketWindow::holds`, `card::height_of`: their lines and rows of
buttons, measured before a view is made, the chat's tile at its least
height; rows past the profile's grid measured with the cards a grid that
tall would show), so the pocket never comes down over the head, picks
the tiles in that room and renders the solver's cards at their spots
with each one's look, in the grid the board says (`render_in(cards,
spots, looks, more, board, ..)`; `ui::pocket::Board { chat, columns,
rows, keep_empty }` from `app::pocket::board_of`;
`app::pocket::Picked::looks` from the slot that chose it, its span the
tile's own, `app::pocket::icon_of` the module's icon). A card placed big
(two by two and more) or across the grid (three columns and more on one
row) also gets its module's blocks (`Module::card_more`, asked by `draw`
of those cards only).

- **Grid and density** (`layout::arrange_grid`, `layout::Cells`,
  `layout::Shape`): rows as tall as their tallest card of one row, the
  rows a tile of several rows covers as tall as the shortest card at
  least (88 points, 70 compact) and its last one taller if it needs
  more; a row no tile covers takes no room and the case ends at the
  rightmost tile, but a fixed grid keeps its empty rows (the shortest
  card's height) and its whole width; a hole in a row keeps its width,
  and the desktop shows through it: the pocket takes the mouse only over
  what it draws (`Shell::takes_mouse_at`, `layout::over`), so a click in
  a hole goes to what is under it. Comfortable columns of 196 points
  with 10 between, compact ones of 164 with 8, a compact card with 12 of
  padding and its figure in body type (`card::Look`). A card of two
  cells shows its figure a size up, unless a word of it would not fit
  (beside a ring): then a size down, as in one cell, so a word is never
  cut in two (`card::Rows::look`).
- **A card placed big or across** (`card::Look::holds_more`,
  `more::MoreView`): its module's read-only blocks (facts, gauges, a
  chart, shares, rows of a list without their buttons, lines of text;
  `module::more_from_panel` takes a panel's, without the rows the card
  reads already) in the room its cells leave under its texts (two by
  two) or beside them, its texts in its first cell (across, in columns
  of 170 points at least, a list, facts and a text in short pieces that
  go on in the next column, two gauges abreast only where both fit), as
  a panel draws them on `paper2`; whole lines only, a block that does
  not fit left out and the next one tried, a heading only with what it
  names (`more::fit`, pure); in columns they are shared out about evenly,
  never more columns than pieces. The card asks for them (`more::wanted`,
  `card::with_more`, counted too when the pocket measures the rows the
  screen holds): two by two its texts and its blocks whole (300 points at
  most), across the tallest column; a text block first drops the card's
  detail line (`app::pocket::draw`), which it reads in full. Each
  module's: the timer today's runs and the next one's length; Claude
  Code and Codex a gauge for each window and today's use; the note the
  lines after its first; the network its chart and rates (it reads no
  Wi-Fi name nor ping); the disk its figures (where the space goes would
  take a walk through the disk, which it never does);
  keep awake its state, its length and what a low battery does; the
  battery, your Mac, the agenda, the reminders and the clipboard (its
  three copies before the one it reads) their panel's.
- **A card's look** (`card::Look { compact, lead, icon, tint, span, hue }`): its
  figure first (title small over the reading in a title) or its words
  first (title big, reading as a small figure); the module's icon before
  its title (`app::pocket::icon_for`: the card's own, else its module's;
  on unless its slot turns it off, a card the pocket placed by itself
  included); its gauge in its tint, else its module's own colour
  (`app::pocket::hue_of`); its tint (`card::tint_token`, a theme role) on a dot before
  its title (a tone's dot wins), on its figure and its icon, always, in
  `card::tint_ink`: the role where it keeps 3:1 (the dot, the icon, a big
  figure) or 4.5:1 (a small one) on `paper`, else mixed toward `ink`
  until it does; never a fill. A switch card's `chosen` side stays as it was.
- **Position** (`layout::side`, `opening::place_beside`): above the head
  as always, or beside the creature's body on its left or right, its
  middle at the head's height, coming out of the body's side; a side
  asked for that cannot hold it gives the other side, then above;
  `Auto` above when there is room, else the roomier side.
- **The chat in the pocket** (`chat::ChatView`, `Board::chat`): a tile
  of the grid as a card is (two by two at least, its least height 145
  points a row, 125 compact, its rows growing when the cards beside it
  are shorter), a `paper` pebble with its label,
  a small "+" (a new conversation, `Conversation::afresh`; hidden
  before the first question, while the pocket is edited and where it
  does not fit) before "Big window" (the Talk place,
  `PocketHandlers::talk`), the
  last turns that fit whole (newest at the bottom; one too long shows
  its start), "Thinking...", the question waiting with Yes and No
  (`PocketHandlers::press`, `Signal::Reply`) and the field; a screen
  too small for its tile shows the Ask field instead; alone, "Hide" and
  "See all" under it as under the cards
  (`layout::has_footer`). It is built again only when the conversation, its words, its size
  or the density change. Asked from it, the pocket stays open and the
  answer is not said in the bubble (`Core::ask`,
  `Core::serve_requests`). A right-click or a Control-click on a turn
  opens a menu of one item, "Copy message" (`ui::pasteboard::copy_menu`:
  the whole turn, all of a long one shown by its start, on the general
  pasteboard; the panel never takes the keyboard for it). Without cards,
  the chat alone.
- **The keys** (`PocketWindow::escape`, `KeyPanel::set_on_key`): what no
  view takes reaches the panel: the arrows move the keyboard between
  the cards that take it (`module::pocket::step` over the spots, past a
  card that does not), onto the first card when none has it; Tab goes
  to the chat or the Ask field; `?` shows the keys over the whole case
  (`help::HelpView`, built as it shows, Tab only with a chat; a fade);
  Esc puts them away first, then closes a panel, then the pocket.
- **The field** (`views::ChatField`): see docs/design.md; it grows up to
  four lines and the pocket lays itself out again. Too narrow for the
  conversation's placeholder (a compact chat), it says it shorter, the
  first that fits: "Ask {name}", then "Ask" (`chat::Words::shorter`,
  `ChatField::set_placeholder_shorter`).

A card's sheet floats over the cards, the chat and "See all" alike,
which stay where they are under its veil; the card to open opens as the
pocket comes out.

**The edit mode** (`src/ui/pocket/edit/`): the pocket edited in place,
in its own window. The core opens it on the `creature` module's
`EDIT_MODE` input (`Value::Press`), which the tick takes before the
module: `Core::open_pocket(Opening::Edit)` puts the detail view away,
hands the window its `EditData` and `EditHandlers`
(`PocketWindow::begin_edit`), draws the pocket and shows it, and the
tiles and the creature shiver (`PocketWindow::shiver`,
`CreatureWindow::shiver`: a layer keyframe, no reaction). While it is
edited, `app::pocket::draw` picks the pocket as `How { editing: true }`
(every row kept, a card whose module is off and an empty choice as
ghosts, the chat kept at its place without the brain) and each render
hands the window `EditData` again (`PocketWindow::update_edit`: the
pocket, the solver's result, what the screen holds, the profile fitted
to it when the grid is bigger (`EditData::fitted`: what is drawn and
what the gestures place share their cells; the first gesture sends
`Fit` before itself), every card offered and every card any module can
offer, their shelves, icons, the access they ask and their main
switches). The window keeps the edit state (`edit::EditFrame`,
in two clear layers of the case, under and over the cards): the
undo session (`module::pocket::session`), the pop open (the picker, a
tile's bubble, the grid's popover, the keys; the picker drawn by the
pocket as a sheet, below), the "+" and the crown (`edit::cells`, pure). Every gesture is a `PocketEdit` applied in the
window at once and sent to the `creature` module (`EditHandlers::edit`);
the next gesture waits for the pocket drawn again (0.4 s at most), so
its places are the ones on screen. Undo (the bar's, Cmd-Z through
`KeyPanel`'s `undo:`) and "Put it all back" send `Restore`. The cards
stay live, their buttons off (`CardView::set_inert`), a shield over each
taking the click. Its rows are the ones the pocket shows outside the
edit mode: the bar and the tray do not cut a row, the case comes down
over the head for the time of it. The tick's guards: focus lost
(`PocketWindow::focus_lost`), a click on the creature or a lift of it
nudge it (`PocketWindow::nudge`) rather than put it away; a global
monitor of clicks in other apps nudges it at each one (once for a click
also seen as focus lost), except the click answering macOS's question
for an access a card put asked, after which the pocket takes the
keyboard back; the pocket's shortcut puts the keyboard on its grid
(`PocketWindow::focus_edit`), never on an inert card; Esc closes the keys, then a pop, then ends it, the pocket
staying out; Done ends it (the empty edges of a free grid given back,
`Trim`), and the window tells the core (`EDIT_MODE`, `Value::Set(false)`)
which draws the pocket as it shows; putting the pocket away (Hide, the
detail view) ends it first (`PocketWindow::hide`). It is announced once
the pocket shows, its name said (`PocketWindow::announce_edit`), and
the creature shivers when the tiles do (`CreatureWindow::shiver` after
the wait `PocketWindow::shiver` gives back).

Its entries: the creature's menu line "Edit the pocket" (the `creature`
module's `MenuItem` on `EDIT_POCKET`, the same key as `EDIT_MODE`, so the
tick takes it) and the button at the top of Settings › Pocket › Layout
(`EditorHandlers::begin`, which the core wires to that same input). No
long press, nothing in the pocket's footer.

Its hands (`edit::frame`'s `hands`, the pure parts in `edit::gesture`
and `edit::drag`): a tile's shield hands the pointer on from its press
(`EditSpot::set_drag`); past 3 points the tile lifts (1.04, 2 points up,
its view over the others) and follows the pointer, leaning against its
speed (3.5 degrees at most) and settling straight once it rests. Its
landings are worked out as it lifts (`gesture::landings`: every place
`place::push_place` finds room for the others) on the cells as drawn
(`gesture::CellMap`, the grid laid again with a probe in each cell);
the one nearest its middle is kept until another is clearly nearer
(`drag::nearest_landing`) and taken once it has been the nearest 0.1 s
(`drag::Dwell`, a timer when the pointer rests). A landing taken shows
the tiles where `push_place` sends them (`Preview`): the layout uses the
preview's places, and every tile whose frame moved goes there on an
additive spring (0.34 / 0.8) from where it was, the nearest first 40 ms
apart, its marks with it (`spring_moves`, keyed by the tile's id); a
hollow (`SpotLook::Hollow`, `drag::hollow_look`) sinks where it lands.
Let go, `Place` is sent and the preview is held until the core draws the
pocket again (`send_held`; a render of the pocket before it is set
aside, `EditFrame::update`); the tile settles on `spring.settle` with a
squash. Let go 28 points off the pocket, it goes home. The grip
(`SpotLook::Grip`, bottom right of each tile) asks for the span its
cells the pointer passes a third of make (`gesture::wanted_span`, one
column past or one row under a free grid while the screen holds it),
snapped to the sizes the tile may take (`place::snap`), shown as a
dashed outline with the others pushed (`place::resize`); let go,
`SizeOf`. A span with no room shakes once and is said. With Reduce
Motion: no lean, no squash, the moves short crossfades. While a gesture
is under way the pocket takes the mouse everywhere (so a hole does not
let the drag go) and a render keeps it.

The keys (`EditFrame::key`, from the window's `on_key` after `?`;
`gesture::act` decides, pure): the arrows move among the tiles and the
"+" (`step_spans` over both); Return opens a tile's bubble or a "+"'s
picker (the spot's own press); Space takes a tile (recorded once for
Undo), the arrows then move it (`Place`, the next place that way where
it can be put down), Space puts it down, Esc puts it back (the snapshot
of when it was taken); Shift and an arrow give the next size that way
(`gesture::next_size`, past the edge of a free grid by one, `SizeOf`);
Delete takes it out; Tab in the grid goes to the bar, anywhere else it
follows the window's loop (the bar, the pop open: a bubble and the
grid's popover take the keys on their first control); the arrows reach
the crown's "+" past the first row and the last column; F2 renames the
pocket in use.
VoiceOver hears each step (`speech::announce`: taken, moved to "row 2,
column 3", its size, put down, put back, no room). The bar's pills put a
pocket in use (`Activate`); "+ New" sends `AddProfile` and `Activate`
and opens the name box at once; a double click (or F2) writes a name in
a `TextBox` over its pill (Return or leaving saves `Rename`, Esc keeps
it). `examples/pocket_edit_snapshot.rs` draws it in its states, its
gestures posed through the same code (`EditPose::Lift`, `DragTo`,
`Drop`, `Grip`, `Keys`, `Rename`).

**The pocket's pages** (`src/ui/pocket_editor/`): the three pages of
Settings › Pocket, which the core draws itself. The `creature` module
names one part on each of the group's pages
(`Control::Pane(CorePane::Pocket(part))`, `module::PocketPage`); the
Settings page owns the `PocketEditor` view and puts it under the page's
heading, showing that part alone (`PocketEditor::show_part`; a page
changed starts with nothing chosen) (`SettingsPage::pocket_editor`,
`select_pane`, `core_pane`). The page lends it its sheet and its links
(`PageHooks`: `choose` opens a choice's options in the page's sheet,
`follow` goes to another page). After each render of
the page, and when the cards change while it shows, the core fills it
(`Core::render_pocket_editor`) with `EditorData`: the pocket, every card
offered now in pocket order (`app::pocket::offers`), every module's
catalogue with its name and whether it is on
(`module::pocket::available`, in pocket order), whether a conversation
is held and lets the shortcut ask, whether another app holds the keys,
the grid the screen holds for the profile edited, counted as the pocket
counts it (`app::pocket::screen_room`: `PocketWindow::room` in that
profile's look, then `room_held`: the page says what the pocket draws),
and its words (`pocket_editor::Words`, read
once from `core.editor.*`). Every change is a `PocketEdit` the core
posts to the `creature` module as `Signal::Module`, applied by the page
at once too, so it follows without waiting for the next render; the
switch of the shortcut opening the Ask field goes to the module holding
the conversation (`EditorHandlers::ask`, on its
`Conversation::shortcut_switch` key). A choice of the pages is one row
showing its value (`Piece::Choice`, under its title when the value is
long), its options stacked in the sheet with their drawings
(`options.rs`, `schematic.rs`).

- **Layout**: "Edit the pocket" first (the pocket itself is edited in
  place, in its edit mode), then how the pocket comes out: density,
  where it opens, the Ask field (with the brain on, with the cards while
  no chat is placed).
- **Pockets**: each pocket in small (`vignette.rs`: its grid of cells,
  the one in use within an `accent` ring, a radio button), New (a copy
  of the one in use, made the one in use), Rename (the name box under
  the buttons, saved by Return or leaving it), Reset, Delete. Following
  the Focus stays off the page: nothing tells which Focus is on. A name
  being typed is saved before any other change (`Inner::end_typing`).
- **Shortcut**: its switch, its keys typed anew in a recorder
  (`recorder.rs`: two of Control, Option and Command with a letter, a
  digit or Space, as `Keys::valid` says; Esc keeps the old ones), whether
  it opens the Ask field (the brain's own setting, drawn here), the card
  the pocket opens on.

The pocket is a key panel holding only its cards and a "See all" pebble
(which opens the detail view), with the Edit pencil beside it
(`PocketWindow::set_edit`: it posts the edit mode's own key, as the
creature menu's "Edit the pocket" does; `layout::footer_row` places it,
"Hide" giving way first on a narrow row), and the Ask field on its own pebble above
them while a module holds a conversation and the profile in use shows the
field (a `ChatField` that sends on Return), or the chat as above:
the cards at the spots the core placed them in, columns of 196 points
(`src/ui/pocket/layout.rs`, pure), rows as tall as their tallest card;
without spots, two columns, an odd last card across both, a lone card in
one column. While the pocket is out, a card never gets shorter
(`layout::steady`, by card and width, forgotten each time it comes out),
and its reading and detail use tabular figures, their lines broken as if
every digit were a zero: a rate or a countdown that changes at each tick
never moves the cards. A card
(`src/ui/pocket/card.rs`) is a floating `paper` pebble, as the menu: its
title in a label, its reading in a title, its detail in small text, each
wrapped between words to the card's width and never cut
(`src/ui/pocket/text.rs`, the wrapping pure, its lines balanced), a dot before the title for
`Notice` (`loop`) and `Active` (`accent`, the card on its accent shadow
too). Its buttons are small pebbles under the text, the titled ones from
the left and the icons at the right end (on a row of their own when the
two do not fit side by side, `card::button_places`, pure); VoiceOver reads
such a card as one group (title, reading, detail) and each button as its
own control. A card whose module has a panel opens it in place: the same
clear view as a switch's takes the click (anywhere but on its buttons),
Space, Return and VoiceOver's press, reads as a button with its words and
the hint "Opens it here", lifts on hover and shrinks while pressed. A card
with neither a panel nor a button does nothing on a click. A card whose
action is a `Switch` is the switch: a clear view over it
(`src/ui/pocket/switch.rs`) takes the click, Space, Return and VoiceOver's
press, and reads as a switch with its words and its value (VoiceOver told
when they change); off, it looks like any other card (no mark, the same
shadow), so it draws no eye of its own. A turn shows at once
(`src/ui/pocket/flip.rs`, pure: the fill spreading from the click, the
pop, the dot at the end of the title's line, the shadow's color) and is
sent as `Value::Set`; if the module has not said so by the end of the
motion, the card turns back. The cards come out of the creature's head on
the habitat's emergence springs, nearest first, 35 ms apart, and go back
in the farthest first, 18 ms apart and 90 ms at most (a 120 ms fade with
Reduce Motion). A figure a press of a card's buttons changed rolls in the
way it went (`ui::design::flourish`, which holds the windows' small
rewards, pure, played as keyframes; `delight_reel` draws them). A new render of the same
shapes (module, key, kinds of actions, whether it opens a panel) updates
the cards in place (the buttons' titles, icons and spoken words too: the
timer's Start turned Stop, a new language), so a card just turned keeps
moving; a card whose lines change lays the pocket out again. Esc, focus
loss and a second click close it, through the same signals as the detail
view; clicks outside its cards go through.

**A card's panel** (`src/ui/pocket/panel.rs`, its motion and where it
goes in `src/ui/pocket/grow.rs`, pure): the module's `Panel` drawn as a
sheet floating over the pocket, in the pocket's own window. The sheet
has its own size, the module's `Panel::size` (`SheetSize`: a width and a
height in points, each `None` for the default, two columns wide and as
tall as its blocks need); `grow::sheet_frame` puts it on the screen
centred on its card, from the card's bottom up (away from the creature
under the pocket), moved down to fit under the top of the screen but
never below the pocket, as wide and tall as the screen allows. Before it
grows (`Shell::fit_sheet`, as the pocket is placed, never while the
motion runs), the window grows once to hold it and its shadow
(`grow::holding`), within the screen's visible frame (the sheet keeps
room for its shadow in it), the cards left where they are on the screen:
the pocket never changes size or place for a sheet. The window stays
that size while the pocket shows (`Shell::arrange` keeps a window the
pocket fits in), so closing never moves it and the cards in one go, and
`KeyPanel` never lets macOS move it (`constrainFrameRect:toScreen:`
returns the frame as placed). A pebble grows on a
spring from the card's frame to the sheet's, carrying the card's texts
(`CardView::ghost`) in its corner until they fade into the panel's, laid
out once at the sheet's size and clipped by the pebble as it grows, each
frame on the screen's pixels (`grow::snap`) and the motion over once
within a tenth of a point of its end (`grow::length`, `grow::LANDED`):
its last frame is its end, open or closed, while a veil comes over the
pocket to 32 % black, in the shapes of what it shows (each pebble's own
outline: the desktop between them stays clear). A clear view over the
pocket under the veil takes its clicks: a click there closes the sheet
(`grow::hit`); around the sheet and the pocket, clicks go through, so a
click elsewhere closes the pocket and its sheet at once, and the pocket
opens on its cards next time. When the screen is too short for the
sheet, its blocks scroll inside, what shows
whole down to a row, a line of meters or an app of a share list
(`MetersBlock::line_ends`, `SharesBlock::line_ends`) and the top of what
comes next peeking out under it, cut by the panel's edge, a heading
next with the top of what it names: there is more below). A
header holds a back chevron ("Back to the cards"), the module's name and
a small "Settings" link at its end: `PocketHandlers::settings` posts
`Signal::OpenSettingsOf`, and the core opens the detail view on that
module's first entry (`SettingsPage::select_module`); it is the only way
from a card to Settings. The blocks scroll inside when long. The back
chevron or Esc (`PocketWindow::escape`, asked by the core before it
closes the pocket) close it the same way back; with Reduce Motion the
veil comes over the pocket, then the sheet fades in, in place. The keyboard goes into the
panel (its editor, else its first button when the keyboard opened it, or
the back chevron when there is none) and back to the card when it
closes; an editor gives it up before the panel goes, however it goes, so
what was typed is saved. Open, the cards stay under the veil and the
panel is a group named after the module to VoiceOver. A new render updates the open
panel in place (the timer's figure each second, an editor never while it
is being written), and its frame follows a new height; a list made anew
gives the keyboard back about where it was. When its module has no panel
any more it closes at once, and the pocket always opens on its cards.

**The picker's sheet** (`src/ui/pocket/edit/picker.rs`): what to put at
a "+" of the edit mode is a sheet too, through the same `Opened` (it
holds a card's panel or the picker, `Holds`), its veil, its shield, its
motion and the window grown for it. The edit frame keeps the picker
while its pop is one (`EditFrame::picker`) and draws nothing of it in
the case; each layout of the pocket edited follows it
(`Shell::sync_picker`): opened out of the "+" it is open on
(`EditFrame::picker_from`; `grow::pose_from_place`: the pebble fades in
as it leaves the "+" and out as it lands back, no texts to carry),
closed back into it once the frame lets it go (a pick, Esc, its close
pebble, a click on the veiled pocket, which calls
`EditFrame::set_pop(None)`), gone at once when the edit mode ends. Its
veil covers the tray and the bar (`EditFrame::veiled`). Its size: 588
points wide, as tall as every tile with no search (typing never resizes
it), 600 at most (`PickerView::fitted`), past that its tiles scroll. It
holds the search and the tiles under their headings (`picker::groups`,
pure: the places, then each shelf), three across, a row as tall as its
tallest tile (`picker::arrange`, pure); a tile (`SpotLook::Pick`, from
`picker::tile`) is its module's icon on a chip, its title, then what it
reads now, or what putting it sets off; a card in the pocket already
(`Entry::held`) is flat, "In the pocket" under its title with a check,
then "Moves here". The search box offers the arrows and Return to it
first (`TextBox::set_keys`, Left and Right too): Up and Down go by rows,
each group starting its own, Left and Right in reading order, past a
tile that cannot be picked (`picker::step`, pure); a key reaching the
window while it is open is its (`PickerView::window_key`), never the
pocket's under the veil; as it closes, the keyboard goes back to the
"+" it came out of when the keys opened it (`EditFrame::keys_back`).

**The window**: "See all" in the pocket, the creature menu's Settings or
Cmd+, open the detail view above the creature's head (`src/ui/detail/`).
It has three parts, kept apart so each can change alone:

- **Flow** (`src/ui/detail/flow.rs`, pure): the places the view holds:
  `Place::Talk` while a module holds a conversation
  (`DetailWindow::set_places`), `Place::Settings` (on the page shown
  last) or `Place::Page(page)` (that page), `Place::Welcome` alone. The
  nav (`flow::lines`, `NavGroup`) is one column: every group with its
  icon (`flow::icon`: Wibble's the silhouette of the kind on the
  desktop, `Icon::kind`), and under the group shown, its pages; a group
  of one page (Talk, Services) is that page, a page reached by a link
  (the memories) selects its parent's line. Talk is the first group
  while it is a place; without it nothing else moves. A group opens on
  its first page (`flow::opens`); the arrows walk the pages in nav order
  across the groups (`flow::step`).
- **Skin** (`src/ui/terrarium/` on `src/ui/design/`): a terrarium of cut
  paper: the sky by the hour, the top band with the creature's name and the
  close pebble, the sheet across the case with the nav column on its left
  (`terrarium::nav`, `space::NAV_COLUMN` wide, a hairline after it; none
  over the welcome), the page beside it under its header for Talk (the
  settings' pages bring their own headings), a thin ground and the decor.
  A page chosen in the nav replaces the page shown at once, at its top: no
  crossfade, no scroll under the eyes. Tab goes through the nav and the
  page (the panel's key view loop is worked out from where they lie), Esc
  closes a choice's sheet, then goes back from a page reached in place,
  then closes the window. The window comes out of the creature's head
  and goes back in (or fades with Reduce Motion), and lets clicks through
  outside its case.
  It is a key panel, 860 by 620 points, fitted to the screen.
- **Habitat** (`src/ui/design/habitat/`): what a kind of creature brings to
  the window: its themes in light and dark (one per colour variant), its
  decor, how the window emerges, its fonts (`Fonts`: title, text and mono
  files and each role's weight, every habitat's registered at startup)
  and its forms (`Forms`: the pebbles' corners and how far they are cut
  flat, the case's corners, the shadows' depth, the ground line).
  `habitat::of(kind)` is the registry, `habitat::current()` the one on
  screen, `habitat::set_current(kind)` switches it (every palette listener
  redraws). The base reads type (`typography::Role::style`), corners
  (`Radii::of`), depth (`Elevation::shadow`), the case
  (`space::window_corners`, clipped by its corner radius when round, else
  by a mask) and the ground (`layout::hill`, `layout::ground_height`) from
  it, never from constants, and never names a creature itself. The
  jelly's is `habitat/jelly.rs` (its palette generated in
  `jelly_tokens.rs`), the caillou's `habitat/caillou.rs` (its palette
  generated by `scripts/caillou-tokens.py` in `caillou_tokens.rs`), the
  tiggy's `habitat/tiggy.rs` (its palette generated by
  `scripts/tiggy-tokens.py` in `tiggy_tokens.rs`), the melow's
  `habitat/melow.rs` (its palette generated by
  `scripts/melow-tokens.py` in `melow_tokens.rs`), the sprig's
  `habitat/sprig.rs` (its palette generated by `scripts/sprig-tokens.py`
  in `sprig_tokens.rs`). Two habitats may name
  a theme alike (the jelly's and the tiggy's Midnight): a theme is known
  by its habitat and its name. Only
  the welcome's drawing (`ui/welcome/art.rs`) draws each kind its own way.

The Settings page (`src/ui/settings_page/`) is drawn from data: the core
arranges every module's sections onto the pages of the groups in
registry order (`settings_page::arrange`, from `src/app/settings.rs`), and
the page shows one of them at a time across the whole width beside the
nav, which it feeds (`SettingsPage::nav`, `SettingsPage::page`, told
through `SettingsPage::set_changed`). A page: a back pebble when it is
reached in place (a service's page from its tile, back to Services; the
memories from Memory), its title as a heading, the line that says what
it is for (a service's permission; its icon on a chip beside the title and
its state's dot and words under the line, as its tile has them), the
problems of its
modules, then each section in turn: its title as a smaller heading when
the page holds several, its main switch alone on its card, and under it,
only while it is on, a card of the other controls (all of them on one
card without a main switch; off, only its links stay, so a service off
still leads to its card). The Services page is its tiles
(`settings_page::tile`) under their shelves' headings, two abreast: each
its icon on a chip, its name, its permission in words (on two lines when
it must, its row of tiles growing with it), a dot and the words of its
state, and "Turn on" while it is off (its main switch, sent from where it
is); a tile opens its service's page in place. A choice's row opens its
sheet (`settings_page::sheet`) over the page, under the row when there is
room, else above it, growing out of the row's value
(`flourish::grow_at`): choosing an option, a click outside or Esc
(`DetailView::escape`) closes it with a 0.14 s fade and the keyboard goes back to the row's
value; the page never scrolls under it. Esc on a page reached in place
goes back, the keyboard on the tile it came from. A fold's rows hide
until its line is pressed (its chevron turning down); a link's chevron
shows its page. A page is known by its page (and its module on a
service's page), so the selection holds across renders and languages,
and falls back to the page it is reached from, else to the first page,
when it goes. The page first turns the sections into plain
entries and rows (pure, tested); a new render with the same shapes updates
the views in place, so a switch just flipped keeps sliding and a text box
keeps its focus, and flipping the main switch only builds the options card
again. An entry whose section names a pane the core draws
(`Control::Pane`) shows that view under its heading instead of the
cards. A choice of three options or more, the theme swatches and a text
box of several lines (a note: Shift and Return add a line) go under their
title; a text box of one line (the name) sits at the row's end while the
row keeps it whole, else under its title too. A `Press` right after
a `Say` joins that note, which then states something in `ink`: its lone
button filled, the buttons at its end when every note's buttons on the
card fit there, else under it. A `State` is a titled row whose buttons
always go under it: its title alone is strong, so what it explains may
run on a few lines.

**The window's touches** (docs/design.md, "The window's touches") are
pure curves in `settings_page::touches` (the breath, the blink, a waiting
dot's disc, the shared screen's fade, a row's bubble, a tile's turn), sampled once when a motion starts and played by Core
Animation through `design::keyframes` (which the pocket's switch card
uses too); none computes anything frame by frame. The views: the kind's
portrait on Looks (`settings_page::portrait`, beside the kinds), the
shared screen (`settings_page::scene`), a reaction's bubble over its row
(`settings_page::bubble`, a view that only hears the pointer), and the
tiles' and the service page's state dot (`settings_page::tile`,
`StateDot`). The two loops (the breath, a waiting dot) run only while their view
is in a window, and follow Reduce Motion (`touches::Looping`); with it on,
nothing plays. Each view has a `pose` for the snapshots, which draw the
model layers and not what Core Animation plays.

The right-click menu (`src/ui/creature_menu/`) is drawn too: a sheet of
rows beside the creature, with submenus, driven by the pointer and the
keyboard. Its content comes from `src/app/menu.rs`, grouped by what the
user wants to do, a gap between groups: talking (`MenuPlace::Talk`); Play
(its kind's toys) and the tools (`MenuPlace::Tools`: the timer, what it
holds, keeping the Mac awake, in that order; a module with several rows
there makes a submenu named after it); Hide (how, `Setup::hide_whole`,
then how long; "Come back" while it hides) and its states
(`MenuPlace::Itself`: staying calm); the pocket (`MenuPlace::Pocket`) and
Settings; "More" (`MenuPlace::More`: screenshots, history, updates, a
report) and Quit. The `creature` module's items are "Edit the pocket" and
"Visible in screenshots", a check the privacy switch's choice the other
way round (`in_screenshots`, one setting); the `focus` module's, Stay
calm (no longer on a Settings page: the menu is its only place).
The sheet is as wide as its longest row, 336 points at most. The app's menu
bar menus (`src/ui/main_menu.rs`) never show but give Cmd+, Cmd+N (a new
conversation), Cmd+Q, Cmd+W, Esc and the Edit keys to a Wibble panel
that has the keyboard.

**The menu bar icon** (`src/app/menu_bar.rs`, `src/ui/status_item.rs`):
while `Setup::menu_bar` is on (the default; the `creature` module's
switch on General › Startup), an `NSStatusItem` whose image is the
silhouette of the kind on the desktop (`Icon::kind`) as a template
image, tinted by macOS for a light or a dark bar. Its menu is plain data
(`menu_bar::entries`, pure): Hide and "Sleep for an hour" while the
wibble is out, Show while it hides, the pocket, Settings, the `updates`
module's "Check for updates…" when it offers one, Quit; "Back to the
welcome" alone while the welcome runs or the wibble is on its way in.
Each row only posts a signal that already exists (`Signal::Hide` until
called or for an hour, `ComeBack`, `Summon`, `OpenDetail`, `Module`,
`Quit`). The core tends it once a tick (`Core::tend_menu_bar`): there or
gone as the setup says, and there anyway while the wibble hides
completely at the user's asking (`menu_bar::icon_shown`: the way to call
it back), and written again only when the kind, where the
wibble is, or the words changed.

**Hiding** (`src/app/hiding.rs`, docs/creature.md "Hiding"): the
creature menu's "Hide for a while" submenu (for 15 minutes, an hour,
until called; "Come back" while it hides) and the pocket's "Hide" pebble
(`PocketWindow::set_hide`, left of "See all" when both fit) post
`Signal::Hide`; the core closes the pocket, the detail view and the
bubble, and the behaviour hides at the nearest edge (a closed side within
a meter, else the bottom). A drop pushed past a closed edge hides there
too (the behaviour's own). While it hides, the tick cuts the body window
at that edge of the visible frame (`hiding::cut_at`: never over the Dock
or past the side), keeps its display the one it peeks at
(`Creature::home_point`), shows no spill, glance or bubble, and sets the
window's opacity (Reduce Motion fades). A click on the peek, "Come back"
or the pocket's shortcut (`Core::summon`, first) call it back; the
`HideTimer` (pure) calls it back after the setting's time on a clock that
counts sleep, waiting for a call or a Focus to end. A call or a screen
share hides it too, and so does a game: while a module holds
`Stance::Out` or `Stance::Gone` (the calls module; the games module, `Gone`
by default, `Out` when told to wait at the edge), `Core::tend_call` asks
`hiding::ForCall` (pure) each tick, which says to leave once nothing of
Wibble's is being read (Settings, the welcome), to come back when the
stance is let go, and nothing when the user hid it or called it back
meanwhile. With `Gone` held, once the hide it sent is tucked at its edge
(`hiding::vanishes`, pure), `Core::animate` orders the body window out
and shows no toy: no peek, no click caught, no frame drawn, the pointer
not seen, the tick at its slowest (nothing seen); the window is shown
afresh as it comes back, which is seen.

## 6. Privacy, safe boot, environment, files

- **Shield**: every Wibble window (the four creature windows, the menu,
  the pocket, the speech bubble and the detail view) is set to
  `NSWindowSharingType::None` while "Hidden from screenshots and screen
  sharing" is on, and `ReadOnly` while it is off, which is the default
  for a new install (a choice saved stays as saved; the creature menu's
  "Visible in screenshots" is the same choice). Until the first setup,
  the windows stay hidden. It is a request to macOS, not a promise: what
  must hold while the screen is shared is done by Wibble itself (the
  `Out` stance during a call, the clipboard's dots, `Control::Secret`).
  One choice (`ui::privacy::set_hidden`, kept by the core from the
  setup) that every window reads as it is made (`floating::dress` calls
  `privacy::follow`), so a window made after the choice changed follows
  it; the windows already shown are told by `app::setup`.
- **Safe boot**: with `WIBBLE_SAFE_BOOT=1` no module starts a watcher and
  none asks for a permission; the creature lives as usual and settings are
  still read and written. Integration tests and examples call
  `safe_boot::force()` instead of setting the variable.
- **Environment variables**, all read through `src/env.rs`:

  | Variable | Effect |
  |---|---|
  | `WIBBLE_SAFE_BOOT` | no watcher, no permission prompt |
  | `WIBBLE_SUPPORT_DIR` | the folder for Wibble's files instead of `~/Library/Application Support/Wibble` |
  | `WIBBLE_LANG` | `en` or `fr`, over the system language and the setting |
  | `WIBBLE_SIZE` | size factor (0.5 to 3), over the saved size |
  | `WIBBLE_QUALITY` | `battery`, `balanced` or `effects`, over the saved quality |
  | `WIBBLE_THERMAL` | `serious` or `critical`: as on a Mac that runs hot |
  | `WIBBLE_CREATURE` | another GLB for the jelly |
  | `WIBBLE_AWAY_MINUTES` | minutes without input before the user counts as away |
  | `WIBBLE_FFMPEG`, `WIBBLE_PROBE`, `WIBBLE_PROBE_DARK` | the examples' dev tools |
  | `WIBBLE_SIGN_IDENTITY` | the signing identity for `scripts/bundle.sh` |
  | `WIBBLE_RELEASE` | `1`: `scripts/bundle.sh` builds the app to distribute (`docs/releasing.md`) |

- **Files written**: its log in `~/Library/Logs/Wibble` (section 10;
  the app only, never a test or an example); `shelf.json` and `shelf/` in the support folder
  while the `shelf` module holds something (`docs/modules/shelf.md`);
  `settings.json` in the support folder (the
  `creature` module writes the day of the first launch there at once,
  the welcome its progress under `welcome`, the move to Applications put
  off under `install`),
  created on the first write (an unreadable one is moved to `settings.unreadable.json`
  first); with the brain on, `memory.json` (what it remembers, kept as
  its Remember setting says, never a secret), `conversations.json` (the
  conversations, unless they are not to be kept) and the empty `brain/`
  folder Claude Code runs in; an
  API key as a Keychain generic password (service: the bundle id). The
  `focus` module reads, never writes, a `focus` file there.
  The `agents` module, on, keeps the quotas Claude Code answered in the
  support folder's `agents` folder, and writes nothing outside it until a
  click on its page: then its
  tap goes in `~/.local/share/wibble/statusline-tap`, what to undo and the
  quotas Claude Code hands the tap go in the support folder's `agents`
  folder, and in a plain local `~/.claude/settings.json` one value becomes
  a portable line around the user's command (a copy of the file kept next
  to it). A settings file that is a link or in a git work tree is never
  written: the page shows the line to paste. Remove puts the command back
  (`docs/modules/agents.md`). A run with `WIBBLE_SUPPORT_DIR` writes no tap.
  Sparkle, in a bundle that embeds it, keeps its own state in the app's
  user defaults and its downloads in the app's caches folder.
- **Network**: never a report, a crash or the log (section 10: the user
  copies the report and sends it by hand); the `updates` module's check, through Sparkle, to the
  appcast on wibble.pet (`docs/modules/updates.md`); and only
  while the brain is on, each question to the engine the user chose,
  and, with its page on view, a question to Ollama's server on this Mac
  itself (`localhost`: which models it holds; a model's download only at
  the user's click, fetched by Ollama) (`docs/modules/brain.md`); with
  the brain's "Search the web" on (off by default, Claude Code or an
  Anthropic key only), the words of up to three web searches a question,
  to Anthropic's web search, no page ever opened; with the `agents` module
  on (off by default) and its "Ask Claude Code its quotas", the Claude Code
  of this Mac, started now and then, checks its quotas with Anthropic
  (`docs/modules/agents.md`).

## 7. Room for later phases

Hooks already in place, and what each later phase adds without breaking a
module:

| Later | Hook already there | Planned addition |
|---|---|---|
| Module pages in the detail view | `detail::flow::Place`, the nav's groups and pages, a service's page in place, the header's status | `Place::Module(id)`, `Module::detail`, `Part::Detail` |
| More modules (battery, system, timer...) | the `Module` trait, `Page` and `Tile`, `TestHost`, strings per module, `sensing` | a folder under `src/modules/` and one registry line each |
| More panels (reminders, clipboard, agents) | `Module::panel`, `Block`, the pocket's panel | their rows and buttons as blocks |
| The brain's next senses and hands | `Host::survey`, `Host::act` after a confirmation, `Conversation::confirm`, the Talk place | the screen on demand and continuous reading (each with its own permission), MCP tools after a confirmation, suggestions of its own, the `agents` module watched |
| A screen share without a call noticed | `Stance::Out`, `Host::in_call`, `hiding::ForCall` | a module that can tell the screen is watched (macOS says so to no app without a permission today) |
| The pocket following the Focus | `Pocket::in_use`, `Profile::focus`, `Core::focus_name` | the Focus's name from the `focus` module, through a `Host` method |

## 8. The welcome

The first run (`src/app/welcome/`, its steps pure in `plan.rs`; its page
`src/ui/welcome/`, drawn from a `Screen` and sending back `Act`s as
`Signal::Welcome`). The core holds it in `Core::welcome` while it runs
and tends it once a tick (`Core::tend_welcome`): on a first launch
(`welcome::fresh`: no settings at all, read before any module saves) it
opens 1.2 s after launch from where the wibble will arrive (the bottom
middle of the pointer's screen), the wibble out of sight from the start;
run again it comes out of the wibble's head, which then burrows away. It
shows alone in the detail
view (`Place::Welcome`, no nav, the band on the sky showing the
creature's name as it is given). Steps: Hello (the egg hatches,
`ui::welcome::hatch`, pure poses sampled into keyframes, the last pose
at once with Reduce Motion or a click), Kind (only with two kinds or
more offered, `plan::Offer::kinds`: the `creature` module's `Control::Kinds`
as Settings show it, each kind's name and character; a pick goes to the
`creature` module's `kind`, and the page hatches that kind's egg again,
`Art::replay`, once it is on stage), Name, Address (French only: "Tu
ou vous ?", the `creature` module's `address` pick, each option with
the wibble's `welcome.address.line` said that way through
`Tr::with_as`; a welcome left there and opened again in English goes
on to Colour), Colour, Pocket (`plan::Pick`: three chips, Just the
wibble, Essentials, Everything, `plan::Chip`, the essentials chosen at
first; a switch per card of `plan::CARDS`, one per helper, each saying
the permission it will ask, and one for the tile for what matters now;
every card can go in, `plan::MOST` being all a pocket holds
(`Grid::MOST`), in `pocket::columns_for` columns (two up to four, three
up to nine, four up to sixteen, then five), which `Profile::holding`
lays out the same way; a Mac without a battery lists none,
`plan::listed`; a click on a card's icon or words flips its switch,
`Toggle::press`. The drawing, `Scene::Pocket` with
`Art::set_samples`, takes half the page's width there and shows a
pointer clicking the wibble and the pocket popping out of its head with
made-up readings; past six cards the pocket and the wibble shrink
together, `art::pocket_fit`, enough to fit and a little more for each
card, a card too small to read showing its blank lines. Left by its main button, each helper of `HELPERS` is
set on or off as its card is in or out (all on for Everything), one
whose permission is asked left to its step, and the profile in use
holds the cards picked, `welcome::chosen_pocket`. Run again, it starts
from the pocket in use and changes nothing until touched; a welcome
saved on the older Mode step resumes on it with the chip its mode
became), Brain (no brain now, or the brain as it is, first and chosen;
then the brain's own three, a local model, an API key, Claude Code, with
what this Mac has of Ollama and Claude Code by name only,
`brain::found_here`; chosen only, it reaches the brain when the step is
left by its main button: its switch on and its `engine` picked, as in
Settings; the pocket never turns it on; its drawing keeps the top left
quarter, the options the rest; a line under them only when something is
left to do), one
step per permission the cards picked need (`plan::Need`: the calendar and the
reminders asked through the `Gate`, their helper turned on once macOS
allows it on that step; the clipboard turned on by its button, macOS
asking as it reads; one line of why, its state saying what Wibble may do
in plain words, "Wibble can see your calendar", and **Open System
Settings** only where it helps: a refusal to change, or the clipboard
asked each time), Login (only where macOS can open this app at login,
read from the `login` module's switch: "Open at login" chosen on a first
welcome, as it is now when run again, `plan::login_first`; the choice
reaches the module, `login::OPEN`, only when the step is left by its
main button and only if it changes something, `plan::login_change`: a
step skipped or a welcome closed registers nothing), Tips. Each is skippable; its progress is saved under
`welcome` in `settings.json` at every step, so a welcome closed or quit
half-way opens again there at the next launch; finished or skipped it is
`done` and never shows again unless Settings' **Run the welcome again**
(a `Press` of the `creature` module the core also hears,
`welcome::AGAIN`). A Wibble updated from before has settings and no
`welcome`: it never sees it. While it shows, losing the keyboard (macOS's
question, System Settings) does not close the window: it steps down to
the usual window level (`DetailWindow::set_lowered`) until it is used
again or the pocket's shortcut brings it back; its close pebble, Esc or
Settings opened over it put it aside (`Core::pause_welcome`).
`examples/welcome_snapshot.rs` draws every step from `welcome::preview`.

While it runs the wibble is backstage (docs/creature.md, "Backstage and
arrival"): `Creature::go_backstage` keeps it out of sight at its spot
under the window (`Core::backstage_place`: the window's screen, its floor
taken as the ground, the spot followed each tick if the window moves to
another screen), deaf, untouchable (`CreatureWindow::set_touchable`) and
silent (`Core::stage_free`, no glance, no spill window, the cadence of an
unseen window). Once a step, `welcome::peeks` (pure: when, which edge,
where along it, clear of the case `DetailWindow::case_on_screen` by
16 pt, not after a key typed (`Act::Typing`), not while macOS asks) has it
peek (`Creature::peek_from`), its window cut at that edge
(`hiding::cut_at`, the top under the menu bar included). Finished or put
aside, `Core::arrive` starts its kind's entrance (`Creature::enter`,
`behavior::arrival_of`) to that spot; finished, once it is in
(`Creature::just_arrived`), its pocket opens by itself (when it holds a
tile) for `POCKET_SHOWS` (5 s; sooner if the user closes it, never shut
under an edit begun), then the core says `creature.welcome_pocket` (in the
kind's voice) as a welcome remark; with an empty pocket it says
`creature.welcome`, with the name and the register given, the one the `creature`
module left waiting at its first start dropped
(`Expression::drop_waiting_welcome`; put aside, it is said again with the
name given). The core's toys, hiding and the menu's hide wait while it is
backstage or on its way in. `examples/welcome_reel.rs` draws the peeks and
each kind's arrival.

On the last step (Tips) the real wibble stands on the drawing
(`welcome::stage`, pure: `Stage::next` from what it sees, a `Cue` for
the core). `WelcomePage::stage_on_screen` gives the drawing's feet and
box on screen (none on another step, with no drawing, or the window under
another app); once the wibble is all out of sight (a peek ducks first)
`Core::enter_stage` puts the ground on the drawing's feet, raises the
creature's windows one level over the welcome's
(`CreatureWindow::set_raised`), fades the drawing (`Art::set_live`) and
enters it from nowhere (`stage::entry_world`, open on every side). While
it stands there `Core::room` takes the drawing's floor and room
(`Core::stage_room`, `stage::room_on`: its sides walls), the window's
moves are followed (`Creature::shift_along`), no peek runs, and a click
on it opens its pocket (`Core::out_in_welcome`, the welcome kept over:
`welcome_keeps_window` does not lower it under its own pocket or menu,
and the pocket's edit mode opened from it leaves the welcome there).
Carried, it is out on the desktop (`Stage::Out`). Leaving the step it
fades out on the drawing (`Core::leave_stage`) and the backstage goes
on; finished or put aside there, `Core::arrive` lets it fade out first
(`Arriving::from_stage`) and `tend_arrival` starts its way in once it is
out of sight.

A kind chosen on the Kind step never swaps the way Settings do (a burrow,
the habitat, the way back up): the wibble is backstage, out of sight
already. `Core::kind_backstage` (each tick, from `tend_swap`) puts the
kind the setup asks for on stage in place, the windows taking its
habitat, once it is all out of sight (`Creature::is_away_backstage`: not
while it burrows away first on a welcome run again, nor in a peek, which
is asked to duck; `swap::in_place`), then `go_backstage` again for its
own reach at the edges. Many chosen in a row: the last one, once. The
welcome ending with one not in yet (a peek under way) puts it in at once
(`arrive`), so the one that comes is the one chosen, its own way.
`Core::want_kind` starts no swap while backstage.

## 9. Where the app runs from

`src/install.rs` says where the running app is (`Seat`, from the path of
its executable and whether its volume is read-only: `Loose` from the
checkout, `Installed` in an Applications folder, `DiskImage`,
`Translocated`, `Elsewhere`) and moves it: `move_to` copies the bundle
into an Applications folder beside its place and swaps it in by a rename
(an app already there stays whole until then and comes back if the swap
fails), `ditto` is the copy (its quarantine taken off), `relaunch` opens
the copy once this process has ended and ejects the disk image.

- **The offer** (`src/app/relocate.rs`): from a disk image or a
  translocated copy, once (`relocate::offers`, pure), `app::run` asks
  before the core exists, in a plain macOS alert (`ui::alert`): from
  there Wibble cannot update itself nor open at login. A yes that works
  ends the process before anything is started or saved; "Not now" is
  saved under `install` once the modules have started (so a first launch
  still reads as one), and the `updates` module's page keeps a row about
  it whose button (`updates::MOVE`) asks the core for the offer again
  (`Host::show(Sheet::Move)`). Only a "Not now" is remembered: a move
  that failed is offered again at the next launch. A downloaded image is
  in quarantine, so macOS runs the app on it from a translocated copy:
  `install::image_of` finds the image behind that copy (what the copy is
  mounted from), so the alert still speaks of the disk image and the
  image is ejected after the move.
- **Opening at login** (`src/modules/login/`): `SMAppService.mainApp`
  behind a `Service` trait, the real one only for an `Installed` app on
  a plain launch (`service::allowed`): a test, an example, a safe boot or
  a run with its own support folder never reaches macOS's login items.

## 10. When it breaks

Nothing leaves the Mac by itself: a crash and the warnings stay in a
local log, and "Report a problem" shows a text the user copies.

- **The log** (`src/log.rs`): `app::run` starts it first (`log::start`:
  `~/Library/Logs/Wibble/wibble.log`, the support folder's `Logs` with
  `WIBBLE_SUPPORT_DIR`). A line per launch (version, macOS, the Mac's
  model, read by `sysctl`: `log::Mac`), the warnings (`log::warning!`
  prints `wibble: …` on stderr as `eprintln!` did and keeps the line: a
  line said again is counted, 500 a launch at most), `quit`. Past 256 KB
  the file becomes `wibble.1.log` (`log::append`). Every line is scrubbed
  as it is written (`log::scrub`: the home folder, another user's, a
  volume's name, an e-mail address, the account's name). A test or an
  example never starts it: its warnings are only printed.
- **A crash**: the panic hook (`log::hook`, the one already there runs
  after it) writes the thread, the place, the message (`log::hush`: on
  one line, without the text the standard library quotes nor what it
  cites between quotes, `log::unquote`, which a warning goes through
  too) and the first
  lines of the backtrace to the log and to a `crashed` file beside it,
  without taking the warnings' lock. `log::signals` notes the signals a
  process dies on in both files with what a handler may do (open, write,
  close), then raises it again with its default action (macOS's own
  crash report still comes; a signal sent from outside ends the app too).
  The next launch takes the `crashed` file once (`log::take_crash`): it
  becomes `last-crash`, kept until another crash replaces it, so a report
  written launches later still carries it (`log::last_crash`), and only
  the run right after says so (`log::crashed_last_run`). A log file that
  cannot be written does not lose it: the crash file is written and
  taken all the same, the hook and the handlers are in place.
- **The report** (`src/report.rs`, pure): `report::Facts` (ids, figures
  and choices among a list, never a text the user wrote) written down by
  `report::compose` and scrubbed once more. `report::ADDRESS` is the one
  place for where to send it (`None` until the project has an address).
- **The way in** (`src/modules/report/`): the `report` module's row in
  the creature's menu and on General › About sends `report::OPEN`, on
  which the module asks the core for the sheet (`Host::show(Sheet::Report)`,
  served after the round as `open_talk` is: `Core::open_report`,
  `src/app/report.rs`): it gathers the facts (the services on and off
  from every module's main switch, `app::report::services`), and shows the
  sheet (`src/ui/report_sheet.rs`: a floating window of its own in the
  middle of the creature's screen, which copies the text and shows the
  log in Finder by itself). After a crash the module says so once, in a
  bubble (`Remark::asked`), and keeps a line on its page until the report
  is opened. `examples/report_snapshot.rs` draws the sheet and the page.

## 11. Licences

The code is MIT (`LICENSE`); the five wibbles, their scripts, renders and
voice texts, and the name are not (`ASSETS-LICENSE.md`).

- **The notices** (`THIRD-PARTY-NOTICES.txt`, written by
  `scripts/notices.py`, committed): the fonts, Sparkle, the Rust standard
  library and every crate linked in (`cargo metadata --offline`), with
  each licence text. `scripts/bundle.sh` checks it against the lockfile
  and copies it into `Contents/Resources` with `LICENSE.txt` and
  `ASSETS-LICENSE.md`.
- **In the app** (`src/modules/licences/`): the module compiles the
  notices in, reads their `COMPONENTS` part (`licences::components`) and
  lists it on `Page::Licences`, a page reached from About
  (`Page::parent`); its one button opens the bundled file through a
  closure it is made with (`ui::open::file` in the app, a recorder in the
  tests). Its tests hold the notices to `Cargo.lock` and to the fonts in
  `assets/fonts/`.
- **Not affiliated**: where Claude Code is offered (the brain's engines
  while none is chosen and once it is picked, the `agents` page), a line
  says Wibble is not Anthropic's (nor OpenAI's). The brain's engines are
  offered a local model first, then an API key, then Claude Code, each
  with what Wibble finds of it on this Mac. Turned on for the first time,
  nobody answers until one is chosen (`BrainPrefs::engine_set`), by the
  user or by Wibble from what works already (a local model whose Ollama
  is ready, a key saved): Claude Code is never the engine Wibble picks
  (settings saved with it keep it).
- **The icon** (`packaging/AppIcon.icns`, from `packaging/AppIcon.png` by
  `scripts/icon.sh`): drawn by `examples/app_icon.rs` from the wibbles'
  portraits; the jelly's face, chosen.
