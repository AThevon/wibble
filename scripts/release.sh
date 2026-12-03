#!/usr/bin/env bash
# Builds a Wibble release, ready to upload: the app signed with Developer
# ID and notarized, in a disk image signed and notarized too, both stapled
# and checked by Gatekeeper; then the Homebrew cask (dist/wibble.rb) and
# Sparkle's appcast (dist/updates/appcast.xml), copied to the site's
# public/appcast.xml when the site checkout is there. The site, wibble.pet,
# serves the feed and the image: docs/releasing.md has the whole procedure
# and the one-time steps.
#
# It needs, from the Apple Developer account:
#   - one "Developer ID Application" identity in the keychain (or
#     WIBBLE_SIGN_IDENTITY naming one);
#   - notary credentials: WIBBLE_NOTARY_PROFILE, the name of a profile made
#     once with `xcrun notarytool store-credentials`, or the App Store
#     Connect API key: WIBBLE_NOTARY_KEY (the .p8 file),
#     WIBBLE_NOTARY_KEY_ID and WIBBLE_NOTARY_ISSUER;
#   - the Sparkle public key in packaging/Info.plist (SUPublicEDKey), and
#     its private half in the keychain for the appcast (or in the file
#     WIBBLE_SPARKLE_KEY_FILE names).
# Without them it stops before building and says what to set.
# WIBBLE_SITE_DIR is the site's checkout (default ~/projects/wibble-site).
#
# Usage: scripts/release.sh [--dry-run] [--no-appcast]
#   --dry-run     everything the account is not needed for: the build with
#                 Sparkle (ad hoc without a Developer ID, or with
#                 WIBBLE_SIGN_IDENTITY=-), the image, its sha256 and the
#                 cask; no notarization, no appcast. Says what a real
#                 release still lacks.
#   --no-appcast  leaves dist/updates/ and the site alone.
# Prints the image's path and its sha256, then the steps left: the upload
# to the R2 bucket and the site's deploy.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

dry=0
appcast=1
for arg in "$@"; do
  case "$arg" in
    --dry-run) dry=1 ;;
    --no-appcast) appcast=0 ;;
    -h | --help) sed -n '2,31p' "$0"; exit 0 ;;
    *) echo "release.sh: unknown option $arg" >&2; exit 2 ;;
  esac
done

say() { echo "release.sh: $*" >&2; }
fail() { say "$*"; exit 1; }

# Where the feed and the images are served (the site's worker/README.md).
site_url="https://wibble.pet"
site="${WIBBLE_SITE_DIR:-$HOME/projects/wibble-site}"
site_feed="$site/public/appcast.xml"
site_found=0
if [ -d "$site/public" ] && [ -f "$site/wrangler.toml" ]; then
  site_found=1
fi
updates="dist/updates"

# The build numbers an appcast lists, one per line.
builds() {
  grep -oE '<sparkle:version>[^<]+</sparkle:version>|sparkle:version="[^"]+"' "$1" |
    sed -E 's/^<sparkle:version>([^<]+)<.*$/\1/; s/^sparkle:version="([^"]+)"$/\1/' |
    sort -u
}

version="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)"
[ -n "$version" ] || fail "no version in Cargo.toml"
tag="v$version"

work="$(mktemp -d "${TMPDIR:-/tmp}/wibble-release.XXXXXX")"
trap 'rm -rf "$work"' EXIT

# What a real release needs and this Mac does not have, one line each.
missing=()

# The tools, all from the Xcode Command Line Tools or macOS.
for tool in notarytool stapler; do
  xcrun --find "$tool" > /dev/null 2>&1 || missing+=("xcrun $tool: install the Xcode Command Line Tools (xcode-select --install)")
done

# The signing identity: WIBBLE_SIGN_IDENTITY, or the one Developer ID
# Application identity of the keychain. WIBBLE_SIGN_IDENTITY=- keeps a dry
# run ad hoc, away from the keychain.
identity="${WIBBLE_SIGN_IDENTITY:-}"
if [ "$identity" = "-" ]; then
  identity=""
  missing+=("a Developer ID: WIBBLE_SIGN_IDENTITY=- signs ad hoc, which Gatekeeper refuses")
elif [ -z "$identity" ]; then
  found="$(security find-identity -v -p codesigning | grep '"Developer ID Application: ' || true)"
  count="$(printf '%s' "$found" | grep -c . || true)"
  case "$count" in
    1) identity="$(printf '%s' "$found" | awk '{print $2}')"
       say "signing with $(printf '%s' "$found" | sed 's/^[^"]*//')" ;;
    0) missing+=("a Developer ID Application certificate in the login keychain (Xcode > Settings > Accounts > Manage Certificates > + > Developer ID Application), or WIBBLE_SIGN_IDENTITY") ;;
    *) missing+=("$count Developer ID Application identities in the keychain: set WIBBLE_SIGN_IDENTITY to the SHA-1 of one (security find-identity -v -p codesigning)") ;;
  esac
