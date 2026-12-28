#!/bin/sh
# Builds dist/pixcs-<version>-windows-setup.exe on Linux, the installer for Windows.
# Needs the Rust target x86_64-pc-windows-gnu, and MinGW-w64 and NSIS, unpacked from the Ubuntu packages into mingw and nsis in ../roanoke/.toolchain.
# The tests run in build-deb.sh, so run that too.
set -eu
cd "$(dirname "$0")/.."
. pkg/env.sh
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
B=$(mktemp -d); trap 'rm -rf "$B"' EXIT
ln -s "$T/mingw/usr" "$B/m"; X="$B/m/bin/x86_64-w64-mingw32"       # the tools cannot bear a space in their path
python3 -c "from PIL import Image; Image.open('pkg/pixcs.png').save('$B/pixcs.ico', sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])"
cat > "$B/pixcs.rc" <<R
1 ICON "$B/pixcs.ico"
1 VERSIONINFO FILEVERSION $(echo "$V" | tr . ,),0 PRODUCTVERSION $(echo "$V" | tr . ,),0 { BLOCK "StringFileInfo" { BLOCK "040904b0" { VALUE "FileDescription", "PixCS, Pixel Combat Simulator" VALUE "ProductName", "PixCS" VALUE "FileVersion", "$V" VALUE "ProductVersion", "$V" } } BLOCK "VarFileInfo" { VALUE "Translation", 0x409, 1200 } }
R
"$X-windres" --preprocessor "$X-gcc-win32" --preprocessor-arg=-E --preprocessor-arg=-xc --preprocessor-arg=-DRC_INVOKED "$B/pixcs.rc" -O coff -o "$B/pixcs.o"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$X-gcc-win32"
CARGO_ENCODED_RUSTFLAGS=$(printf -- '--remap-path-prefix=%s=/rust\037--remap-path-prefix=%s=/pixcs\037-Clink-arg=%s\037-Clink-arg=-Wl,--stack,16777216' "$T" "$PWD" "$B/pixcs.o")      # as much stack as on Linux and more
export CARGO_ENCODED_RUSTFLAGS
cargo build --offline --release --bin pixcs --target x86_64-pc-windows-gnu
mkdir -p dist; cp target/x86_64-pc-windows-gnu/release/pixcs.exe LICENSE "$B"; ln -s "$T/nsis/usr" "$B/n"
NSISDIR="$B/n/share/nsis" "$B/n/bin/makensis" -V2 -DVERSION="$V" -DFROM="$B" -DOUT="$PWD/dist/pixcs-$V-windows-setup.exe" pkg/installer.nsi; ls -la "dist/pixcs-$V-windows-setup.exe"
