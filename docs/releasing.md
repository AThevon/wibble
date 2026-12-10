# Releasing

How a Wibble release is made: the app signed with Developer ID and
notarized, in a disk image, with automatic updates through Sparkle and a
Homebrew cask. Everything runs from a clean checkout on an Apple Silicon
Mac.

The site, wibble.pet (its own repository, checked out next to this one in
`~/projects/wibble-site`), serves the release: `https://wibble.pet/appcast.xml`
is the Sparkle feed (its file `public/appcast.xml`), `https://wibble.pet/dl/<file>`
streams a disk image from the R2 bucket `wibble-downloads`, and
`https://wibble.pet/download` sends to the newest image the feed names.
GitHub serves none of it. The site's `worker/README.md` has the details.

The scripts:

| Script | What it does |
|---|---|
| `scripts/sparkle.sh` | fetches the pinned Sparkle release into `vendor/sparkle/<version>/` (gitignored) and checks its sha256 |
| `scripts/bundle.sh` | builds `target/release/Wibble.app`, with its icon and the licences, Sparkle embedded when fetched, signed inside out |
| `scripts/icon.sh` | makes `packaging/AppIcon.icns` from a 1024 px PNG (`docs/development.md`, "The app icon") |
| `scripts/notices.py` | writes `THIRD-PARTY-NOTICES.txt`, what the app is built with and every licence text (`docs/modules/licences.md`) |
| `scripts/dmg.sh` | packs the app in `dist/Wibble-<version>.dmg` |
| `scripts/release.sh` | all of the above for a release, plus notarization, stapling, the Gatekeeper checks, the cask and the appcast, copied to the site |

## One-time setup

Done once per Mac (steps 2, 4 and 5) or once ever (the others).

1. **Enroll** in the Apple Developer Program (Individual) at
   developer.apple.com, and wait for the confirmation mail.

2. **The Developer ID Application certificate.** In Xcode: Settings >
   Accounts > add the Apple ID of the account > select the team > Manage
   Certificates > + > Developer ID Application. It goes to the login
   keychain. Check that there is exactly one:

   ```sh
   security find-identity -v -p codesigning | grep "Developer ID Application"
   ```

   `scripts/bundle.sh` (with `WIBBLE_RELEASE=1`) and `scripts/release.sh`
   pick it by themselves. With several, set `WIBBLE_SIGN_IDENTITY` to the
   SHA-1 of the one to use (the first column above).

3. **An App Store Connect API key, for the notary service.** In App Store
   Connect: Users and Access > Integrations > App Store Connect API >
   Team Keys > Generate API Key, with the Developer role. Download the
   `AuthKey_<KEYID>.p8` (it can be downloaded only once) and keep it out
   of the repository, for instance in `~/.private_keys/`. Note the Key ID
   and the Issuer ID shown on that page.

4. **A notary profile in the keychain**, so the key's details are not
   typed again:

   ```sh
   xcrun notarytool store-credentials wibble-notary \
     --key ~/.private_keys/AuthKey_<KEYID>.p8 \
     --key-id <KEYID> \
     --issuer <ISSUER-ID>
   ```

   Then `export WIBBLE_NOTARY_PROFILE=wibble-notary` before a release (in
   your shell profile, for instance). Instead of a profile, the release
   also takes `WIBBLE_NOTARY_KEY` (the path of the .p8),
   `WIBBLE_NOTARY_KEY_ID` and `WIBBLE_NOTARY_ISSUER`.