fi

# The notary credentials.
notary=()
if [ -n "${WIBBLE_NOTARY_PROFILE:-}" ]; then
  notary=(--keychain-profile "$WIBBLE_NOTARY_PROFILE")
elif [ -n "${WIBBLE_NOTARY_KEY:-}${WIBBLE_NOTARY_KEY_ID:-}${WIBBLE_NOTARY_ISSUER:-}" ]; then
  unset_vars=()
  for var in WIBBLE_NOTARY_KEY WIBBLE_NOTARY_KEY_ID WIBBLE_NOTARY_ISSUER; do
    [ -n "${!var:-}" ] || unset_vars+=("$var")
  done
  if [ "${#unset_vars[@]}" -gt 0 ]; then
    missing+=("WIBBLE_NOTARY_KEY, WIBBLE_NOTARY_KEY_ID and WIBBLE_NOTARY_ISSUER go together: ${unset_vars[*]} unset")
  elif [ ! -f "$WIBBLE_NOTARY_KEY" ]; then
    missing+=("WIBBLE_NOTARY_KEY is $WIBBLE_NOTARY_KEY, which is not a file (the AuthKey_<id>.p8 from App Store Connect)")
  else
    notary=(--key "$WIBBLE_NOTARY_KEY" --key-id "$WIBBLE_NOTARY_KEY_ID" --issuer "$WIBBLE_NOTARY_ISSUER")
  fi
else
  missing+=("notary credentials: WIBBLE_NOTARY_PROFILE=wibble-notary (made once with: xcrun notarytool store-credentials wibble-notary --key <AuthKey.p8> --key-id <id> --issuer <issuer>), or WIBBLE_NOTARY_KEY=<AuthKey.p8> WIBBLE_NOTARY_KEY_ID=<id> WIBBLE_NOTARY_ISSUER=<issuer>")
fi

# The update key.
public_key="$(plutil -extract SUPublicEDKey raw packaging/Info.plist)"
key_set=0
if [[ "$public_key" =~ ^[A-Za-z0-9+/]{43}=$ ]]; then
  key_set=1
else
  missing+=("the Sparkle public key: SUPublicEDKey in packaging/Info.plist is $public_key; paste what vendor/sparkle/<version>/bin/generate_keys --account wibble prints")
fi

# The commit the build counts and names.
if [ -n "$(git status --porcelain)" ]; then
  missing+=("a clean working tree: the build is named after the commit, so commit or stash the changes first")
fi

if [ "${#missing[@]}" -gt 0 ] && [ "$dry" -eq 0 ]; then
  say "not releasing $version: this Mac lacks"
  for line in "${missing[@]}"; do say "  - $line"; done
  say "scripts/release.sh --dry-run runs everything else."
  exit 1
fi

if [ "$dry" -eq 1 ]; then
  say "release $version ($tag), dry run"
else
  say "release $version ($tag)"
fi
if [ "$dry" -eq 0 ] && [ "$appcast" -eq 1 ] && [ ! -f "$updates/appcast.xml" ] &&
  { [ "$site_found" -eq 0 ] || [ ! -f "$site_feed" ]; }; then
  say "no $updates/appcast.xml and no site feed: the appcast will list this version only."
  say "  Unless it is the first release, stop now (Ctrl-C) and fetch the published one:"
  say "  mkdir -p $updates && curl -fsSL $site_url/appcast.xml -o $updates/appcast.xml"
fi
sparkle="$(scripts/sparkle.sh)"

# 1. The app.
real_sign=0
if [ -n "$identity" ]; then
  real_sign=1
fi
if [ "$real_sign" -eq 1 ] && [ "$key_set" -eq 1 ]; then
  app="$(WIBBLE_RELEASE=1 WIBBLE_SIGN_IDENTITY="$identity" scripts/bundle.sh)"
elif [ "$real_sign" -eq 1 ]; then
  say "dry run: no Sparkle key, so not a release build; signed all the same"
  app="$(WIBBLE_SIGN_IDENTITY="$identity" scripts/bundle.sh)"
else
  say "dry run: no Developer ID, so signed ad hoc"
  app="$(env -u WIBBLE_SIGN_IDENTITY -u WIBBLE_RELEASE scripts/bundle.sh)"
