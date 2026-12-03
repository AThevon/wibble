#!/usr/bin/env bash
# Builds Wibble.app (scripts/bundle.sh) and packs it in a disk image,
# dist/Wibble-<version>.dmg, with a link to /Applications beside it.
#
# Usage: scripts/dmg.sh [--app <Wibble.app>]
#   --app  packs that app as it is instead of building one
#          (scripts/release.sh passes the notarized app).
# Prints the image's path.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

app=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --app)
      [ "$#" -ge 2 ] || { echo "dmg.sh: --app needs a path" >&2; exit 2; }
      app="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
      shift 2 ;;
    -h | --help) sed -n '2,8p' "$0"; exit 0 ;;
    *) echo "dmg.sh: unknown option $1" >&2; exit 2 ;;
  esac
done

if [ -z "$app" ]; then
  app="$(scripts/bundle.sh)"
fi
[ -f "$app/Contents/Info.plist" ] || { echo "dmg.sh: $app is not an app" >&2; exit 1; }
version="$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")"

staging="$(mktemp -d "${TMPDIR:-/tmp}/wibble-dmg.XXXXXX")"
trap 'rm -rf "$staging"' EXIT
ditto "$app" "$staging/Wibble.app"
ln -s /Applications "$staging/Applications"

mkdir -p dist
image="dist/Wibble-$version.dmg"
hdiutil create -quiet -volname Wibble -srcfolder "$staging" -format UDZO -ov "$image"
echo "$root/$image"
