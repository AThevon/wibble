#!/usr/bin/env bash
# Builds Wibble.app from this checkout: a release build, the Info.plist from
# packaging/Info.plist, the creature's assets, the icon
# (packaging/AppIcon.icns, scripts/icon.sh), the licences
# (THIRD-PARTY-NOTICES.txt, scripts/notices.py; LICENSE, ASSETS-LICENSE.md),
# Sparkle.framework when scripts/sparkle.sh fetched it, and a signature,
# inside out: ad hoc, or the identity that WIBBLE_SIGN_IDENTITY names, with
# a secure timestamp.
#
# WIBBLE_RELEASE=1 builds the app to distribute: signed with Developer ID
# (WIBBLE_SIGN_IDENTITY, or the one "Developer ID Application" identity of
# the keychain), Sparkle embedded and a real SUPublicEDKey in the Info.plist,
# or it stops.
#
# Usage: scripts/bundle.sh [--install]
#   --install  also copies the app to ~/Applications/Wibble.app, unless an
#              app with another bundle id is already there.
# Prints the app's path. Apple Silicon only.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

install=0
for arg in "$@"; do
  case "$arg" in
    --install) install=1 ;;
    -h | --help) sed -n '2,18p' "$0"; exit 0 ;;
    *) echo "bundle.sh: unknown option $arg" >&2; exit 2 ;;
  esac
done

say() { echo "bundle.sh: $*" >&2; }
fail() { say "$*"; exit 1; }

release=0
case "${WIBBLE_RELEASE:-}" in
  "" | 0) ;;
  1) release=1 ;;
  *) fail "WIBBLE_RELEASE is ${WIBBLE_RELEASE}: 1 for a release, unset otherwise" ;;
esac

template="packaging/Info.plist"
entitlements="packaging/Wibble.entitlements"
creatures="assets/creatures"
icon="packaging/AppIcon.icns"
notices="THIRD-PARTY-NOTICES.txt"

# One bundle id: the code's constant and the template's must agree.
code_id="$(sed -n 's/^pub const BUNDLE_ID: &str = "\(.*\)";$/\1/p' src/paths.rs)"
plist_id="$(plutil -extract CFBundleIdentifier raw "$template")"
[ -n "$code_id" ] || fail "no BUNDLE_ID in src/paths.rs"
[ "$code_id" = "$plist_id" ] ||
  fail "src/paths.rs says $code_id but $template says $plist_id"

# The public half of the update signing key (scripts/release.sh, docs/releasing.md).
public_key="$(plutil -extract SUPublicEDKey raw "$template")"
if [ "$release" -eq 1 ] && ! [[ "$public_key" =~ ^[A-Za-z0-9+/]{43}=$ ]]; then
  fail "$template has no Sparkle public key yet (SUPublicEDKey is $public_key): paste the one Sparkle's generate_keys --account wibble printed (docs/releasing.md)"
fi

# The signing identity: WIBBLE_SIGN_IDENTITY, else for a release the one
# Developer ID Application identity of the keychain, else ad hoc.
identity="${WIBBLE_SIGN_IDENTITY:-}"
# A dev Mac signs its builds with one Apple Development identity, named by
# its hash in .dev-sign-identity (not in git): every rebuild is then the
# same app to macOS, which keeps the permissions it gave.
if [ -z "$identity" ] && [ "$release" -eq 0 ] && [ -f .dev-sign-identity ]; then
  identity="$(tr -d '[:space:]' < .dev-sign-identity)"
  say "signing with the identity of .dev-sign-identity"
