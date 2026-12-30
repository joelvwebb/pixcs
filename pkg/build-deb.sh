#!/bin/sh
# Builds dist/pixcs_<version>_amd64.deb. All game assets are embedded in the binary.
set -eu
cd "$(dirname "$0")/.."
python3 website/changes.py deb > /dev/null      # stops here when the notes for this version are missing
. pkg/env.sh
cargo test
# The downloads must not carry the paths of the computer they were built on. The odd separator allows spaces in them.
CARGO_ENCODED_RUSTFLAGS=$(printf -- '--remap-path-prefix=%s=/rust\037--remap-path-prefix=%s=/pixcs' "$T" "$PWD")
export CARGO_ENCODED_RUSTFLAGS
cargo build --release
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT; chmod 755 "$T"
install -Dm755 target/release/pixcs "$T/usr/games/pixcs"
install -Dm644 pkg/pixcs.desktop "$T/usr/share/applications/pixcs.desktop"
install -Dm644 pkg/pixcs.png "$T/usr/share/icons/hicolor/256x256/apps/pixcs.png"
grep -q '<id>pixcs.desktop</id>' pkg/pixcs.metainfo.xml || { echo "The store entry must be named like the menu entry, or the store shows no license"; exit 1; }
mkdir -p "$T/usr/share/metainfo"
{ grep -v "</component>" pkg/pixcs.metainfo.xml; python3 website/changes.py xml; echo "</component>"; } > "$T/usr/share/metainfo/pixcs.metainfo.xml"
chmod 644 "$T/usr/share/metainfo/pixcs.metainfo.xml"
mkdir -p "$T/usr/share/doc/pixcs"
{ printf 'Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/\nUpstream-Name: PixCS\nSource: https://github.com/joelvwebb/pixcs\n\nFiles: *\nCopyright: %s\nLicense: Expat\n' "$(sed -n 's/^Copyright (c) //p' LICENSE)"; tail -n +5 LICENSE | sed 's/^$/./;s/^/ /'; } > "$T/usr/share/doc/pixcs/copyright"
chmod 644 "$T/usr/share/doc/pixcs/copyright"
mkdir -p "$T/DEBIAN" dist
# -2 is the package revision: raise it when only the package changes, because the game and the server compare the version before it.
cat > "$T/DEBIAN/control" <<C
Package: pixcs
Version: $V-1
Architecture: amd64
Maintainer: PixCS developers <noreply@localhost>
Installed-Size: $(du -sk "$T/usr" | cut -f1)
Depends: libc6 (>= $(objdump -T target/release/pixcs | grep -v ' w ' | grep -o 'GLIBC_[0-9.]*' | sed 's/GLIBC_//' | sort -V | tail -1)), libgl1, libx11-6, libxi6, libxkbcommon0, libasound2 | libasound2t64, libssl3t64 | libssl3
Section: games
Priority: optional
Description: Pixel-art combat flight simulator, alone or with others
 PixCS, the Pixel Combat Simulator, puts you in the cockpit of a fighter in a
 war that carries on around you. The aircraft and their systems are realistic
 enough to be worth learning, and simple enough to enjoy on the first evening.
 .
 What it offers:
  * Aircraft that fly differently, with cockpits you can click
  * Game pads, joysticks, throttles and pedals, set up as you like
  * A campaign in real time, playable from both sides, where what you destroy
    stays destroyed and both air forces fly missions of their own
  * Single missions, from a first take-off to a night carrier landing
  * Multiplayer, with a server you can run at home
  * Into the Merge: dogfights with guns only, one or two on each side
  * Radar, guided weapons, wingmen, air refuelling and radio calls
  * Helmet displays and a data link in the modern jets
  * Day and night, changing weather and full-size maps
  * A complete flight manual, in the menu and in the air
  * PixCS Companion, an app with your switches and map on a phone or tablet
 .
 This version has two hundred and twenty-four aircraft, from the Spitfire and the Zero to
 the F-35 and the J-20, and twenty-four campaigns: Battle of Britain 1940, Midway 1942,
 Malta 1942, Solomons 1943, Kursk 1943, Normandy 1944, Germany 1945, Japan 1945, Korea 1951,
 the Bering Strait 1965, Vietnam 1966 and 1972, Arctic 1975, Yom Kippur 1973,
 Iran and Iraq 1980, Falklands 1982, the Baltic 1984, Central Europe 1985, Gulf 1991, Taiwan Strait 1998, and Taiwan, the Arctic,
 the Bering Strait and Korea in 2030. It plays offline unless
 you join a server.
$(python3 website/changes.py deb)
C
dpkg-deb --root-owner-group --build "$T" "dist/pixcs_${V}_amd64.deb"
