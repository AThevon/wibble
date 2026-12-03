# Development

## Toolchain

- A Mac with Apple Silicon, macOS 14 or later.
- Rust through `rustup`: `rust-toolchain.toml` pins the version (1.98.1,
  with `rustfmt` and `clippy`, target `aarch64-apple-darwin`), and `rustup`
  installs it on the first `cargo` command in the checkout.
- The Xcode Command Line Tools (`xcode-select --install`), for the linker
  and the system frameworks. Xcode itself is not needed: the Metal shaders
  in `src/render/shaders/` are compiled when the app starts.

## Build and run

```sh
cargo build                 # debug build
cargo run                   # run from the checkout
cargo run --release         # the speed of the real app
```

Run from the checkout, Wibble finds the creature in
`assets/creatures/jelly/`; bundled, in the app's `Resources/creatures/jelly/`.
It is an accessory app: no Dock icon and no menu bar of its own, only the
jelly on the desktop and its icon in the menu bar. Quit it from its right-click menu, or with Ctrl-C in the
terminal.

When it runs from a terminal, macOS asks the permissions it needs (the
Apple events of "Ask Music the tempo", Full Disk Access for the Focus) for
the terminal rather than for Wibble.

### Safe boot

```sh
WIBBLE_SAFE_BOOT=1 cargo run
```

No module starts a watcher (calls, music, apps, presence, Focus) and none
asks for a permission. The creature lives as usual and the Settings page
works. Settings are still read and written: add `WIBBLE_SUPPORT_DIR` to
keep them out of your real folder.

```sh
WIBBLE_SAFE_BOOT=1 WIBBLE_SUPPORT_DIR="$(mktemp -d)" cargo run
```

## Environment variables

All of them start with `WIBBLE_` and are read through `src/env.rs`.

| Variable | Read by | Effect |
|---|---|---|
| `WIBBLE_SAFE_BOOT` | `src/safe_boot.rs` | no watcher, no permission prompt (anything but empty, `0`, `false`, `no`, `off`) |
| `WIBBLE_NO_PROMPTS` | `src/safe_boot.rs` | a quiet Mac: nothing that makes macOS ask (calendars, reminders, Apple Events to Music, reading the clipboard), as the `no-prompts` file does; `WIBBLE_NO_EVENTKIT` is its older name |
| `WIBBLE_SUPPORT_DIR` | `src/paths.rs` | the folder for Wibble's files instead of `~/Library/Application Support/Wibble` |
| `WIBBLE_LANG` | `src/i18n/mod.rs` | `en` or `fr`, over the system language and the Language setting |
| `WIBBLE_SIZE` | `src/app/setup.rs` | size factor, 0.5 to 3, over the saved size |
| `WIBBLE_QUALITY` | `src/ui/creature_view.rs` | `battery`, `balanced` or `effects`, over the saved quality |
| `WIBBLE_THERMAL` | `src/ui/power.rs` | `serious` or `critical`: as on a Mac that runs hot (the frame rates of Saver; critical also takes its look) |
| `WIBBLE_WHOLE_POINTS` | `src/ui/creature_window.rs` | the moving creature's picture on whole points as its window is, without the fraction of a point drawn: to compare a walk with and without |
| `WIBBLE_CREATURE` | `src/creature/asset.rs` | the path of another GLB for the jelly |
| `WIBBLE_AWAY_MINUTES` | the presence module | minutes without input before you count as away (default 5; 0 never) |
| `WIBBLE_FFMPEG` | `jelly_reel`, `welcome_reel` | the `ffmpeg` to use |
| `WIBBLE_PROBE`, `WIBBLE_PROBE_DARK` | `render_jelly` | print the pixels at `x,y;x,y...` of each still, on the dark backdrop with `WIBBLE_PROBE_DARK` |
| `WIBBLE_SIGN_IDENTITY` | `scripts/bundle.sh` | the signing identity (ad hoc when unset, or `-`) |
| `WIBBLE_RELEASE` | `scripts/bundle.sh` | `1`: a build to distribute (`docs/releasing.md`) |

