<h1 align="center">
  <img src="docs/images/readme/icon.png" width="80" height="80" alt="The Wibble app icon: the face of the jelly, the first wibble"><br>
  Wibble - desktop companion
</h1>

<p align="center">
  A small 3D creature that lives on your Mac's desktop.<br>
  Pick it up, throw it, pet it. It dances when your music plays and slips out of sight when a call starts.
</p>

<p align="center">
  <img src="docs/images/readme/hero.webp" width="880" alt="The five wibbles side by side, each in one of its idle scenes: the jelly hops, the caillou throws its arms up, the tiggy tumbles over, the melow whistles and the sprig sways its leaves">
</p>

<p align="center"><sub>The five wibbles, drawn by the app's own renderer. One of them lives on your desktop at a time.</sub></p>

<p align="center">
  <a href="https://wibble.pet/download"><b>Download for macOS</b></a>
  &nbsp;or&nbsp; <code>brew install --cask athevon/tap/wibble</code>
</p>

<p align="center">
  <a href="#install"><img src="https://img.shields.io/badge/macOS-14%2B-6e7781?logo=apple&logoColor=white" alt="macOS 14 or later"></a>
  <a href="#install"><img src="https://img.shields.io/badge/Apple%20Silicon-arm64-6e7781" alt="Apple Silicon only"></a>
  <a href="#under-the-hood"><img src="https://img.shields.io/badge/built%20with-Rust-6e7781?logo=rust&logoColor=white" alt="Built with Rust"></a>
  <a href="#under-the-hood"><img src="https://img.shields.io/badge/renderer-Metal-6e7781" alt="Its own Metal renderer"></a>
  <a href="#licence"><img src="https://img.shields.io/badge/code-MIT-5560d0" alt="The code is under the MIT licence"></a>
  <a href="#what-it-never-does"><img src="https://img.shields.io/badge/telemetry-none-5560d0" alt="No telemetry"></a>
  <a href="#what-it-never-does"><img src="https://img.shields.io/badge/account-none-5560d0" alt="No account"></a>
  <a href="#install"><img src="https://img.shields.io/badge/Homebrew-cask-6e7781?logo=homebrew&logoColor=white" alt="Homebrew cask"></a>
</p>

<!-- The CI badge, to turn on once the first CI run of the public repository is green:
  <a href="https://github.com/AThevon/wibble/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/AThevon/wibble/ci.yml?branch=main" alt="CI"></a>
-->

<p align="center">
  <a href="#the-five-wibbles">The five wibbles</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#install">Install</a> ·
  <a href="#privacy-and-permissions">Privacy</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="#build-from-source">Build</a> ·
  <a href="https://wibble.pet">wibble.pet</a>
</p>

Wibble puts a small creature at the bottom of your screen. It strolls,
naps and plays with its toys while you work, and it notices a few things
about your Mac: music, a call, the charger, a Focus. Click it and it pulls
a few useful cards out of its pocket. Drop a file on it and it holds the
file until you need it.

It is free, there is no account, and nothing is collected.

## The five wibbles

Five kinds of wibble, and you choose the one that lives with you. Each has
its own shape, its own way of moving, its own toys, its own way of
talking, and its own look for the windows it opens.

<table>
  <tr>
    <td width="112"><img src="docs/images/readme/kind-jelly.png" width="96" alt="The jelly: see-through and periwinkle, with a round window through its middle and a looped antenna"></td>
    <td><b>Jelly</b><br>Curious and playful. Lives by a pond.<br><a href="docs/creature.md">Its page</a></td>
  </tr>
  <tr>
    <td width="112"><img src="docs/images/readme/kind-caillou.png" width="96" alt="The caillou: a living pebble with a crown of amethyst crystals"></td>
    <td><b>Caillou</b><br>Shy and clumsy. Lives in a riverbed cave.<br><a href="docs/caillou.md">Its page</a></td>
  </tr>
  <tr>
    <td width="112"><img src="docs/images/readme/kind-tiggy.png" width="96" alt="The tiggy: a round orange tiger cub"></td>
    <td><b>Tiggy</b><br>Cocky and mischievous. Lives in a jungle clearing.<br><a href="docs/tiggy.md">Its page</a></td>
  </tr>
  <tr>
    <td width="112"><img src="docs/images/readme/kind-melow.png" width="96" alt="The melow: a green melon on legs that never takes its sunglasses off"></td>
    <td><b>Melow</b><br>Super chill. Lives on a beach.<br><a href="docs/melow.md">Its page</a></td>
  </tr>
  <tr>
    <td width="112"><img src="docs/images/readme/kind-sprig.png" width="96" alt="The sprig: a little plant that walks in its clay pot"></td>
    <td><b>Sprig</b><br>Curious and sunny. Lives in a greenhouse.<br><a href="docs/sprig.md">Its page</a></td>
  </tr>