fi
if [ -z "$identity" ] && [ "$release" -eq 1 ]; then
  found="$(security find-identity -v -p codesigning | grep '"Developer ID Application: ' || true)"
  count="$(printf '%s' "$found" | grep -c . || true)"
  case "$count" in
    1) identity="$(printf '%s' "$found" | awk '{print $2}')"
       say "using $(printf '%s' "$found" | sed 's/^[^"]*//')" ;;
    0) fail "no Developer ID Application identity in the keychain: create one (docs/releasing.md) or set WIBBLE_SIGN_IDENTITY" ;;
    *) fail "$count Developer ID Application identities in the keychain: set WIBBLE_SIGN_IDENTITY to one of them" ;;
  esac
fi
identity="${identity:--}"
[ "$release" -eq 0 ] || [ "$identity" != "-" ] || fail "a release is not signed ad hoc: unset WIBBLE_SIGN_IDENTITY or name a Developer ID"

sparkle="$(scripts/sparkle.sh --path || true)"
[ "$release" -eq 0 ] || [ -n "$sparkle" ] || fail "a release embeds Sparkle: run scripts/sparkle.sh first"

version="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)"
[ -n "$version" ] || fail "no version in Cargo.toml"
# The build number is the commit count: a whole number that grows with
# every commit, as CFBundleVersion must be. Outside git it is 0.
if git rev-parse --is-inside-work-tree > /dev/null 2>&1; then
  build="$(git rev-list --count HEAD)"
  commit="$(git rev-parse --short HEAD)"
else
  build=0
  commit=unknown
fi

[ -f "$icon" ] || fail "no $icon: scripts/icon.sh makes it"
icon_name="$(plutil -extract CFBundleIconFile raw "$template")"
[ "$icon_name" = "$(basename "$icon" .icns)" ] ||
  fail "$template names the icon $icon_name, not $(basename "$icon" .icns)"

say "building $version ($build, $commit)"
cargo build --release
# The notices list what this build links: a dependency that changed since
# they were written stops a release, and is said for any other build.
[ -f "$notices" ] || fail "no $notices: scripts/notices.py writes it"
if ! scripts/notices.py --check; then
  [ "$release" -eq 0 ] || fail "$notices is out of date: run scripts/notices.py and commit it"
  say "$notices is out of date (scripts/notices.py writes it): bundled as it is"
fi
binary="target/release/wibble"
archs="$(lipo -archs "$binary")"
[ "$archs" = "arm64" ] || fail "$binary is built for '$archs', not arm64"

app="target/release/Wibble.app"
contents="$app/Contents"
rm -rf "$app"
mkdir -p "$contents/MacOS" "$contents/Resources/creatures"
cp "$binary" "$contents/MacOS/wibble"
sed -e "s/__VERSION__/$version/" -e "s/__BUILD__/$build/" -e "s/__COMMIT__/$commit/" \
  "$template" > "$contents/Info.plist"
plutil -lint -s "$contents/Info.plist" || fail "the filled Info.plist does not read"
# The jelly must be whole; every other kind of wibble whose folder is
# there goes in with what it holds (docs/creature.md, "Kinds"): its GLB,
# meta, its own play, masks and props, never its previews or validation report.
for file in jelly.glb jelly.meta.json jelly_masks.png prop_dish.glb prop_marble.glb prop_foam.glb; do
  [ -f "$creatures/jelly/$file" ] || fail "missing $creatures/jelly/$file"
