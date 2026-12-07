#!/bin/sh
# Builds the famidash-zero .deb from an aarch64 binary.
#
#   make-deb.sh [BINARY] [VERSION]
#
# The default binary is the workspace's aarch64 release build.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
bin=${1:-$root/target/aarch64-unknown-linux-musl/release/famidash-zero}
ver=${2:-1.0.0}
ver=${ver#v}

[ -x "$bin" ] || { echo "missing binary: $bin" >&2; exit 1; }

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

install -d "$stage/DEBIAN" \
    "$stage/usr/bin" \
    "$stage/usr/share/APPLaunch/applications" \
    "$stage/usr/share/APPLaunch/share/images" \
    "$stage/usr/share/doc/famidash-zero"

install -m 755 "$bin" "$stage/usr/bin/famidash-zero"
install -m 755 "$root/scripts/dash-rom.sh" "$stage/usr/bin/famidash-zero-rom"
install -m 644 "$here/famidash-zero.desktop" "$stage/usr/share/APPLaunch/applications/"
install -m 644 "$here/famidash-zero.png" "$stage/usr/share/APPLaunch/share/images/"
install -m 644 "$root/README.md" "$stage/usr/share/doc/famidash-zero/"
install -m 644 "$root/LICENSE" "$stage/usr/share/doc/famidash-zero/"
install -m 644 "$root/native/quicknes/LICENSE" "$stage/usr/share/doc/famidash-zero/LICENSE.quicknes"

cat > "$stage/usr/share/doc/famidash-zero/copyright" <<'COPY'
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: Famidash Zero
Source: https://github.com/jmas/famidash-zero

Files: *
Copyright: 2026 jmas
License: MIT
 The port: the app, the launcher and the C boundary around QuickNES. The
 licence text is in /usr/share/doc/famidash-zero/LICENSE.

Files: usr/bin/famidash-zero
Copyright: Shay Green and QuickNES contributors
License: LGPL-2.1-or-later
 QuickNES, the scanline NES emulator linked into this binary. The licence
 text is in /usr/share/doc/famidash-zero/LICENSE.quicknes. The source is
 at https://github.com/jmas/famidash-zero.

Comment: The Famidash ROM is not part of this package. It is the game's
 own data and has to be provided by the user.
COPY

size=$(du -sk "$stage" | cut -f1)
cat > "$stage/DEBIAN/control" <<CONTROL
Package: famidash-zero
Version: $ver
Architecture: arm64
Maintainer: jmas <jmas@users.noreply.github.com>
Installed-Size: $size
Depends: pulseaudio-utils, curl, unzip
Section: games
Priority: optional
Homepage: https://github.com/jmas/famidash-zero
Description: Famidash Zero: the real NES game in a NES core
 Famidash Zero runs the real Famidash ROM in QuickNES, so the menu, the
 levels, the portals, the physics and the music are the game's own.
 .
 The ROM is not included. Put famidash.nes in
 ~/.local/share/famidash-zero/, or run famidash-zero-rom to fetch the
 official huge nightly.
CONTROL

mkdir -p "$root/build"
deb="$root/build/famidash-zero_${ver}_arm64.deb"
dpkg-deb --root-owner-group -Zxz --build "$stage" "$deb" >/dev/null
echo "$deb"
