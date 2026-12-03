# Wibble assets licence

Copyright (c) 2026 Adrien Thevon. All rights reserved.

The source code of Wibble is under the MIT licence (`LICENSE`). This file
covers what is not code: the creatures, what they say, and the name.

## The creatures

Wibble has five creatures, the wibbles: the **jelly**, the **caillou**, the
**tiggy**, the **melow** and the **sprig**. Each one's shape, colours,
face, rig, animations, toys, habitat and character are original works, and
none of them is under the MIT licence.

## What this file covers

For each of the five wibbles (`<kind>` is `jelly`, `caillou`, `tiggy`,
`melow` or `sprig`):

- **its asset**, `assets/creatures/<kind>/**`: the model, the rig, the
  animations, the textures and masks, its toys (`prop_*.glb`) and their
  metadata (`*.meta.json`, `*.play.json`, `*.validation.json`), and the
  previews built beside them;
- **the scripts that build it**, which are its source:
  `tools/blender/<kind>_*.py` and `tools/blender/build_<kind>.py`;
- **its renders**: any picture or video of a wibble, whether it is in this
  repository (`docs/images/**`, the app icon in `packaging/AppIcon.png`
  and `packaging/AppIcon.icns`, the menu bar silhouettes), drawn by the
  examples (`cargo run --example ...`) or captured from the running app;
- **its voice**: the lines it says, in English and in French, in
  `src/i18n/voices/<kind>.rs` and the shared `src/i18n/voices/tu.rs`, and
  the description of its character in `src/modules/brain/voice.rs`. The
  Rust around those texts is MIT like the rest of the code; the texts are
  not.

Also covered:

- `tests/fixtures/mini_jelly.glb`, a small jelly used by the tests;
- the name "Wibble", the word "wibble" for these creatures, the names of
  the five kinds as creatures of this app, and the app's icon and logo.

## What it does not cover

- The code: everything else under `src/`, `examples/`, `tests/`,
  `scripts/` and `tools/`, the shared Blender helpers
  (`tools/blender/creature_*.py`, `glb_same.py`, `fixtures/`) included.
  It is under the MIT licence.
- The fonts in `assets/fonts/`, each under its own licence (below).
- What Wibble is built with: `THIRD-PARTY-NOTICES.txt` lists it, with
  every licence text.

## What you may do

- Clone this repository and build the app from it, for your own use.
- Change the code and the assets in your copy to contribute back to this
  repository.
- Show Wibble as it runs on your Mac: screenshots and recordings of the
  app in use, in a review, a post or a video about it, are welcome.

## What you may not do without written permission

- Redistribute a wibble, its look, its animations, its voice or its parts
  in other works, apps, games or media.
- Sell a wibble, or anything made with it or from it (stickers, prints,
  models, merchandise).
- Ship a build of the app, changed or not, that carries the wibbles or
  the name: a fork that is distributed brings its own creatures and its
  own name.
- Use the wibbles, their renders or their voice texts to train a machine
  learning model.
- Use the name "Wibble", its icon or its logo for another app, product or
  project.

Fans are welcome to make their own creatures: draw, model and animate your
own, and run them in your build. The code that loads a creature, its
contract (`docs/creature.md`) and the shared Blender helpers are MIT for
that.

To ask for a permission, open an issue on the repository.

## Fonts

The fonts in `assets/fonts/` are not covered by this file. Each habitat's
fonts are listed here with their license, whose text sits beside them:

- Bricolage Grotesque (the jelly's titles and text): SIL Open Font
  License 1.1, `assets/fonts/OFL-BricolageGrotesque.txt`;
- Martian Mono (the jelly's labels and figures): SIL Open Font License
  1.1, `assets/fonts/OFL-MartianMono.txt`;
- Fraunces (the caillou's titles): SIL Open Font License 1.1,
  `assets/fonts/OFL-Fraunces.txt`;
- Karla (the caillou's text): SIL Open Font License 1.1,
  `assets/fonts/OFL-Karla.txt`;
- Spline Sans Mono (the caillou's labels and figures): SIL Open Font
  License 1.1, `assets/fonts/OFL-SplineSansMono.txt`;
- Fredoka (the tiggy's titles): SIL Open Font License 1.1,
  `assets/fonts/OFL-Fredoka.txt`;
- Nunito (the tiggy's text): SIL Open Font License 1.1,
  `assets/fonts/OFL-Nunito.txt`;
- Sono (the tiggy's labels and figures): SIL Open Font License 1.1,
  `assets/fonts/OFL-Sono.txt`;
- Gluten (the melow's titles): SIL Open Font License 1.1,
  `assets/fonts/OFL-Gluten.txt`;
- Lexend (the melow's text): SIL Open Font License 1.1,
  `assets/fonts/OFL-Lexend.txt`;
- Overpass Mono (the melow's labels and figures): SIL Open Font License
  1.1, `assets/fonts/OFL-OverpassMono.txt`;
- Lora (the sprig's titles): SIL Open Font License 1.1,
  `assets/fonts/OFL-Lora.txt`;
- Merriweather Sans (the sprig's text): SIL Open Font License 1.1,
  `assets/fonts/OFL-MerriweatherSans.txt`;
- Red Hat Mono (the sprig's labels and figures): SIL Open Font License
  1.1, `assets/fonts/OFL-RedHatMono.txt`.