5. **The Sparkle update key.** Every update is signed with an EdDSA key;
   the app carries the public half and refuses any update not signed with
   the private half.

   ```sh
   scripts/sparkle.sh
   vendor/sparkle/2.10.1/bin/generate_keys --account wibble
   ```

   `generate_keys` keeps the private key in the login keychain, under the
   account `wibble` so that it is Wibble's alone (a key made without
   `--account` is the keychain's default one, which another app of the
   same developer may already use), and prints the public key. It is in
   `packaging/Info.plist`:

   ```xml
   <key>SUPublicEDKey</key>
   <string>ImAqu3iIzrhRGZjIXDPiLr7LjKa/LWkkMORRtPAxfsk=</string>
   ```

   A public key is no secret. `scripts/release.sh` signs with the
   keychain's `wibble` account (`WIBBLE_SPARKLE_ACCOUNT` names another).
   Back up the private key in a password manager:
   `generate_keys --account wibble -x sparkle-private-key.txt`, store the
   file's content, delete the file. Without it, no update can ever reach
   the apps already installed. On another Mac,
   `generate_keys --account wibble -f <file>` imports it.

6. **The feed URL.** `SUFeedURL` in `packaging/Info.plist` is
   `https://wibble.pet/appcast.xml`, the site's `public/appcast.xml`. It
   holds whatever the repository's visibility: the site serves it to
   anyone, without signing in. Before the first release, the domain must
   be the site's (its `wrangler.toml` routes) and the bucket
   `wibble-downloads` must exist (`wrangler r2 bucket create
   wibble-downloads`, from the site's checkout). Never change the URL
   once a release is out: the apps out there read the URL they were built
   with.

7. **The Homebrew tap**, a repository named `homebrew-tap`:

   ```sh
   gh repo create AThevon/homebrew-tap --public --clone
   mkdir -p homebrew-tap/Casks
   ```

   Users then install with `brew install --cask athevon/tap/wibble`.

## Each release

1. **The version.** Set `version` in `Cargo.toml`, commit, and release
   from that commit with a clean working tree (the build number is the
   commit count, the short hash goes in the Info.plist). Keep
   `dist/updates/` from the last release (see step 4). If a dependency
   changed since the last release, run `scripts/notices.py` and commit
   `THIRD-PARTY-NOTICES.txt` first: a release build stops on notices that
   no longer match the lockfile.

2. **A dry run**, which needs no account:

   ```sh
   scripts/release.sh --dry-run
   ```

   It builds the app with Sparkle, signs it (ad hoc without a Developer ID;
   `WIBBLE_SIGN_IDENTITY=-` forces it), makes and signs the image, writes
   the cask and prints the image's sha256, then lists what a real release
   still lacks.

3. **Release notes** (optional): `dist/updates/Wibble-<version>.md` (or
   `.html`). They go inside the appcast (`--embed-release-notes`): Sparkle
   shows them in its update window and the site on its pages.

4. **The release:**

   ```sh
   WIBBLE_NOTARY_PROFILE=wibble-notary scripts/release.sh
   ```

   Without the certificate, the notary credentials, the Sparkle key or a
   clean tree, it stops before building and says what to set. Otherwise,
   in order:

   1. fetches Sparkle if needed and builds the app with
      `WIBBLE_RELEASE=1`: Developer ID, hardened runtime, secure
      timestamp, Sparkle embedded and signed inside out;
   2. sends the app to the notary service (`xcrun notarytool submit
      --wait`) and staples the ticket to it, so it opens offline once
      copied out of the image or installed by Sparkle;
   3. packs it in `dist/Wibble-<version>.dmg`, signs the image, notarizes
      and staples it, and checks it with `xcrun stapler validate`;
   4. asks Gatekeeper about both (`spctl --assess --type execute` for the
      app, `spctl --assess --type open --context
      context:primary-signature` for the image);
   5. writes `dist/wibble.rb`, the cask with the version and the image's
      sha256;
   6. copies the image to `dist/updates/` and runs Sparkle's
      `generate_appcast` over that folder: it signs the new entry with the
      private key from the keychain (macOS may ask once to let it read the
      key) and updates `dist/updates/appcast.xml`, keeping the entries
      already there (`--maximum-versions 0`: the default keeps three).
      Each entry's image is
      `https://wibble.pet/dl/Wibble-<version>.dmg`. If
      `dist/updates/appcast.xml` is missing, it starts from the site's
      `public/appcast.xml`; with neither, the new appcast lists this
      version only, and the script says so before building: unless it is
      the first release, stop it and fetch the published feed first
      (`mkdir -p dist/updates && curl -fsSL https://wibble.pet/appcast.xml
      -o dist/updates/appcast.xml`);
   7. copies the appcast to the site's `public/appcast.xml`, in
      `~/projects/wibble-site` or the checkout `WIBBLE_SITE_DIR` names. It
      never commits nor deploys the site. It does not copy when the site's
      feed lists a build the new one lacks (it would drop a version) and
      prints how to start from the site's feed instead; without a site
      checkout it says where the file goes. `--no-appcast` skips steps 6
      and 7.

   It prints the image's path, its sha256 and the steps left, below. A
   rejected notarization leaves Apple's log in `dist/notary-<id>.json`.

5. **The image on the site**, in this order, from the site's checkout (its
   `wrangler.toml` names the Cloudflare account): the feed must never name
   an image the bucket does not have yet.

   ```sh
   cd ~/projects/wibble-site
   wrangler r2 object put wibble-downloads/Wibble-0.1.0.dmg \
     --file=<the image's path> --remote \
     --content-type=application/x-apple-diskimage
   pnpm build:strict && wrangler deploy
   ```

   Commit `public/appcast.xml` in the site too. Never replace an image
   already uploaded: one file name per version (the site caches images
   for a day, and a resumed download assumes the file has not changed).
   Once deployed, every installed Wibble finds the update at its next
   check, and `https://wibble.pet/download` sends to the new image.
   Then tag the commit: `git tag v0.1.0 && git push origin v0.1.0`.

