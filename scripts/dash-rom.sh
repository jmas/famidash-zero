#!/bin/sh
# Puts the Famidash ROM where the app looks for it.
#
#   scripts/dash-rom.sh              the huge nightly, every level
#   scripts/dash-rom.sh ROM.nes      a ROM you already have
#
# The app reads ~/.local/share/famidash-zero/famidash.nes. The ROM is not
# in this repository.
set -eu
dir=${HOME:?}/.local/share/famidash-zero
mkdir -p "$dir"
dst=$dir/famidash.nes

if [ "$#" -gt 0 ]; then
    cp "$1" "$dst"
else
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    url=https://nightly.link/tfdsoft/famidash/workflows/main/main/famidash.huge.nes.zip
    echo "fetching $url"
    curl -fsSL -o "$tmp/rom.zip" "$url"
    entry=$(unzip -Z1 "$tmp/rom.zip" | awk '/\.nes$/ { print; exit }')
    [ -n "$entry" ] || { echo "the download has no .nes file" >&2; exit 1; }
    unzip -p "$tmp/rom.zip" "$entry" > "$dst"
fi

magic=$(head -c 4 "$dst" | od -An -tx1 | tr -d ' \n')
[ "$magic" = "4e45531a" ] || { echo "not a NES ROM: $dst" >&2; exit 1; }
chmod 644 "$dst"
echo "$dst"
