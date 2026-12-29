#!/bin/sh
# Builds dist/pixcs_<version>_amd64.snap from the finished .deb, so run build-deb.sh first. Needs snapd on Ubuntu 24.04 or Zorin 18, the system the libraries below come from.
# Try it: sudo snap install --dangerous dist/pixcs_<version>_amd64.snap    Publish it: see pkg/SNAP.md
set -eu
cd "$(dirname "$0")/.."
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT; chmod 755 "$T"
mkdir -p "$T/deb" "$T/s/bin" "$T/s/lib" "$T/s/gpu-2404" "$T/s/meta/gui" "$T/s/licences"
dpkg-deb -x "dist/pixcs_${V}_amd64.deb" "$T/deb"
install -m755 "$T/deb/usr/games/pixcs" "$T/s/bin/pixcs"
cp LICENSE "$T/s/licences/pixcs"
# X input and sound: what Ubuntu's base and graphics snaps lack
L=/usr/lib/x86_64-linux-gnu
for f in $L/libXi.so.6 $L/libasound.so.2 $L/alsa-lib/libasound_module_pcm_pulse.so $L/libpulse.so.0 $L/pulseaudio/libpulsecommon-*.so $L/libsndfile.so.1 $L/libasyncns.so.0 $L/libFLAC.so.12 $L/libvorbis.so.0 $L/libvorbisenc.so.2 $L/libopus.so.0 $L/libogg.so.0 $L/libmpg123.so.0 $L/libmp3lame.so.0; do
    install -m644 "$(readlink -f "$f")" "$T/s/lib/$(basename "$f")"
    p=$(dpkg -S "$(readlink -f "$f")" | cut -d: -f1); cp "/usr/share/doc/$p/copyright" "$T/s/licences/$p"
done
printf 'pcm.!default { type pulse }\n' > "$T/s/asound.conf"
cat > "$T/s/bin/start" <<'S'
#!/bin/sh
export LD_LIBRARY_PATH="$SNAP/lib" ALSA_CONFIG_PATH="$SNAP/asound.conf" ALSA_PLUGIN_DIR="$SNAP/lib"
export PULSE_SERVER="unix:$(dirname "$XDG_RUNTIME_DIR")/pulse/native"
exec "$SNAP/gpu-2404/bin/gpu-2404-provider-wrapper" "$SNAP/bin/pixcs" "$@"
S
chmod 755 "$T/s/bin/start"
sed 's|^Icon=.*|Icon=${SNAP}/meta/gui/icon.png\nStartupWMClass=pixcs|' pkg/pixcs.desktop > "$T/s/meta/gui/pixcs.desktop"
cp pkg/pixcs.png "$T/s/meta/gui/icon.png"
{ cat <<S
name: pixcs
title: PixCS
version: '$V'
summary: Pixel-art combat flight simulator, alone or with others
license: MIT
website: https://pixcs.joelvwebb.com
contact: https://github.com/joelvwebb/pixcs/issues
issues: https://github.com/joelvwebb/pixcs/issues
source-code: https://github.com/joelvwebb/pixcs
base: core24
architectures: [amd64]
confinement: strict
grade: stable
plugs:
  gpu-2404: { interface: content, target: \$SNAP/gpu-2404, default-provider: mesa-2404 }
apps:
  pixcs:
    command: bin/start
    plugs: [x11, desktop, desktop-legacy, opengl, audio-playback, joystick, network, network-bind]
description: |
S
dpkg-deb -f "dist/pixcs_${V}_amd64.deb" Description | sed '1d;s/^ \.$//;s/^ //;s/^\(.\)/  \1/' | awk '(n += length + 1) < 3900 { print; next } { print "  And more: https://pixcs.joelvwebb.com/changes.html"; exit }'; } > "$T/s/meta/snap.yaml"
snap pack "$T/s" dist