6. **The tap:** copy `dist/wibble.rb` to `Casks/wibble.rb` in
   `AThevon/homebrew-tap`, commit and push. Check it with
   `brew install --cask athevon/tap/wibble`, then
   `brew audit --cask --online --strict athevon/tap/wibble` (it checks
   the livecheck version and the signature). Install first: since
   Homebrew 7, `brew audit`, `info` and `livecheck` refuse a cask from a
   tap nobody trusted, and installing it by its full name trusts it.
   The signature check needs Gatekeeper on "App Store & Known
   Developers", as on any Mac. The cask says
   `auto_updates true`: once installed, Sparkle updates the app and
   `brew upgrade` leaves it alone.

7. **Check it** as a user would: download the image from
   `https://wibble.pet/download`, open it, drag Wibble to Applications
   and open it: no Gatekeeper warning. With the previous version installed, "Check for updates…" in
   the jelly's menu finds the new one. Open it once straight from the
   mounted image too: it offers to move itself to Applications, and after
   "Not now" Settings › General › Updates says no update can install
   there.

## The release workflow

`.github/workflows/release.yml` does step 4 on GitHub, run by hand
(Actions > Release > Run workflow). It leaves the image, the appcast and
the cask as the run's artifacts (`wibble-release`), and a draft GitHub
release with them, as an archive only: nothing reads it. Steps 5 and 6
stay by hand, with the files from the artifacts: the workflow holds no
Cloudflare secret. It needs these repository secrets (Settings > Secrets
and variables > Actions), and fails at once without them:

| Secret | What |
|---|---|
| `DEVELOPER_ID_P12` | the certificate and its private key: Keychain Access > My Certificates > the Developer ID Application > Export (.p12, with a password), then `base64 -i cert.p12 \| pbcopy` |
| `DEVELOPER_ID_P12_PASSWORD` | that password |
| `NOTARY_KEY` | `base64 -i AuthKey_<KEYID>.p8 \| pbcopy` |
| `NOTARY_KEY_ID`, `NOTARY_ISSUER` | the Key ID and the Issuer ID |
| `SPARKLE_PRIVATE_KEY` | the content of the file `generate_keys --account wibble -x` writes |