</table>

You start with the jelly and change whenever you like in Settings ›
Wibble › Looks, where each wibble also comes in four colours and five
sizes. The one on your desktop burrows into the floor and the new one
jumps out in its place.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/looks-tiggy-dark.png">
    <img src="docs/images/readme/looks-tiggy-light.png" width="640" alt="Settings, Wibble, Looks: the list of the five wibbles with the tiggy chosen, the window in the colours of its jungle clearing">
  </picture>
</p>

<p align="center"><sub>Here the tiggy is chosen, and the window takes the colours of its jungle clearing.</sub></p>

## What it does

### It lives on your desktop

It rests, strolls, rolls over, naps and takes out a toy by itself. Press
on it and move to pick it up: it dangles and swings. Let go and it falls;
throw it and it flies, bounces off the edges of the screen and lands with
a wobble. It goes in front of your windows, and its see-through parts
show what is behind.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/throw-dark.webp">
    <img src="docs/images/readme/throw-light.webp" width="640" alt="On a desktop with two windows and a Dock, the jelly is picked up with the pointer, swung in front of a window, thrown, and lands at the bottom of the screen">
  </picture>
</p>

<p align="center"><sub>The wibble is the app's own render. The desktop behind it is a drawing, here and in the two pictures below.</sub></p>

- **Throw it hard at an edge** and it hangs on, then slides down, hops off
  or drops. With two displays side by side, it can be thrown from one to
  the other.
- **Pet it**: rub the pointer over it without clicking. It leans in and
  blushes.
- **It plays with the pointer**: it chases it and pounces, or catches it
  and holds it for a moment if you prefer. You can also turn that off.
- **You set how lively it is**: Calm, Lively or Very lively. "Stay calm",
  in its right-click menu, makes it sit quietly until you say otherwise.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/cling-dark.webp">
    <img src="docs/images/readme/cling-light.webp" width="400" alt="Thrown against the right edge of the screen, the jelly clings to it, slides down and lands">
  </picture>
</p>

### It reacts to your Mac

- **Music.** It dances when the Music app or Spotify plays. With Apple
  Music it can dance in time, if you let it ask for the tempo.
- **Calls.** When a microphone or a camera comes on, it leaves by the
  nearest edge within a few seconds, and comes back after.
- **Stepping away.** It dozes off when you leave and wakes when you are
  back. Late at night, it yawns.
- **Apps.** It looks up when you switch to another app.
- **The charger.** It is glad when you plug in, and nudges you when the
  battery goes under 20 %.
- **Focus.** It keeps calm while a Focus is on. This one needs a little
  setting up: see [Focus](docs/modules/focus.md).

Each reaction has its own switch in Settings › Wibble › Reactions and
calm.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/music-dark.webp">
    <img src="docs/images/readme/music-light.webp" width="880" alt="The five wibbles dancing, each with its own dance">
  </picture>
</p>

<p align="center"><sub>Each wibble has its own dance. They are shown together here; yours dances alone.</sub></p>

### It stays out of the way

Clicks on the empty space around it go through to whatever is underneath.
Its right-click menu hides it for 15 minutes, for an hour or until you
call it back; its menu bar icon hides it too, or puts it to sleep for an
hour. Or drop it past the edge of the screen: it stays there and peeks. A
click on the peek, or the pocket's shortcut, brings it back.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/peek-dark.webp">
    <img src="docs/images/readme/peek-light.webp" width="400" alt="The jelly peeks out from behind the right edge of the screen">
  </picture>
</p>

**Accessible.** It respects Reduce Motion, and can be used with VoiceOver
and from the keyboard. It has no Dock icon.

### It keeps a few things in its pocket