fi
[ -d "$app/Contents/Frameworks/Sparkle.framework" ] || fail "$app has no Sparkle.framework"
codesign --verify --deep --strict "$app" || fail "the app's signature does not verify"
built="$(plutil -extract CFBundleVersion raw "$app/Contents/Info.plist")"
# Sparkle ranks versions by build number, the commit count (bundle.sh): a
# build from a shorter history (a one-commit public copy) would never
# reach the feed's users, and its own users would be offered the older
# version as an update.
for feed in "$updates/appcast.xml" "$site_feed"; do
  [ -f "$feed" ] || continue
  top="$( (builds "$feed" || true) | sort -n | tail -n 1)"
  if [ -n "$top" ] && [ "$built" -lt "$top" ]; then
    if [ "$dry" -eq 1 ]; then
      say "dry run: build $built is below $top in $feed; a release would stop here"
    else
      fail "build $built is below $top in $feed: build from the history the feed was made from"
    fi
  fi
done
if [ "$real_sign" -eq 1 ]; then
  details="$(codesign -dvv "$app" 2>&1)"
  grep -q '^Authority=Developer ID Application: ' <<< "$details" ||
    fail "the app is not signed with a Developer ID Application certificate"
  grep -q 'flags=.*runtime' <<< "$details" || fail "the app is not signed with the hardened runtime"
  grep -q '^Timestamp=' <<< "$details" || fail "the app's signature has no secure timestamp"
fi

# Sends $1 to Apple's notary service and waits for its verdict.
notarize() {
  local file="$1" out="$work/notary.json" id status
  say "notarizing $(basename "$file") (a few minutes)"
  xcrun notarytool submit "$file" "${notary[@]}" --wait --timeout 1h --output-format json > "$out" ||
    true
  id="$(plutil -extract id raw "$out" 2> /dev/null || true)"
  status="$(plutil -extract status raw "$out" 2> /dev/null || true)"
  if [ "$status" != "Accepted" ]; then
    mkdir -p dist
    if [ -n "$id" ]; then
      xcrun notarytool log "$id" "${notary[@]}" "dist/notary-$id.json" > /dev/null 2>&1 || true
      fail "notarization of $(basename "$file") ended ${status:-without a verdict} (submission $id): Apple's log is in dist/notary-$id.json"
    fi
    fail "notarization of $(basename "$file") did not go through: $(cat "$out")"
  fi
  say "accepted (submission $id)"
}

# 2. The app notarized and stapled, so it opens offline once copied out of
# the image, and after Sparkle installs it.
if [ "$dry" -eq 0 ]; then
  ditto -c -k --keepParent "$app" "$work/Wibble.zip"
  notarize "$work/Wibble.zip"
  xcrun stapler staple -q "$app"
  xcrun stapler validate -q "$app" || fail "the app's ticket does not validate"
fi

# 3. The image, signed, notarized and stapled.
image="$(scripts/dmg.sh --app "$app")"
if [ "$real_sign" -eq 1 ]; then
  codesign --force --sign "$identity" --timestamp "$image"
else
  codesign --force --sign - "$image"
fi
codesign --verify --strict "$image" || fail "the image's signature does not verify"
if [ "$dry" -eq 0 ]; then
  notarize "$image"
  xcrun stapler staple -q "$image"
  xcrun stapler validate -q "$image" || fail "the image's ticket does not validate"
fi

# 4. What Gatekeeper says of them.
gatekeeper() {
  local what="$1"
  shift
  if spctl "$@" > "$work/spctl.txt" 2>&1; then
    say "Gatekeeper accepts the $what: $(tr '\n' ' ' < "$work/spctl.txt")"
  elif [ "$dry" -eq 1 ]; then
    say "Gatekeeper rejects the $what, as it should without Developer ID and notarization: $(tr '\n' ' ' < "$work/spctl.txt")"
  else
    fail "Gatekeeper rejects the $what: $(cat "$work/spctl.txt")"
  fi
}
gatekeeper app --assess --type execute -vv "$app"
gatekeeper image --assess --type open --context context:primary-signature -vv "$image"

# 5. The sha256 and the cask.
sha256="$(shasum -a 256 "$image" | cut -d ' ' -f 1)"
# The cask without the template's own header.
sed -e '/^cask /,$!d' -e "s/\"__VERSION__\"/\"$version\"/" -e "s/\"__SHA256__\"/\"$sha256\"/" \
  packaging/homebrew/wibble.rb > dist/wibble.rb
if grep -q '__' dist/wibble.rb; then fail "dist/wibble.rb still has a placeholder"; fi
say "cask written to dist/wibble.rb"