## Files

Besides its log (`~/Library/Logs/Wibble/wibble.log`, the app only:
`docs/modules/report.md`), Wibble writes one file: `settings.json` in its support folder
(`~/Library/Application Support/Wibble`, or `WIBBLE_SUPPORT_DIR`), created
on the first change. Each module keeps its own object in it. A file that is
not valid JSON is left alone until the next change, which moves it to
`settings.unreadable.json` first. The Focus module also reads a `focus`
file there (`docs/modules/focus.md`).

### A quiet dev Mac

Each rebuilt, ad hoc signed copy is a new app to macOS, so it asks again on its first launch: for
calendars and reminders, to control Music, to read what another app copied. On a Mac where copies are
rebuilt all day (and agents work at night with nobody to answer), make it quiet: an empty file named
`no-prompts` in the support folder (`touch ~/Library/Application\ Support/Wibble/no-prompts`, read at
launch; `no-eventkit` is its older name) keeps Wibble from all of these: Agenda and Reminders say they
need the app, Music's tempo and the clipboard history stay quiet. Delete the file to have them back.

## Examples

Each renders or checks something without launching the app. All but the
snapshots and `jelly_sources` use the built creature in
`assets/creatures/jelly/`.

| Command | What it does and writes |
|---|---|
| `cargo run --release --example render_jelly -- <out dir> [scale]` | the real creature through the Metal renderer, offscreen: poses from its clips (`pose_*.png`), each theme (`palette_*.png`) and quality, on light and dark backdrops, contact sheets (`contact_*.png`), and the GPU time per quality, printed (scale: pixels per point, 2 by default; without a folder, `wibble-render` in the current one) |
| `cargo run --release --example motion_dump -- [out dir] [per row]` | the motion engine over scripted scenes: a rough contact sheet (`motion_sheet.png`) and the poses as JSON lines (`motion_dump.jsonl`), in `target/motion_dump` by default |
| `cargo run --release --example jelly_reel -- <out dir> [shot,shot...] [--scale 1] [--size 0.6] [--fps 60]` | the reel (30 frames a second, or `--fps 60` for the website: twice the frames, the MP4 encoded at that rate): scripted scenes and the behaviour's own toys through the real pipeline, as PNG frames (`frames/<shot>/`), one MP4 per shot and theme (`<theme>/<shot>.mp4`) and `reel.json`; needs `ffmpeg` (or `WIBBLE_FFMPEG`), `magick` and `swift`, and stops at once without `ffmpeg`; `target/jelly_reel` by default; the shot `scenes` plays the kind's idle scenes one after another (`--kind`) |
| `cargo run --release --example jelly_live_check -- <out dir>` | the real creature window on screen for under a minute, driven by a script: drawn frames, click-through, drag and throw, the menu, a display crossing when there are two; prints each check, writes `report.json` and `frames/*.png` (each frame as drawn and as `*_debug.png` with the hit boxes), and exits with an error when a check fails |
| `cargo run --example design_snapshot` | the design system's board, one PNG per theme and mode, in `target/design-snapshots/` (or the folder given) |
| `cargo run --example report_snapshot -- [dir]` | "Report a problem" from made-up facts (nothing of this Mac is read, no log opened, nothing copied): the report's sheet with a short report and with the report of a run that crashed, light and dark, English and French, on three habitats, and Settings › General › About with its row, as it comes and after a crash; prints the reports; in `target/report-snapshots/` (or the folder given) |
| `cargo run --example licences_snapshot -- [dir]` | where the licences are said (nothing is opened, no engine asked): Settings › General › About with the row that leads there, the Licences page (what is Wibble's, the fonts, Sparkle, the crates by licence, the button to the full texts), and AI › Brain as it comes when turned on (a local model first) and with Claude Code picked; light in English, dark in French; prints the page's rows; in `target/licences-snapshots/` by default |
| `cargo run --release --example app_icon -- [dir]` | three directions for the app icon as 1024 px PNGs on Apple's icon grid, from the wibbles' portraits drawn by the real renderer, and `family.png`, the five side by side ("The app icon" below); in `target/app-icon/` by default |
| `cargo run --example startup_snapshot` | Settings › General › Startup in each state of the login item (off, on, waiting for approval, not found, from a disk image, from the checkout) and with the menu bar icon off, Updates from a disk image, the menu bar icon of each kind on a light and a dark bar; prints the menu bar's menu for each place the wibble can be |
| `cargo run --example surface_snapshot -- [dir]` | what a new user meets and what shows while the screen is shared, from made-up data: the pocket of a first launch (and of a Mac without a battery), Settings › Services with its Advanced heading, the Calls card with "Out of sight meanwhile", Privacy › Screenshots and screen sharing, the clipboard's panel kept from view, shown and during a call, an API key as it is pasted (dots), English and light, French and dark; prints the cards, the panel's rows and what the key field shows; in `target/surface-snapshots/` (or the folder given) |
| `cargo run --example window_snapshot` | the detail view on the Settings page in every theme, mode and sky phase, every entry of its list (light), the first of each group (dark), a few in French, a fixture page with main switches, the small screen, its opening frames, Reduce Motion, the pebbles over the creature and the right-click menu, in `target/window-snapshots/` (or the folder given); `menu` after the folder draws the right-click menu alone, in English and in French (`fr/`); `agents` the coding agents' page alone, in each look of its status line (ready, shared, connected, the old line), its folds open |
| `cargo run --example brain_snapshot` | what the brain shows, from made-up data (no engine is asked): the Talk place, the brain's and the memory's Settings for each engine, the pocket's Ask field and the speech bubble with an answer and with Yes and No, How it speaks (Customize off, on with its kind's voice, with a text of yours) and an answer with a list and emoji in the bubble and on Talk, light and dark, English and French, in `target/brain-snapshots/` (or the folder given); `voice` after the folder draws How it speaks and those answers alone |
| `cargo run --example start_snapshot -- [dir]` | the brain turned on for the first time, from a made-up Mac (this Mac is not looked at, no server asked, nothing opened, run or downloaded): AI › Brain with the three engines and what is "found" (still looking, nothing ready, Claude Code found and not picked, Ollama ready and picked, a key saved and picked), the guide to Ollama in each of its states (not found, closed, opening, its command alone, without the model, other models held, looked at again, downloading, its file checked, a download that broke, the disk full, a model unknown, ready), light and dark, English and French; and the chat's words when nobody is chosen or Ollama is missing, closed or without its model, in English, tu and vous; in `target/start-snapshots/` by default |
| `cargo run --example model_snapshot -- [dir]` | the model Claude Code answers with, on the brain's page of Settings, from made-up parts (no command looked for or run): before the brain is turned on, right after (the plan being read), Auto with each plan, the choices' sheet, one chosen, the wibble's warning before Opus or Fable in tu and in vous, a heavy one taken, light and dark, English and French, in `target/model-snapshots/` (or the folder given); `WIBBLE_KIND` draws another kind, the warning in its words |
| `cargo run --example account_snapshot -- [dir]` | the choice of Claude Code's account, on the brain's page of Settings, from made-up parts (a made-up home folder in the temporary folder, a made-up Claude Code; no command looked for or run, the real home folder never listed): the accounts being read, read, the row's sheet, another one picked, **Another folder…** with its field empty, a folder elsewhere and one that does not exist, Claude Code missing, light and dark, English and French, in `target/account-snapshots/` (or the folder given) |
| `cargo run --example pocket_editor_snapshot -- [dir] [live]` | the pocket's page of Settings (its miniature, a card chosen and moved by the keys, the keys' overlay, every block, the chat arrangements with the brain on and off), light and dark, English and French, a small screen; then `live-*`: options pressed on the page and a card moved by its keys, each change handed to the `creature` module and the pocket drawn from the setup it gives back by `app::pocket::draw`, as the app does; `live` after the folder for these only; in `target/pocket-editor-snapshots/` (or the folder given) |
| `cargo run --example monitor_snapshot -- [dir]` | the system module's live monitor (busy, calm, a very busy hot Mac without a battery, scrolled to its end, a small screen) and a pocket of every kind of card with its icon and gauge (comfortable, compact, words first and tinted), light and dark, English and French, from made-up readings, in `target/monitor-snapshots/` (or the folder given) |
| `cargo run --example watches_snapshot -- [dir]` | the watches' card (empty, with watches, with one that fired), its list, its list with what was told, the choice of a condition, a quota and a time of day being set, from the real module fed made-up readings, light and dark, in French (the quota form in English too), in `target/watches-snapshots/` (or the folder given); `WIBBLE_KIND=caillou` draws them in that kind's habitat |
| `cargo run --example pocket_atlas -- [dir]` | the pocket's atlas, by the core's own `app::pocket::draw` with the real jelly under it: every way the pocket is laid out (empty, one to twelve cards, the first four pockets, compact, wide and tall cards, looks, no filling, a limit, the place for what matters now, a small screen, beside the wibble, the Ask field, each chat arrangement, a panel open, the keys) in `layouts/`, and every card in each state and look, the chat, the footer and every panel in `cards/`, French and light (a few dark, `WIBBLE_LANG=en` for English), with `index.json`, in `target/pocket-atlas/` (or the folder given) |
| `cargo run --example voice_sampler -- [--kinds jelly,melow] [--address tu\|vous] [--flair discreet\|marked] [--lang fr\|en] [--situations S1,S3]` | asks the brain chosen in Settings, for real (over the network, and the Keychain may ask for the key), each of the eight reference situations (`brain::voice::SITUATIONS`) in each kind's voice, as the brain asks, and prints every answer under that kind's reference line; it reads `settings.json`, never writes it |
| `cargo run --release --example brain_bench -- [--only spoil,stale-note] [--out report.md] [--list]` | asks the brain chosen in Settings, for real (over the network, with your plan or your key), a few questions that once went wrong (`brain::bench::CASES`: a game out after its training, an old note, the city, the day, the model, a watch, a title written by someone else...), each built as the brain builds its own with its own memory and turns, and flags the signs of a bad answer; prints a line a case and writes the report in Markdown (in the temporary folder by default); `--list` lists the cases and asks nothing. It reads `settings.json`, never writes it, nor the memory or the conversations. Run it after a change to the brain's prompt |
| `cargo run --release --example kind_swap_snapshot -- [dir]` | another kind of wibble chosen in Settings in one window that stays open, the name's box holding the keyboard at each click: Wibble > Looks before, right after each click (the new kind's portrait and line, the old habitat) and once the new kind is in (its habitat), light and dark, in `target/kind-swap-snapshots/` (or the folder given) |
| `cargo run --example jelly_sources -- [seconds]` | one reading of each source the modules watch on this Mac, printed; listens to the music players' notices for that long (5 s by default) |