Click the wibble, or press <kbd>Control</kbd> <kbd>Option</kbd>
<kbd>Space</kbd>, and it pulls a few cards out of its pocket. The first
ones need no permission at all: the battery, how busy your Mac is, a
focus timer, a sticky note.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/pocket-jelly-dark.png">
    <img src="docs/images/readme/pocket-jelly-light.png" width="400" alt="The pocket of a first launch open above the jelly, with four cards: Timer, Battery, Your Mac and Sticky note">
  </picture>
</p>

More cards wait in Settings › Services, and you add the ones you want:

| | Cards |
|---|---|
| **This Mac** | Battery, Your Mac |
| **Little tools** | Timer, Sticky note, Keep awake, Hold this, Watches |
| **Your apps** | Agenda, Reminders, Music, Coding agents (for people who code with Claude Code or Codex) |
| **Advanced** | Clipboard history, Disk space, Network |

You arrange the pocket in place (drag the cards, resize them, undo), and
you can keep several: one for work, one for the evening. A card that needs
a macOS permission says which one before it asks.

The pocket and the Settings window take the colours and the typefaces of
your wibble's home:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/pockets-dark.png">
    <img src="docs/images/readme/pockets-light.png" width="880" alt="The same pocket above the caillou, the tiggy, the melow and the sprig, each in the colours and typefaces of its own home">
  </picture>
</p>

<p align="center"><sub>The caillou's riverbed cave, the tiggy's jungle clearing, the melow's beach, the sprig's greenhouse.</sub></p>

### It holds your files (Hold this)

Drop files, a folder, a Mail attachment, a picture, a link or some text on
the wibble. It catches them and holds them, with their number, until you
drag them back out to where they go. Each wibble has its own catch: the
jelly in the window of its belly, the tiggy in its jaws, the melow under
its arm, the sprig between its leaves, the caillou in its mitten.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/hold-dark.webp">
    <img src="docs/images/readme/hold-light.webp" width="400" alt="A file is dropped on the tiggy, which catches it in its jaws; five more follow and a counter shows 6; then they are dragged back out">
  </picture>
</p>

It keeps a reference to your files, not a copy: nothing is copied, moved
or sent anywhere. It still holds them after a restart.
[More about Hold this](docs/modules/shelf.md).

### It tells you when (Watches)

Ask it to watch for something and to tell you when it happens: a meeting
about to start, the battery charged, the network back, the end of a call,
a time of day. There are fourteen such conditions. When one comes true the
wibble calls for your attention, and its bubble stays until you click it.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/watch-alert-dark.png">
    <img src="docs/images/readme/watch-alert-light.png" width="400" alt="The jelly with a speech bubble that reads: Design review starts in 4 min. Ding, right on the bounce! Under it, a Got it button">
  </picture>
</p>

A watch is a plain rule checked on your Mac. No AI is involved, and it
sends nothing. [More about Watches](docs/modules/watches.md).

### It can talk, if you give it a brain

Everything above works without any AI, and that is how Wibble starts. If
you want to talk with it, Settings › AI lets you give it a brain: an
engine of your choice (a local model, an API key, or Claude Code as
installed). It then answers in its bubble or in its pocket, in its own
voice, and can offer to do one of the things its cards do. It asks first,
and nothing runs before your yes.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/chat-dark.png">
    <img src="docs/images/readme/chat-light.png" width="400" alt="A conversation in the pocket: the jelly asks Start a 25 min focus timer? with a Yes and a No button, above a Timer and a Reminders card">
  </picture>
</p>