# 6. The appcast: every image Sparkle should offer sits in dist/updates/
# with the appcast it keeps up to date. Signing the new entry reads the
# private EdDSA key from the keychain. The site serves it as
# $site_url/appcast.xml and each image as $site_url/dl/<file>. Release
# notes go inside the feed: /dl/ serves only the images, and the site
# shows the notes it finds there.
# --maximum-versions 0: every release stays in the feed (the default keeps
# three), as the site tells installed versions apart by its items.
appcast_command=("$sparkle/bin/generate_appcast" --download-url-prefix "$site_url/dl/" --link "$site_url" --embed-release-notes --maximum-versions 0)
if [ -n "${WIBBLE_SPARKLE_KEY_FILE:-}" ]; then
  # The private key as a file instead of the keychain (the release workflow).
  appcast_command+=(--ed-key-file "$WIBBLE_SPARKLE_KEY_FILE")
else
  # Wibble's own key, kept in the keychain under its own account so that it
  # is never another app's (generate_keys --account wibble).
  appcast_command+=(--account "${WIBBLE_SPARKLE_ACCOUNT:-wibble}")
fi
appcast_command+=("$updates")
copied=0
if [ "$appcast" -eq 0 ]; then
  say "appcast left alone (--no-appcast)"
elif [ "$dry" -eq 1 ]; then
  say "dry run: the appcast would be made with: ${appcast_command[*]}"
  if [ "$site_found" -eq 1 ]; then
    say "dry run: then copied to $site_feed"
  else
    say "dry run: no site checkout at $site (WIBBLE_SITE_DIR), so the appcast would not be copied there"
  fi
else
  mkdir -p "$updates"
  if [ ! -f "$updates/appcast.xml" ] && [ "$site_found" -eq 1 ] && [ -f "$site_feed" ]; then
    cp "$site_feed" "$updates/appcast.xml"
    say "no $updates/appcast.xml: starting from the site's $site_feed, to keep the earlier versions"
  elif [ ! -f "$updates/appcast.xml" ]; then
    say "no $updates/appcast.xml: a new one is made, with this version only"
  fi
  cp "$image" "$updates/"
  "${appcast_command[@]}"
  grep -q "sparkle:version=\"$built\"\|<sparkle:version>$built</sparkle:version>" "$updates/appcast.xml" ||
    fail "$updates/appcast.xml has no entry for build $built"
  say "appcast: $updates/appcast.xml"

  # The site's copy is the published feed: never drop a version it lists.
  if [ "$site_found" -eq 1 ]; then
    lost=""
    if [ -f "$site_feed" ]; then
      lost="$(comm -23 <(builds "$site_feed") <(builds "$updates/appcast.xml") | tr '\n' ' ')"
    fi
    if [ -n "$lost" ]; then
      say "NOT copied to $site_feed: it lists builds the new appcast lacks (${lost% }). Start from the site's feed, then copy it back:"
      say "  cp \"$site_feed\" $updates/appcast.xml && ${appcast_command[*]} && cp $updates/appcast.xml \"$site_feed\""
    else
      cp "$updates/appcast.xml" "$site_feed"
      copied=1
      say "appcast copied to $site_feed (not committed, not deployed)"
    fi
  else
    say "no site checkout at $site (WIBBLE_SITE_DIR): copy $updates/appcast.xml to public/appcast.xml in the site's checkout"
  fi
fi

if [ "$dry" -eq 1 ]; then
  if [ "${#missing[@]}" -gt 0 ]; then
    say "dry run done; a real release still needs:"
    for line in "${missing[@]}"; do say "  - $line"; done
  else
    say "dry run done; nothing is missing for a real release"
  fi
else
  # What is left, in this order: the feed must not name an image the
  # bucket does not have yet.
  site_shown="$site"
  [ "$site_found" -eq 1 ] || site_shown="<the site's checkout>"
  say "next:"
  say "  1. upload the image to the R2 bucket, from the site's checkout (its wrangler.toml names the account):"
  say "     cd \"$site_shown\" && wrangler r2 object put wibble-downloads/$(basename "$image") --file=\"$image\" --remote --content-type=application/x-apple-diskimage"
  if [ "$copied" -eq 1 ]; then
    say "  2. deploy the site, which now has the new public/appcast.xml (commit it there too):"
  else
    say "  2. put $updates/appcast.xml in the site's public/appcast.xml, then deploy the site (commit it there too):"
  fi
  say "     cd \"$site_shown\" && pnpm build:strict && wrangler deploy"
  say "  3. copy dist/wibble.rb to Casks/wibble.rb in AThevon/homebrew-tap, commit and push"
  say "  4. tag the release: git tag $tag && git push origin $tag"
fi
echo "$image"
echo "sha256 $sha256"