`window_snapshot` and `pocket_editor_snapshot` force a safe boot and `design_snapshot` starts no
module: neither starts a watcher or asks a permission. `jelly_sources` reads
this Mac's sources once, the way the modules do, without asking any
permission.

## Tests

```sh
cargo test
```

- Unit tests sit beside the code (`tests.rs` files and `#[cfg(test)]`
  modules); the pure parts (behaviour, settings, stances, cadence, touch,
  flow, strings, display geometry) are tested without AppKit.
- Integration tests: `tests/live_loop_allocations.rs` (what one tick of the
  live loop allocates) and `tests/modules_headless.rs` (every module
  started on a test host, in a safe boot). `tests/kind_swap.rs` runs on the
  main thread without the test harness (it reads `cargo test`'s filter
  itself and skips where there is no screen), with the real Settings page:
  Looks clicked in the nav while Talk's field has the keyboard does not
  hand it to the name's box (for this the window is on screen for an
  instant, see-through and never key), and another kind chosen while the
  name's box has the keyboard, the portrait and the selected line follow.
- `tests/crash_log.rs` starts the log as the app does, in a folder of
  its own: a launch's line, a warning kept scrubbed, a panic's trace
  written before it unwinds, and the signal handler on a signal that
  kills nothing (it raises again what it caught, so the test uses one
  macOS ignores by default).
