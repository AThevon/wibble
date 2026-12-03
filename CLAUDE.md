# Wibble

Rules for agents working in this repository.

- Read `ARCHITECTURE.md` before adding or changing a module.
- A module lives in `src/modules/<id>/` (`mod.rs`, `strings.rs`, `tests.rs`),
  plus one line in `src/modules/mod.rs` and its page `docs/modules/<id>.md`.
- Reach the app only through `module::Host`. Describe settings and menu items
  as `module` data (`Section`, `Control`, `MenuItem`). Never add a field to
  `Core`, a `Signal` variant or a step to the tick for a module.
- Settings: the module's own `#[serde(default)]` struct with a hand-written
  `Default`, read and written through `Host::prefs()`. Toggles carry the new
  value (`Value::Set`), they never invert.
- Every user-facing string goes through `i18n::Tr`, in English and French.
- No network, no telemetry, no permission prompt unless its module is turned on.
- Shared lists (module declarations, `modules::all`, string tables, the
  README's module links) stay one item per line, in alphabetical order
  (`modules::all` puts `creature` first, then the others).
- `ui/` never imports `app/` or `modules/`.
- `src/creature/` is the shared contract: a change there is its own PR.
- Before opening a pull request, run `cargo fmt`,
  `cargo clippy --all-targets -- -D warnings` and `cargo test`.
- Never commit design notes, plans or work files (`.work/` is gitignored).
- No em dash anywhere: use a plain hyphen or rephrase.
