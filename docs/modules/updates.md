# Updates

Module id `updates` (`src/modules/updates/`).

## What it does

Keeps Wibble up to date with [Sparkle 2](https://sparkle-project.org), the
usual update framework for Mac apps outside the App Store:

- **Check for updates…** in the jelly's right-click menu, above Settings
  and Quit, checks now and shows Sparkle's window: the new version and
  its notes, or "You're up to date";
- Settings › General › Updates: **Check for updates automatically**, and
  **Check now**.

When an update is found, Sparkle offers it in its own window; it
downloads the image, checks its signature, replaces the app and starts it
again. The jelly gets curious when an update window shows.

Only the app built by `scripts/bundle.sh` with Sparkle embedded can update
itself (`docs/releasing.md`). Run from the checkout (`cargo run`), or from
a bundle built without `scripts/sparkle.sh`, the module finds no
framework: no menu item, nothing loaded, and its page says that this build
cannot update itself. A bundle whose `Info.plist` still has the
placeholder update key loads Sparkle but never starts it, and says so too.

## What it uses

- `Contents/Frameworks/Sparkle.framework`, loaded when Wibble starts
  (`NSBundle`), then `SPUStandardUpdaterController` and its `SPUUpdater`
  through the Objective-C runtime: nothing is linked at build time. One
  line on stderr says what was found ("wibble: updates: Sparkle 2.10.1
  started").
- The feed, `SUFeedURL` in `packaging/Info.plist`:
  `https://wibble.pet/appcast.xml`, served by the site (`docs/releasing.md`);
  the updates themselves come from `https://wibble.pet/dl/`. Sparkle asks
  the feed with a plain HTTPS request; nothing about the Mac or its user
  goes with it (`SUEnableSystemProfiling` is off) but its User-Agent,
  `Wibble/<version> Sparkle/<version>`, from which the site counts the
  checks per day and Wibble version, and keeps nothing else.
- The key, `SUPublicEDKey`: every update must be signed with its private
  half, or Sparkle refuses it.
- A delegate that tells Sparkle Wibble supports gentle reminders, as an
  app without a Dock icon must, and tells the module when an update shows.

Sparkle keeps its own state in Wibble's user defaults
(`~/Library/Preferences/pet.wibble.app.plist`: `SUEnableAutomaticChecks`,
`SULastCheckTime`...) and the downloads in
`~/Library/Caches/pet.wibble.app`.

This is the only thing Wibble sends over the network on its own: the
brain, when it is on, and Coding agents' "Ask Claude Code its quotas",
when that is on, are the others (README, "Privacy and permissions").

## Settings

Settings › General › Updates:

- **Check for updates automatically** (on by default): about once a day,
  Sparkle checks the feed by itself. The module tells Sparkle before it
  starts, so Sparkle never asks for this itself. Off, Wibble checks only
  when you ask.
- A line on what this build can do: "This is Wibble 0.1.0.", or why it
  cannot update itself (built without the updater, no update key, a safe
  boot).
- **Check now**, when Sparkle runs: the same as the menu item.
- **Not in Applications yet**, only while Wibble runs from its disk image
  or from the temporary copy macOS makes of an app opened before it was
  moved: an update cannot install there (Sparkle replaces the app where
  it is, and neither place can be written). Its button, **Move to
  Applications…**, asks what the first launch asked (`docs/using.md`,
  "Installing"): the core hears it (`app::relocate`), the module does
  nothing of it.

Only the switch is saved.

## Safe boot

With `WIBBLE_SAFE_BOOT=1`, Sparkle is loaded but not started: no check,
not even one asked for, until the next launch.

## Permission

None.