- The render tests skip themselves on a machine without a Metal device.
- Four tests are ignored by default, each with its reason. One measures
  wall-clock time; run it alone:
  `cargo test --release an_update_is_fast -- --ignored --nocapture`. Three
  print what this Mac says, to run by hand: `print_the_devices_now` (Core
  Audio and Core Media I/O), `print_the_idle_time_now`, and
  `print_the_tempo_now`, which asks Music and so may bring up the
  Automation prompt.

Before a pull request:

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

The CI (`.github/workflows/ci.yml`) runs the same three, then
`scripts/sparkle.sh`, `scripts/bundle.sh` and `scripts/release.sh
--dry-run`, on Apple Silicon.

## Bundling and signing

```sh
scripts/sparkle.sh            # once: Sparkle, the update framework, in vendor/
scripts/bundle.sh             # target/release/Wibble.app
scripts/bundle.sh --install   # and copies it to ~/Applications/Wibble.app
scripts/dmg.sh                # dist/Wibble-<version>.dmg
```

`scripts/bundle.sh` makes a release build (arm64 only), fills
`packaging/Info.plist` (the version from `Cargo.toml`, the build number
from the commit count, the short commit hash), copies the creature's files,
the English and French `InfoPlist.strings`, the icon
(`packaging/AppIcon.icns`, below) and the licences
(`THIRD-PARTY-NOTICES.txt`, which it checks against the lockfile first:
`docs/modules/licences.md`; `LICENSE.txt`, `ASSETS-LICENSE.md`), embeds
`Sparkle.framework` in `Contents/Frameworks` when `scripts/sparkle.sh`
fetched it (without it, the app cannot update itself, and says so in
Settings › General › Updates), and signs the app inside out with the
hardened runtime and `packaging/Wibble.entitlements`: ad hoc, or with the
identity `WIBBLE_SIGN_IDENTITY` names, with a secure timestamp. On a dev Mac, put the hash of one
Apple Development identity (`security find-identity -v -p codesigning`) in
`.dev-sign-identity` at the root of the checkout (not in git): every dev
build is then signed with it, so macOS sees the same app from one build to
the next and keeps the permissions it gave (calendars, reminders, Apple
Events), where an ad hoc build asks again each time. The first build may
ask once for the keychain's leave to sign: Always Allow. A release
(`WIBBLE_RELEASE=1`, `docs/releasing.md`) finds the Developer ID by itself
and refuses to build without one, without Sparkle or with the placeholder
update key. It checks that the bundle id in
`src/paths.rs` (`BUNDLE_ID`, `pet.wibble.app`) and the one in the
plist agree. `--install` refuses to replace an app at
`~/Applications/Wibble.app` whose bundle id is another.

