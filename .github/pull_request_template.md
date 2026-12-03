## What it changes

<!-- What the user sees or what the code does differently, in a few lines. Link the issue if there is one. -->

## How it was checked

- [ ] `cargo fmt`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test`
- [ ] Tried in the app (`cargo run`), if it shows on screen

## The rules

- [ ] Every new string the user sees goes through `i18n::Tr`, in English and in French
- [ ] No network, telemetry or permission prompt unless its module is turned on
- [ ] A module only reaches the app through `module::Host` (see [CONTRIBUTING.md](https://github.com/AThevon/wibble/blob/main/CONTRIBUTING.md))
- [ ] Nothing changed in `src/creature/`, or this pull request changes only that
