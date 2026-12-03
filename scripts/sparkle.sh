#!/usr/bin/env bash
# Fetches Sparkle, the update framework, into vendor/sparkle/<version>/
# (gitignored, never committed): the release pinned below, downloaded from
# GitHub and checked against its sha256 before it is unpacked. Once there,
# it is not fetched again. scripts/bundle.sh embeds its Sparkle.framework,
# scripts/release.sh uses its bin/generate_appcast.
#
# Usage: scripts/sparkle.sh [--path]
#   --path  only prints the folder if it is already there (exit 1 if not),
#           without downloading anything.
# Prints the folder's path.
set -euo pipefail

# To move to another release: its version, and the sha256 of its
# Sparkle-<version>.tar.xz as GitHub lists it on the release page.
version="2.10.1"
sha256="1a856d2a9edb8e628de88121d7be04cf0e2167f8641650b78fca00b14244cf27"

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

only_path=0
for arg in "$@"; do
  case "$arg" in
    --path) only_path=1 ;;
    -h | --help) sed -n '2,11p' "$0"; exit 0 ;;
    *) echo "sparkle.sh: unknown option $arg" >&2; exit 2 ;;
  esac
done

say() { echo "sparkle.sh: $*" >&2; }
fail() { say "$*"; exit 1; }

dest="vendor/sparkle/$version"
stamp="$dest/.sha256"

if [ -d "$dest/Sparkle.framework" ] && [ "$(cat "$stamp" 2> /dev/null)" = "$sha256" ]; then
  echo "$root/$dest"
  exit 0
fi
[ "$only_path" -eq 0 ] || exit 1

url="https://github.com/sparkle-project/Sparkle/releases/download/$version/Sparkle-$version.tar.xz"
work="$(mktemp -d "${TMPDIR:-/tmp}/wibble-sparkle.XXXXXX")"
trap 'rm -rf "$work"' EXIT

say "downloading Sparkle $version"
curl -fsSL --retry 3 --connect-timeout 20 --max-time 300 -o "$work/sparkle.tar.xz" "$url" ||
  fail "could not download $url"
got="$(shasum -a 256 "$work/sparkle.tar.xz" | cut -d ' ' -f 1)"
[ "$got" = "$sha256" ] || fail "Sparkle-$version.tar.xz has sha256 $got, not the pinned $sha256: left out"

mkdir "$work/unpacked"
tar -xJf "$work/sparkle.tar.xz" -C "$work/unpacked"
for part in Sparkle.framework bin/generate_appcast bin/sign_update bin/generate_keys; do
  [ -e "$work/unpacked/$part" ] || fail "the archive has no $part"
done

rm -rf "$dest"
mkdir -p "$(dirname "$dest")"
mv "$work/unpacked" "$dest"
echo "$sha256" > "$stamp"
say "Sparkle $version is in $dest"
echo "$root/$dest"