done
for folder in "$creatures"/*/; do
  folder="${folder%/}"
  kind="$(basename "$folder")"
  [ -f "$folder/$kind.glb" ] || { say "skipping $folder: no $kind.glb"; continue; }
  mkdir -p "$contents/Resources/creatures/$kind"
  for file in "$folder"/*.glb "$folder"/*.meta.json "$folder"/*.play.json "$folder"/*_masks.png; do
    if [ -f "$file" ]; then cp "$file" "$contents/Resources/creatures/$kind/"; fi
  done
  say "creature $kind: $(ls "$contents/Resources/creatures/$kind" | tr '\n' ' ')"
done
for lang in en fr; do
  mkdir -p "$contents/Resources/$lang.lproj"
  cp "packaging/$lang.lproj/InfoPlist.strings" "$contents/Resources/$lang.lproj/"
done
cp "$icon" "$contents/Resources/"
# The licences: what Settings > General > About > Licences opens, Wibble's
# own and the creatures' beside it.
cp "$notices" "$contents/Resources/"
cp LICENSE "$contents/Resources/LICENSE.txt"
cp ASSETS-LICENSE.md "$contents/Resources/"

# Sparkle, without its XPC services: they only serve sandboxed apps, and
# Wibble is not sandboxed.
if [ -n "$sparkle" ]; then
  mkdir -p "$contents/Frameworks"
  ditto "$sparkle/Sparkle.framework" "$contents/Frameworks/Sparkle.framework"
  rm -rf "$contents/Frameworks/Sparkle.framework/Versions/B/XPCServices" \
    "$contents/Frameworks/Sparkle.framework/XPCServices"
  say "embedding Sparkle $(plutil -extract CFBundleShortVersionString raw \
    "$contents/Frameworks/Sparkle.framework/Resources/Info.plist")"
else
  say "no Sparkle (scripts/sparkle.sh fetches it): this app cannot update itself"
fi

# Signs one piece of code: the hardened runtime always, a secure timestamp
# with a real identity (notarization needs it).
sign() {
  local flags=(--force --sign "$identity" --options runtime)
  if [ "$identity" != "-" ]; then
    flags+=(--timestamp)
  fi
  codesign "${flags[@]}" "$@"
}

if [ "$identity" = "-" ]; then
  say "signing ad hoc"
else
  say "signing as $identity"
fi
# Inside out: what a framework holds (XPC services, helper apps, helper
# tools), then the framework, then the app.
if [ -d "$contents/Frameworks" ]; then
  for framework in "$contents/Frameworks"/*.framework; do
    if ! [ -d "$framework" ]; then continue; fi
    current="$framework/Versions/Current"
    for xpc in "$current"/XPCServices/*.xpc; do
      if [ -d "$xpc" ]; then sign --preserve-metadata=entitlements "$xpc"; fi
    done
    for helper in "$current"/*.app; do
      if [ -d "$helper" ]; then sign "$helper"; fi
    done
    main="$(basename "$framework" .framework)"
    for tool in "$current"/*; do
      if [ -f "$tool" ] && [ -x "$tool" ] && [ "$(basename "$tool")" != "$main" ]; then
        sign "$tool"
      fi
    done
    sign "$framework"
  done
fi
# Ad hoc code has no team, so the hardened runtime's library validation
# would refuse the embedded Sparkle: a build signed ad hoc (never a
# release) turns it off. A Developer ID signs both with the same team.
signed_with="$entitlements"
if [ "$identity" = "-" ] && [ -n "$sparkle" ]; then
  signed_with="$(mktemp "${TMPDIR:-/tmp}/wibble-dev-entitlements.XXXXXX")"
  cp "$entitlements" "$signed_with"
  /usr/libexec/PlistBuddy -c "Add :com.apple.security.cs.disable-library-validation bool true" "$signed_with"
fi
sign --entitlements "$signed_with" "$app"
if [ "$signed_with" != "$entitlements" ]; then
  rm -f "$signed_with"
fi
codesign --verify --deep --strict "$app" || fail "the signature does not verify"

if [ "$install" -eq 1 ]; then
  dest="$HOME/Applications/Wibble.app"
  if [ -e "$dest" ]; then
    there="$(plutil -extract CFBundleIdentifier raw "$dest/Contents/Info.plist" 2> /dev/null || true)"
    if [ "$there" != "$code_id" ]; then
      fail "$dest is another app (${there:-no bundle id}), not $code_id: left as it is"
    fi
    rm -rf "$dest"
  fi
  mkdir -p "$(dirname "$dest")"
  ditto "$app" "$dest"
  say "installed at $dest"
  echo "$dest"
else
  echo "$root/$app"
fi