With a local model, your questions never leave your Mac. With another
engine, a question goes with what the pocket's cards show and the few
things it remembers: [what is sent, and where](docs/modules/brain.md#what-is-sent-and-where).
It does not read your screen, your files or what you type.

### Gestures and keys

| You do | It does |
|---|---|
| Click it | Opens its pocket |
| Right-click it (or Control-click) | Opens its menu: its toys, Hide for a while, Stay calm, Settings, Quit |
| Press and move | Picks it up; let go to drop it or throw it |
| Rub the pointer over it | Pets it |
| Drop files on it | It holds them |
| <kbd>Control</kbd> <kbd>Option</kbd> <kbd>Space</kbd> | From any app: opens the pocket |
| <kbd>?</kbd> in the pocket | Shows the pocket's keys |

The whole list is in [Living with Wibble](docs/using.md).

## What it never does

- **No account.** Nothing to sign up for, nothing to sign in to.
- **No telemetry.** No analytics, no crash report sent, no usage count.
  The one request Wibble makes on its own is the daily check for a new
  version, and you can turn it off (Settings › General › Updates).
- **No AI unless you turn it on.** The brain is off by default. On, your
  questions go to the engine you chose and nowhere else.
- **No permission asked in advance.** Nothing asks macOS for anything
  until you turn on the one setting that needs it.
- **No surprise in a call.** While a microphone or a camera is in use, it
  gets out of sight on its own. What you copied reads as dots on the
  Clipboard card, and as dots everywhere during a call; an API key is
  never shown back.
- **No report sent behind your back.** When something breaks, "Report a
  problem" shows a short text that you read, copy and send yourself.

One limit to know: a screen shared or recorded with no microphone and no
camera is not a call. macOS tells no app about it, so Wibble cannot tell
either and stays where it is ([Calls](docs/modules/calls.md)).

## Install

Wibble needs **a Mac with Apple Silicon** and **macOS 14 or later**.

**The disk image.** Download the latest `Wibble-<version>.dmg` from
[wibble.pet/download](https://wibble.pet/download), open it and drag
Wibble to Applications. Releases are signed and notarized.

**Homebrew.**

```sh
brew install --cask athevon/tap/wibble
```

Either way, Wibble checks for new versions itself (through
[Sparkle](https://sparkle-project.org)) and asks before installing one.
On the first launch an egg hatches and a short welcome lets you name your
wibble, pick its colour and choose how much it does. Every step can be
skipped.

### Uninstall

Quit Wibble from its menu bar icon or its right-click menu, then put the
app in the Trash. With Homebrew:

```sh
brew uninstall --zap --cask wibble
```

The `--zap` also removes its settings, its log and what the updater
keeps. Two things are left for you: an API key you gave it, in the macOS
Keychain, and the line added to Claude Code's status line if you
installed the Coding agents card ("Remove" on that card takes it out).

Installed from the disk image, the same files go by hand once the app is
in the Trash: `~/Library/Application Support/Wibble`,
`~/Library/Logs/Wibble`, `~/Library/Preferences/pet.wibble.app.plist`,
`~/Library/Caches/pet.wibble.app` and, if you installed the Coding agents
card, `~/.local/share/wibble`.

## Privacy and permissions

Everything Wibble knows stays on your Mac:

| Where | What |
|---|---|
| `~/Library/Application Support/Wibble` | Your settings, what it holds for you and, with the brain on, what it remembers and your conversations |
| `~/Library/Logs/Wibble` | A small log, for when something breaks |
| `~/Library/Preferences/pet.wibble.app.plist` and `~/Library/Caches/pet.wibble.app` | What the updater keeps: whether to check, and a downloaded update |
| The macOS Keychain | Your API key, if you gave it one |

What goes over the network, in full:

1. The daily check for a new version. Nothing about you or your Mac goes
   with it, and it can be turned off.
2. Only with the brain on: each question, with what the pocket's cards
   show and the few things it remembers, to the engine you chose
   ([the detail](docs/modules/brain.md#what-is-sent-and-where)).
3. Only with the brain's **Search the web** on (off by default, for
   Claude Code or an Anthropic key): the words of up to three web
   searches a question, to Anthropic's web search. No page is ever
   opened ([the detail](docs/modules/brain.md#searching-the-web)).
4. Only with **Coding agents** on (off by default) and its **Ask Claude
   Code its quotas**: the Claude Code of your Mac, asked every few
   minutes, checks your quotas with Anthropic. Wibble never sees its
   sign-in, and nothing you wrote goes
   ([the detail](docs/modules/agents.md#asking-claude-code)).

The permissions macOS may ask you for. All are off until you turn the
setting on:

| Setting | macOS permission | Why |
|---|---|---|
| [Agenda](docs/modules/agenda.md) | Calendars | To show your next event. Nothing is written |
| [Reminders](docs/modules/reminders.md) | Reminders | To show what is due, and mark one done when you click Done |
| [Music](docs/modules/music.md), "Ask Music the tempo" | Automation (Music) | To dance in time |
| [Focus](docs/modules/focus.md) | Full Disk Access, never prompted | To know that a Focus is on. Two Shortcuts automations do the same without it |
| [Clipboard history](docs/modules/clipboard.md) | The macOS paste alert | To keep the last texts you copied |

The rest (the creature, its reactions to music and calls, the battery,
your Mac's load, the timer, the note, Hold this, the watches) needs no
permission.

Settings › Privacy › "What is sent where" says the same inside the app,
for your own settings. Wibble shows in screenshots and recordings like any
window; a switch in the same place asks macOS to leave it out.

## FAQ

<details>
<summary><b>Is it an AI app?</b></summary>

No. Wibble is a creature and a pocket of small tools, and all of it works
with no AI, no account and no API key. The brain is an optional extra, off
by default, with an engine that you choose and control: Wibble comes with
no AI service of its own.

</details>

<details>
<summary><b>Does it work on an Intel Mac, on macOS 13, on Windows or Linux?</b></summary>

No. It is written for Apple Silicon and macOS 14 or later, with Apple's
own frameworks.

</details>

<details>
<summary><b>Will it wear down my battery?</b></summary>

It is built to stay light: it only draws when something moves, and draws
nothing while it is covered or the display sleeps. Settings › General ›
Energy has a Saver quality, and it steps down by itself in Low Power Mode.
No measurements are published yet.

</details>

<details>
<summary><b>Does it show when I share my screen?</b></summary>

During a call it leaves by itself, because a microphone or a camera is on.
A screen shared in silence is not noticed: hide it first from its menu bar
icon. Settings › Privacy has a switch that asks macOS to keep it out of
screenshots and screen sharing; it is off by default, and it has not yet
been checked with every meeting app.

</details>

<details>
<summary><b>Can I use the wibbles in my own project?</b></summary>

Not without asking. The code is MIT, the creatures are not: see
[Licence](#licence). You are welcome to make your own creatures for the
engine, and to show Wibble in a post, a review or a video.

</details>

## Under the hood

For the curious, in short:

- **Rust, end to end.** One crate. AppKit, Metal, EventKit and the rest of
  macOS are reached through [objc2](https://github.com/madsmtm/objc2).
  No Electron, no web view, no game engine.
- **Its own Metal renderer.** The wibble is drawn in real time in a
  transparent window, with a shader for each material: the jelly's
  see-through gel, the caillou's stone, the tiggy's fur, the melow's rind,
  the sprig's clay and leaves. It draws only when something moves.
- **Its own animation engine.** Clips made in Blender are mixed at run time
  with what is computed live: springs, the look that follows your pointer,
  breathing, the flight of a throw and its landing.
- **Creatures built by script, in Blender run headless.** Each wibble's
  mesh, rig, weights, clips and toys come out of Python scripts run with
  `blender -b`, the same way every time, then exported to glTF. No file
  is edited by hand: to change a wibble, you change its script
  ([tools/blender](tools/blender/README.md)).
- **Tested.** About 2,000 tests. Every picture on this page comes from an
  example that renders offscreen through the real pipeline.

[ARCHITECTURE.md](ARCHITECTURE.md) says how the pieces fit together.

## Build from source

You need the Xcode Command Line Tools and `rustup`; the Rust version
pinned in `rust-toolchain.toml` installs itself.

```sh
cargo run                       # a quick run from the checkout
WIBBLE_SAFE_BOOT=1 cargo run    # safe boot: nothing watched, no permission prompt
scripts/bundle.sh               # builds target/release/Wibble.app
scripts/bundle.sh --install     # and copies it to ~/Applications
```

[docs/development.md](docs/development.md) has the rest: the environment
variables, the examples that render the wibbles offscreen (every wibble
and every window on this page comes from them), the tests, and how a
creature is rebuilt with Blender. [docs/releasing.md](docs/releasing.md)
says how a signed, notarized release is made.

## How it is made

<!-- Adrien: read this sentence before the release -->
Wibble is made by one person working with an AI coding agent: the idea,
the five characters, the tuning of how they move and every decision are
that person's; the code, and the Blender scripts that build the creatures,
were written by the agent.
<!-- end of the sentence to read; take both comments out before the release -->

## Documentation

- [Living with Wibble](docs/using.md): everything it does, as a user.
- [ARCHITECTURE.md](ARCHITECTURE.md): how the pieces fit together.
- [The creature](docs/creature.md) and its
  [animations](docs/animations.md): the contract every wibble follows.
- [The design](docs/design.md): the look of its windows.

<details>
<summary>One page for each thing Wibble picks up or does for you</summary>

- [Agenda](docs/modules/agenda.md)
- [Apps](docs/modules/apps.md)
- [Battery](docs/modules/battery.md)
- [Brain](docs/modules/brain.md)
- [Calls](docs/modules/calls.md)
- [Clipboard history](docs/modules/clipboard.md)
- [Coding agents](docs/modules/agents.md)
- [Creature](docs/modules/creature.md)
- [Disk space](docs/modules/disk.md)
- [Focus](docs/modules/focus.md)
- [Games](docs/modules/games.md)
- [Hold this](docs/modules/shelf.md)
- [Keep awake](docs/modules/keep_awake.md)
- [Licences](docs/modules/licences.md)
- [Music](docs/modules/music.md)
- [Network](docs/modules/network.md)
- [Open at login](docs/modules/login.md)
- [Presence](docs/modules/presence.md)
- [Reminders](docs/modules/reminders.md)
- [Report a problem](docs/modules/report.md)
- [Sticky note](docs/modules/note.md)
- [System](docs/modules/system.md)
- [Timer](docs/modules/timer.md)
- [Updates](docs/modules/updates.md)
- [Watches](docs/modules/watches.md)

</details>

## Contributing

Wibble is a one-person project. Bug reports and ideas are welcome as
[issues](https://github.com/AThevon/wibble/issues), and so are pull
requests on the code; for anything large, open an issue first.
[CONTRIBUTING.md](CONTRIBUTING.md) has the few rules of the code and what
to run before a pull request.

New wibbles are not taken into the app: the five are the project's own
characters. The engine that loads a creature is open, though, and nothing
stops you from making your own.

A security problem is better sent in private: see
[SECURITY.md](SECURITY.md). For anything else:
[hello@wibble.pet](mailto:hello@wibble.pet).

## Licence

- **The code** is under the MIT licence: [LICENSE](LICENSE).
- **The five wibbles** (their models, animations and textures, the Blender
  scripts that build them, their pictures and what they say) **and the
  Wibble name** are not: all rights reserved, see
  [ASSETS-LICENSE.md](ASSETS-LICENSE.md). You may build and run Wibble
  from this repository and show it in screenshots and videos; please do
  not reuse its creatures elsewhere.
- **The fonts** are under the SIL Open Font License 1.1; their licences
  are in [assets/fonts](assets/fonts).
- What the app is built with, and every licence text, is in
  [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt), which ships inside
  the app (Settings › General › About › Licences).

Wibble is an independent project, not affiliated with or endorsed by
Anthropic or OpenAI, whose tools and APIs it only uses when you installed
them or gave it a key yourself.

## Credits

- Inspired by [Meow](https://github.com/axellaffite/meow), the pixel-art
  cat for macOS.
- [Sparkle](https://sparkle-project.org), for the updates.
- The Rust crates Wibble is built with:
  [objc2](https://github.com/madsmtm/objc2),
  [glam](https://github.com/bitshifter/glam-rs),
  [gltf](https://github.com/gltf-rs/gltf),
  [png](https://github.com/image-rs/image-png) and
  [serde](https://github.com/serde-rs/serde) first among them.

<details>
<summary>The typefaces, one set for each wibble</summary>

- The jelly: [Bricolage Grotesque](https://github.com/ateliertriay/bricolage)
  (Atelier Triay) and [Martian Mono](https://github.com/evilmartians/mono)
  (Evil Martians).
- The caillou: [Fraunces](https://github.com/undercasetype/Fraunces)
  (Undercase Type), [Karla](https://github.com/googlefonts/karla) and
  [Spline Sans Mono](https://github.com/SorkinType/SplineSansMono)
  (Sorkin Type).
- The tiggy: [Fredoka](https://github.com/hafontia/Fredoka-One),
  [Nunito](https://github.com/googlefonts/nunito) and
  [Sono](https://github.com/sursly/sono).
- The melow: [Gluten](https://github.com/Etcetera-Type-Co/Gluten),
  [Lexend](https://github.com/googlefonts/lexend) and
  [Overpass Mono](https://github.com/RedHatOfficial/Overpass).
- The sprig: [Lora](https://github.com/cyrealtype/Lora-Cyrillic),
  [Merriweather Sans](https://github.com/SorkinType/Merriweather-Sans)
  and [Red Hat Mono](https://github.com/RedHatOfficial/RedHatFont).

</details>