The workflow downloads the published feed first
(`https://wibble.pet/appcast.xml`), so the earlier versions stay in it.
The CI (`ci.yml` on Linux, `mac.yml` on a Mac) never needs a secret:
`mac.yml` builds the bundle with Sparkle and runs
`scripts/release.sh --dry-run`.

## Variables

| Variable | Read by | Effect |
|---|---|---|
| `WIBBLE_RELEASE` | `scripts/bundle.sh` | `1`: a build to distribute (Developer ID, Sparkle, a real update key, or it stops) |
| `WIBBLE_SIGN_IDENTITY` | `scripts/bundle.sh`, `scripts/release.sh` | the signing identity; `-` for ad hoc |
| `WIBBLE_NOTARY_PROFILE` | `scripts/release.sh` | the notarytool keychain profile |
| `WIBBLE_NOTARY_KEY`, `WIBBLE_NOTARY_KEY_ID`, `WIBBLE_NOTARY_ISSUER` | `scripts/release.sh` | the API key instead of a profile |
| `WIBBLE_SPARKLE_ACCOUNT` | `scripts/release.sh` | the keychain account of the Sparkle key, `wibble` by default |
| `WIBBLE_SPARKLE_KEY_FILE` | `scripts/release.sh` | the Sparkle private key as a file instead of the keychain |
| `WIBBLE_SITE_DIR` | `scripts/release.sh` | the site's checkout, where the appcast is copied (default `~/projects/wibble-site`) |

## A module that breaks in a beta

Ship it off rather than take it out: add its id to
`modules::OFF_BY_DEFAULT` (`src/modules/mod.rs`, one id per line,
alphabetical) and release. Everyone who never touched its settings finds
it off after the update, a new install starts without it (the welcome
leaves it out, the first pocket too), and whoever turned it on keeps it
on. Its tile, its page and its switch stay in Settings › Services. Take
the line out once it is fixed. `cargo test` checks that every id listed
has an `on` switch to turn off.

## Notes

- Sparkle is pinned in `scripts/sparkle.sh` (version and sha256). To move
  to a newer one, change both from the release page on GitHub
  (sparkle-project/Sparkle), run it, copy its `LICENSE` over
  `packaging/licenses/Sparkle.txt`, run `scripts/notices.py`, and check
  an update end to end.
- The icon is chosen: `packaging/AppIcon.icns`, the jelly's face on its
  habitat's sky, the first of the three directions
  `cargo run --release --example app_icon` draws.
  `scripts/icon.sh <png>` swaps it (`docs/development.md`).
- The cask (`packaging/homebrew/wibble.rb`) downloads the image from
  `https://wibble.pet/dl/`, and its `livecheck` reads the site's feed
  (`strategy :sparkle`, on the short version: the feed's version is
  the build number), as the app does: if the releases are ever hosted
  elsewhere, change its `url`, its `homepage`, its `livecheck`, the
  prefix and link in `scripts/release.sh` and `SUFeedURL` together.
  Homebrew fetches `/dl/<file>` directly, so its installs are not counted
  as downloads. It asks the app to quit before an uninstall, and
  `--zap` also removes the settings, the log and Sparkle's caches.
- The embedded Sparkle has no XPC services: they only serve sandboxed
  apps, and Wibble is not sandboxed.
- A build signed ad hoc with Sparkle embedded carries
  `com.apple.security.cs.disable-library-validation`: ad hoc code has no
  team, so the hardened runtime would refuse to load the framework. A
  Developer ID build never has it.
- The bundle id is `pet.wibble.app`, wibble.pet reversed: the project's
  domain, not a person's. It is final: changing it would break the
  updates (Sparkle only replaces an app by one with the same bundle id)
  and make macOS ask its permissions again.
- The creator is named, as in `LICENSE`: "© 2026 Adrien Thevon" in
  `licences.creatures` (English and French) and in
  `NSHumanReadableCopyright` (`packaging/Info.plist`). The three change
  together.
