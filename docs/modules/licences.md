# Licences

Module id `licences` (`src/modules/licences/`), with the notices
(`THIRD-PARTY-NOTICES.txt`, written by `scripts/notices.py`).

## What it does

Says what Wibble is built with and under which licence. Settings ›
General › About › **Licences** › **What Wibble is built with** opens a
page of its own, with a way back to About:

- **Wibble**: its code is under the MIT licence; its creatures (the five
  wibbles, their shapes, their moves and their voices) and its name are
  not, all rights reserved (`ASSETS-LICENSE.md`);
- **Fonts**: the typefaces its windows are set in, under the SIL Open
  Font License 1.1;
- **Updates**: Sparkle, the update framework;
- **Rust**: the standard library and every crate linked into the app,
  with its version, by licence;
- **The full texts**: **Open** opens `THIRD-PARTY-NOTICES.txt`, the text
  file kept inside the app (`Contents/Resources`), in your text editor:
  every licence, word for word. Run from the checkout, it opens the file
  at the repository's root; where the file is not found, the row says
  where it is instead of offering a button.

The names and licences stay as the notices write them (in English); the
titles and the lines around them are translated.

## What it uses

Nothing of the Mac, and no network. The list is the `COMPONENTS` part of
the notices, compiled into the app (`include_str!`), so the page always
lists what this very build was made with. **Open** hands the file to
macOS (`NSWorkspace`), which picks the app for a text file.

## The notices

`THIRD-PARTY-NOTICES.txt`, at the repository's root, is written by
`scripts/notices.py` and committed:

```sh
scripts/notices.py          # writes the file
scripts/notices.py --check  # exit 1 when it is out of date
```

It works offline, from what cargo already has: the crates are the normal
dependencies of the package for `aarch64-apple-darwin` (`cargo metadata
--offline`: the lockfile and the registry's sources), each with the
licence file it ships; where a crate offers a choice, MIT is taken; a
crate that ships no licence file (the `objc2` family) is listed with its
authors and the MIT text; a licence the script does not know stops it, so
a new dependency is looked at before it ships. The fonts come from
`assets/fonts/` (each `.ttf` needs its `OFL-<name>.txt` beside it) and
Sparkle's licence from `packaging/licenses/Sparkle.txt`, a copy of the
`LICENSE` of the release `scripts/sparkle.sh` pins (checked against
`vendor/sparkle/<version>/LICENSE` when it is fetched: copy it over after
moving to another Sparkle).

Run it again after any change to `Cargo.lock`, to the fonts or to the
Sparkle version: `cargo test` fails while the file does not name every
crate of the lockfile at its version, and `scripts/bundle.sh` checks it
(a release stops on a file out of date, any other build says so and
bundles it as it is). `scripts/bundle.sh` copies it into the app with
`LICENSE` (as `LICENSE.txt`) and `ASSETS-LICENSE.md`.

## Settings

None of its own: a link on General › About, and the page it opens.

## Not affiliated

Wibble names tools it does not make. Where Claude Code is offered (AI ›
Brain, once it is the engine picked; Services › Coding agents), the page
says that Wibble is not affiliated with Anthropic (or OpenAI) nor endorsed
by them; the README says the same.