To run the bundle with its output in your terminal and a support folder of
its own, start its executable directly (`open` passes neither):

```sh
WIBBLE_SUPPORT_DIR="$(mktemp -d)" target/release/Wibble.app/Contents/MacOS/wibble
```

## The app icon

`packaging/AppIcon.icns` is the icon `scripts/bundle.sh` puts in the app
(`CFBundleIconFile` in `packaging/Info.plist`), made from
`packaging/AppIcon.png`, a 1024 px PNG, by `scripts/icon.sh` (`sips` and
`iconutil`: 16 to 512 points, at 1x and 2x). Both files are committed.

The PNG is drawn by the engine, from the wibbles' own portraits:

```sh
cargo run --release --example app_icon -- <dir>
```

writes three directions on Apple's macOS icon grid (a rounded square of
824 px in 1024, a soft shadow): `icon-1-jelly-close-up.png` (the jelly's
face on its habitat's sky), `icon-2-five-peeking.png` (the five wibbles
from the bottom edge) and `icon-3-peeking-over.png` (the jelly peeking
over the square's top edge). The icon in the repository is the first,
the one chosen. To take another, or any 1024 px PNG:

```sh
scripts/icon.sh <dir>/icon-2-five-peeking.png   # replaces AppIcon.png and AppIcon.icns
```

then commit both. The same example writes `family.png`, the five side by
side: the README's picture (`docs/images/wibbles.png`).

## The screen-capture check

Every Wibble window is excluded from screen capture while Settings ›
Privacy › "Hidden from screenshots and screen sharing" is on (off by
default for a new install; the menu's "Visible in screenshots" unchecked
is the same). To check
it on your Mac: with the jelly on screen, take a screenshot (Cmd+Shift+5)
and a short QuickTime screen recording; neither should show Wibble's
windows. Turn the setting off and do it again: now they should. Open the
right-click menu and the detail view and check them the same way.

Checked on 2026-11-11 on macOS 27.2.1 (a MacBook Pro, its built-in Retina
display), with the bundle from `scripts/bundle.sh` run directly with
`WIBBLE_SUPPORT_DIR`:

- Shield on: a full-screen `screencapture -x` (what Cmd+Shift+5 uses) does
  not show the jelly; a capture of the creature window alone
  (`screencapture -l <window>`) is refused ("could not create image from
  window"); the window server lists every Wibble window with sharing state
  0 (none).
- Shield off (`{"creature": {"shielded": false}}` in `settings.json`): the
  jelly is in the full-screen shot, its window can be captured alone, and
  every Wibble window has sharing state 1.
- Not checked yet, since they need someone at the Mac: a QuickTime screen
  recording, a share in Zoom, Meet and Teams (ScreenCaptureKit, which may
  not heed the sharing type on recent macOS), and the menu and the detail
  view open during a capture. Until then the docs call the switch a
  request to macOS; what a meeting needs is done without it (the wibble
  leaves during a call, the clipboard reads as dots, the key is never
  shown).

## Idle CPU

The target is under 1 % of a core while the jelly sleeps. To measure it,
run the bundle with `WIBBLE_AWAY_MINUTES=1` on a Mac left alone: a minute
without input counts as away, and 5 minutes later the jelly lies down.
Then, 2 minutes into its sleep, `top -l 6 -s 5 -pid <pid>`.

Measured on 2026-11-11 (MacBook Pro, Apple Silicon, macOS 27.2, Balanced,
the window seen, the Mac left alone, `ps` CPU time over 120 s once asleep):
3.3 % of a core when it ticked 15 times a second asleep, 2.1 % at 8, and
0.63 % at 6, drawing the light jelly (Battery's two samples, no
thickness pass), whatever the quality chosen.

By 0.1.4 the five wibbles slept at 1.0 to 1.5 % (2026-12-01, below).
Time Profiler on a sleeping melow put a sixth of it on the z's: each step
of them (2.5 a second) redrew the creature's whole view through AppKit's
display cycle, more than the Metal frame itself. They now go on a layer
of their own over the drawing (`creature_view::Dots`), whose picture is
swapped, and asleep it ticks 4 times a second: a breath lifts the crown
by about 1.5 pt over 4.6 s, a pixel at most from one picture to the next.

Measured on 2026-12-01 with `scripts/power-bench.sh`'s method, run by a
script in the Mac's own session (14-inch MacBook Pro, M2 Pro, macOS
27.2.1, on mains, Balanced, the window seen, nobody at the Mac, default
settings, a support folder of its own): the release build, each kind
asleep (with `WIBBLE_AWAY_MINUTES=1`, measured 7.5 min after launch) and
awake at rest, CPU time over 90 s (`ps`) and the mean of `top`, two
runs asleep for jelly, caillou, melow and sprig:

| Kind | Asleep, before | Asleep, now | Awake at rest, now |
|---|---|---|---|
| jelly | 1.0 % | 0.8 to 0.9 % | 4.2 % |
| caillou | 1.1 % | 0.9 % | 4.7 % |
| tiggy | 1.1 % | 0.9 % | 9.7 % |
| melow | 1.5 % | 0.6 to 0.9 % | 6.0 % |
| sprig | 1.5 % | 0.8 to 0.9 % | 8.6 % |

Awake at rest is 3.5 to 4.5 % while it only breathes and looks around (30
pictures a second) and about 12 % for the seconds a little scene plays
(60), so its mean over 90 s goes with the scenes that came. Its memory
(physical footprint, as Activity Monitor shows it) is 57 to 87 MB.

What a sleeping wibble still costs, by Time Profiler: the Metal frame
(encoding, the drawable, the command buffer handed to the GPU: about
half), the tick (behaviour, animator, the modules' polls), and the
`system` module's sample every 5 s, which reads every process for the
busiest apps (the bumps in `top` every 5 s, about 0.1 %).

## Frame rate

What the app ticks and draws at in each case is in ARCHITECTURE.md (the
tick) and `src/app/cadence.rs`: 60 a second while the creature moves,
30 awake at rest, 4 asleep, on whole divisions of the display's rate.

Measured on 2026-11-14 (MacBook Pro, Apple Silicon, a 120 Hz display,
macOS 27.2), offscreen, ten seconds of a creature carried round then
thrown, the behaviour, the animator and the renderer at the window's
size x 2, paced at the real rate:

| | 30 a second | 60 a second |
|---|---|---|
| behaviour and animator, a frame | 30 to 65 us | 22 to 33 us |
| GPU, a frame | 0.27 to 0.42 ms | the same |
| CPU while it moves (jelly, Balanced) | 1.5 % of a core | 2.4 % |
| CPU while it moves (tiggy, Balanced) | 1.5 % | 2.2 % |
| CPU while it moves (Saver / Effects, jelly) | 1.4 % / 1.4 % | 1.9 % / 2.3 % |

A frame costs the same at both rates; 60 a second costs about half as
much again as 30, for the seconds it moves. Not in these numbers, and
likely the larger share of what 60 costs: the window server composing a
see-through window 60 times a second and the window moved each tick.
Activity Monitor says it in two minutes (Energy tab, Wibble and
WindowServer): carried round, awake at rest, asleep, a suds pile lying
there (the pace of rest: only a toy that moves takes 60).

A display link of the screen was tried with no window (the same Mac):
asked 60 on the 120 Hz display it gave 120 frames in 2 s whose show
times were 16.667 ms apart to the nanosecond, while the calls themselves
came 1 to 33 ms apart; asked 30, 33.333 ms. That is why the tick takes
its time from the frames, not from the clock.

To look at on a real screen, since no test can: a throw and a carry on
a 60 Hz and a 120 Hz display (even, no picture shown twice); the same on
a 50 Hz display or a TV, through Sidecar, and with two displays of
different rates (the creature carried across); the carried creature's
picture against its window (the window is moved and the picture drawn
in the same tick, but they reach the screen by two paths); a slow walk,
which should glide a pixel a frame with no shiver at the steps of its
window (`WIBBLE_WHOLE_POINTS=1` is the walk without the fraction of a
point drawn: if the two paths ever part by a frame, the picture hops a
point there and that switch shows it); on a 120 Hz display, whether a
tick that runs long (a module's poll before the creature is drawn)
shows a picture one refresh late, 25 ms then 8 ms apart
(`presentedTime` in the live check's stats); a display put to sleep and
woken, the link coming back (stderr says when it was let go);
`WIBBLE_QUALITY=battery` (30 in the hand, a walk at 15) and
`WIBBLE_THERMAL=serious` (the same with the full look); Low Power Mode turned on and off while it
runs. `jelly_live_check` (below, "Examples") opens the real window and
counts the frames presented, but on its own 30 Hz timer: it checks the
window and the pacer at the pace of rest, not the display link.

## The power bench

`scripts/power-bench.sh` measures what a running Wibble costs, state by
state (asleep, idle, playing, the pocket open) and kind by kind, and
prints a table to paste into the README. It launches nothing and clicks
nothing: it finds the Wibble that runs (measure the installed app, built
by `scripts/bundle.sh`, not a debug build), says what to do for each
state, waits for Return, leaves ten seconds to set the state up, then
reads the process for a minute.

```sh
# Unplug the Mac, quit what is busy, open Wibble, then:
scripts/power-bench.sh
# Shorter, two kinds, two states, no password:
scripts/power-bench.sh --seconds 30 --kinds jelly,tiggy --states asleep,idle --no-powermetrics
```

- It reads `top` (CPU % and Energy Impact, one reading a second, no
  password) and `powermetrics` (CPU ms/s and Energy Impact, the figure
  Activity Monitor is built on). `powermetrics` needs sudo: the script
  asks for your password at the start, for it alone, and again before a
  measure if sudo has forgotten it meanwhile (the waits are long), and
  says so when `powermetrics` did not run;
  `--no-powermetrics` measures with `top` only.
- On mains it stops: the figures that matter are on battery. `--on-ac`
  measures anyway, and the table says "plugged in".
- For each kind, choose it in Settings › Wibble › Looks when the script
  asks. For "asleep", launch Wibble with `WIBBLE_AWAY_MINUTES=1` and leave
  the Mac alone until it lies down ("Idle CPU", above). For "playing",
  give it its toy and keep at it for the whole measure. For the pocket,
  click the wibble during the countdown (Return in the Terminal closes
  the pocket, hence the countdown).
- Five kinds and four states at 60 s are about 25 minutes. `--kinds`,
  `--states` and `--seconds` cut it down; `s` at a question skips that
  kind or state.
- `--out FILE` also writes the table to a file; `--self-test` checks the
  parsing on canned samples without measuring anything; `--pid N`
  measures another process.

The table it prints, to paste into the README:

```
Measured on 2026-11-20 with `scripts/power-bench.sh`: Wibble 0.1.0, Mac14,2 (Apple M2), macOS 15.1, on battery, 60 s a state. ...

| Kind | State | CPU % (top) | Energy impact (top) | CPU ms/s (powermetrics) | Energy impact (powermetrics) |
|---|---|---|---|---|---|
| jelly | asleep | ... | ... | ... | ... |
```

The quality (Settings › General › Energy) and the size change the cost:
note them beside the table. The parsing of `powermetrics` was written
from its documented columns (the process id second, CPU ms/s third, the
Energy Impact last) and has not been run against the real tool yet: if
its columns show `-`, look at `sudo powermetrics --samplers tasks
--show-process-energy -i 1000 -n 1` and fix `parse_powermetrics`.

## Rebuilding the jelly

The creature is built from scratch by the Blender scripts in
`tools/blender/`, headless and deterministic: geometry, masks, rig,
weights, the 30 clips, the props, `jelly.meta.json` and the validation.
`tools/blender/README.md` has the command and what each script does.
Previews go to `assets/creatures/jelly/previews/`, which is not committed.
The other four are built the same way (`build_caillou.py`,
`build_tiggy.py`, `build_melow.py`, `build_sprig.py`). Each wibble and
the scripts that build it are under `ASSETS-LICENSE.md`, not MIT; the
shared helpers (`creature_*.py`) are MIT like the code.

## Another Wibble on the same Mac

Another build of Wibble (an older checkout, a fork) may run on the same
Mac. This one's bundle id is `pet.wibble.app`, so macOS keeps its
permissions apart, and `scripts/bundle.sh --install` will not overwrite an
app with another id. Both use `~/Library/Application Support/Wibble` by
default; that is harmless, since each module keeps its own object in
`settings.json` and keys this build does not know are kept untouched. To
keep them fully apart, run this one with `WIBBLE_SUPPORT_DIR`.
