# Report a problem

Module id `report` (`src/modules/report/`), with the log (`src/log.rs`),
the report's text (`src/report.rs`), the core's part (`src/app/report.rs`)
and the sheet (`src/ui/report_sheet.rs`).

## What it does

When something goes wrong, Wibble can say what a developer needs to place
the problem, and you send it yourself. **Report a problem…** in the
right-click menu, or Settings › General › About › **See the report**,
opens a small sheet in the middle of the screen with the whole report in
it, to read. Under it:

- **Copy the report** puts the text on the clipboard, to paste in a
  message;
- **Show the log in Finder** shows the file the last lines come from;
- **Close**, or Esc.

Wibble sends nothing: no network request is made for a report, a crash or
the log, ever. The sheet stays open while you paste in another app.

## What the report says

In English, whatever the language:

- Wibble's version; macOS's version and build, the Mac's model and
  processor family (`Mac14,2`, `aarch64`);
- where the app runs from (Applications, its disk image, a translocated
  copy, the checkout), and whether it is a safe boot;
- a few choices among a list: the kind of wibble, the language, the
  drawing quality, the size, hidden from captures or not, the menu bar
  icon or not;
- the services that are on and those that are off, by their ids
  (`agenda`, `timer`...);
- the last crash, whole (when, where, the message, the trace), whichever
  launch it was: it is kept until another crash replaces it;
- the last 60 lines of the log.

## What it never says

No name: not yours, not the Mac's, not the wibble's. No file's content, no
calendar or reminder title, nothing you copied, no note, no conversation,
no memory, no API key. The report is made of ids and figures only
(`report::Facts`), and both the log and the report are scrubbed as they
are written (`log::scrub`): your home folder shows as `~` (any other
`/Users/<name>` too), a volume's name as `…`, an e-mail address as
`<email>`, your account's short name as `<user>`.

A panic's message is written by code, and the standard library quotes the
text it failed on when a slice of a text goes wrong: that part is cut
(`log::hush`), a long quoted run too, and the message is kept on one line
of 200 letters at most. This is a best effort, which is why the report is
shown in full before anything is copied: read it.

## The log

`~/Library/Logs/Wibble/wibble.log` (with `WIBBLE_SUPPORT_DIR`, the `Logs`
folder in it). It holds:

- a line per launch: the date (UTC), Wibble's version, macOS, the Mac's
  model;
- the warnings Wibble prints on stderr (`log::warning!`: a setting that
  could not be saved, a renderer that fell back, Sparkle's state), one
  line each; a line said again and again is written once with its count,
  and a launch writes 500 warnings at most;
- `quit` when Wibble quits by itself;
- a crash (below).

Past 256 KB the file becomes `wibble.1.log`, replacing the one before:
two files, half a megabyte at most. The files are readable by your
account only. Only the app writes them: a test or an example prints its
warnings and writes nothing.

## After a crash

A panic writes, before anything else happens: the date, the version, the
Mac, the thread, the file and line, the message, and the first 60 lines
of the backtrace. A crash that is not a panic (a fault in a system
library, an Objective-C exception) is caught by a signal handler (illegal
instruction, trap, abort, arithmetic, bus error, bad access), which adds
`stopped on signal <n>` and raises the signal again with its own effect:
Wibble stops, and macOS still writes its own crash report in
`~/Library/Logs/DiagnosticReports`. Both also leave a small `crashed`
file beside the log.

At the next launch Wibble takes that file once: it becomes `last-crash`,
beside the log, which stays from launch to launch until another crash
replaces it. A report written days later still carries it whole, under
"Last crash", though the log's last 60 lines no longer reach it. It then
says so once, in a bubble, about 20 s after it started ("Something
tripped me up last time. “Report a problem”, in my menu, shows what."),
and the About page keeps a line about it until the report is opened or
Wibble quits. With "How it tells you" on the pebble or on nothing, there
is no bubble: the line on the page is all.

If Wibble crashes as it starts, the report cannot be opened: the trace is
in `~/Library/Logs/Wibble/last-crash` (or `crashed`, before the next
launch took it) and in `wibble.log`, to send by hand.

What a warning or a panic's message quotes may be yours (an error that
cites the value it could not read), so it is cut out before the line is
written: between double quotes only a path stays, between backticks only
a short run (`log::unquote`). The report is still shown whole before you
copy it: read it.

A force quit, a shutdown or a power cut is not a crash: nothing is said.

## Where to send it

To `hello@wibble.pet`, which the sheet names: you copy the report and
paste it in a mail to that address. Nothing is sent by Wibble. The address
is one constant, `report::ADDRESS` in `src/report.rs`; set to `None`, the
sheet would say to paste the report in a message to the person who gave
you Wibble instead.

## Settings

None.

## Safe boot

The same: the log is kept in a safe boot too (it is when one is asked to
run one). A run with `WIBBLE_SUPPORT_DIR` keeps its log in that folder.

## Permission

None.

## Looking at it

`cargo run --example report_snapshot -- [dir]` draws the sheet and the
About page from made-up facts and prints the reports.
