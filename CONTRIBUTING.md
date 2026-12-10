# Contributing

Wibble is a one-person project, and help is welcome: a bug report, an
idea, a fix. This page is short on purpose; the rules come from
[CLAUDE.md](CLAUDE.md) and [ARCHITECTURE.md](ARCHITECTURE.md), which say
more.

## Issues

- **A bug.** Open a [bug report](https://github.com/AThevon/wibble/issues/new?template=bug.yml).
  The most useful thing you can paste is the report the app writes for
  you: right-click the wibble, **Report a problem…**, then **Copy the
  report**. It holds your versions and the last lines of the log, with no
  name, no file and no key in it. Read it before you paste it.
- **An idea.** Open an [idea](https://github.com/AThevon/wibble/issues/new?template=idea.yml).
  Say what you would like the wibble to do or notice, and when.
- **A security problem.** Not in a public issue: see
  [SECURITY.md](SECURITY.md).

New wibbles are not taken into the app: the five are the project's own
characters (see [Licence](README.md#licence)). The engine that loads a
creature is open, and you are welcome to make your own.

## Pull requests

For anything larger than a small fix, open an issue first, so that we
agree on the shape before you spend the time.

What you need: a Mac with Apple Silicon, macOS 14 or later, the Xcode
Command Line Tools and `rustup` (the Rust of `rust-toolchain.toml`
installs itself). [docs/development.md](docs/development.md) has the
rest.

Before you open it, run:

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

The CI checks the format and the lints on Linux, for the Mac target, on
every pull request, then a Mac runs the tests and builds the app.

## The rules of the code

- **Read [ARCHITECTURE.md](ARCHITECTURE.md)** before you add or change a
  module. Who may use whom is in its first section; `ui/` never imports
  `app/` or `modules/`.
- **A module** lives in `src/modules/<id>/` (`mod.rs`, `strings.rs`,
  `tests.rs`), with one line in `src/modules/mod.rs` and its page
  `docs/modules/<id>.md`. It reaches the app only through `module::Host`,
  and describes its settings and menu items as data (`Section`,
  `Control`, `MenuItem`). It never adds a field to `Core`, a `Signal`
  variant or a step to the tick.
- **Settings** are the module's own `#[serde(default)]` struct with a
  hand-written `Default`, read and written through `Host::prefs()`. A
  toggle carries its new value (`Value::Set`); it never inverts.
- **Every string the user sees** goes through `i18n::Tr`, in English and
  in French.
- **No network, no telemetry, no permission prompt** unless the module
  that needs it is turned on. Nothing leaves the Mac that
  [the README](README.md#privacy-and-permissions) does not list.
- **Shared lists** (module declarations, `modules::all`, string tables,
  the README's module links) stay one item per line, in alphabetical
  order; `modules::all` puts `creature` first.
- **`src/creature/`** is the contract every wibble follows: a change there
  is its own pull request.
- **No em dash**, in code, docs or strings: a plain hyphen, or another
  sentence.

## Licence

By sending a pull request, you agree that your code is published under
the [MIT licence](LICENSE), like the rest of the code. The creatures, their
assets and the Wibble name are not under it: see
[ASSETS-LICENSE.md](ASSETS-LICENSE.md).
