#!/usr/bin/env bash
# Makes the app's icon, packaging/AppIcon.icns, from a 1024 px PNG:
# packaging/AppIcon.png, or the PNG given, which then takes its place.
# Every size macOS asks for (16 to 512 points, at 1x and 2x) is scaled
# from it with sips and packed with iconutil. scripts/bundle.sh copies the
# .icns into the app.
#
# The PNG is drawn by `cargo run --release --example app_icon -- <dir>`,
# which writes three directions (docs/development.md, "The app icon"); to
# change the icon, run this script on another one and commit both files.
#
# Usage: scripts/icon.sh [path/to/icon-1024.png]
# Prints the .icns's path.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

say() { echo "icon.sh: $*" >&2; }
fail() { say "$*"; exit 1; }

source="packaging/AppIcon.png"
icns="packaging/AppIcon.icns"

case "${1:-}" in
  -h | --help) sed -n '2,13p' "$0"; exit 0 ;;
  "") ;;
  *)
    [ -f "$1" ] || fail "no file at $1"
    if ! [ "$1" -ef "$source" ]; then
      cp "$1" "$source"
      say "$source is now $1"
    fi
    ;;
esac
[ "$#" -le 1 ] || fail "one PNG at most"
[ -f "$source" ] || fail "no $source: give a 1024 px PNG"

width="$(sips -g pixelWidth "$source" | awk '/pixelWidth/ {print $2}')"
height="$(sips -g pixelHeight "$source" | awk '/pixelHeight/ {print $2}')"
[ "$width" = 1024 ] && [ "$height" = 1024 ] ||
  fail "$source is $width x $height pixels, not 1024 x 1024"

work="$(mktemp -d "${TMPDIR:-/tmp}/wibble-icon.XXXXXX")"
trap 'rm -rf "$work"' EXIT
set="$work/AppIcon.iconset"
mkdir "$set"
for points in 16 32 128 256 512; do
  sips -z "$points" "$points" "$source" --out "$set/icon_${points}x${points}.png" > /dev/null
  double=$((points * 2))
  sips -z "$double" "$double" "$source" --out "$set/icon_${points}x${points}@2x.png" > /dev/null
done
iconutil --convert icns --output "$icns" "$set"
say "$(ls "$set" | wc -l | tr -d ' ') sizes in $icns"
echo "$root/$icns"
