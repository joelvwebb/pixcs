#!/bin/sh
# Builds dist/pixcs-server-<version>.tar.gz, and the same with -arm64 and -armv7 for a Raspberry Pi and its like: the static server with its Docker and CasaOS files.
set -eu
cd "$(dirname "$0")/.."
. pkg/env.sh
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); R=$T
! grep -qE '^[^#]*PIXCS_ADMIN' server/*.yml || { echo 'server/*.yml holds an admin password'; exit 1; }
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT; mkdir -p "$T/pixcs-server" dist; cp server/* "$T/pixcs-server/"
one() { # the target of the compiler, the end of the file name, more flags
    # The downloads must not carry the paths of the computer they were built on. The odd separator allows spaces in them.
    CARGO_ENCODED_RUSTFLAGS=$(printf -- '--remap-path-prefix=%s=/rust\037--remap-path-prefix=%s=/pixcs\037-Cstrip=symbols%b' "$R" "$PWD" "$3"); export CARGO_ENCODED_RUSTFLAGS
    [ "$2" != none ] || unset LIBRARY_PATH      # the desktop's libraries are not for this linker
    cargo build --release --offline --no-default-features --bin pixcs-server --target "$1" --target-dir target/server
    [ "$2" != none ] || return 0
    install -m755 "target/server/$1/release/pixcs-server" "$T/pixcs-server/"; tar -C "$T" --owner=0 --group=0 -czf "dist/pixcs-server-$V$2.tar.gz" pixcs-server; ls -l "dist/pixcs-server-$V$2.tar.gz"
}
still='\037-Ctarget-feature=+crt-static'; lld="$still"'\037-Clinker=rust-lld\037-Clink-self-contained=yes'
# Android stops programs made for plain Linux, so the app of build-apk.sh takes one made for Android. x86phone is for the emulator.
ndk="$R/ndk/toolchains/llvm/prebuilt/linux-x86_64/bin"; export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ndk/aarch64-linux-android24-clang" CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$ndk/x86_64-linux-android24-clang"; pages='\037-Clink-arg=-Wl,-z,max-page-size=16384'
for k in ${*:-x86 arm64 armv7 phone}; do case $k in
    x86) one x86_64-unknown-linux-gnu '' "$still";;
    arm64) one aarch64-unknown-linux-musl -arm64 "$lld";;
    armv7) one armv7-unknown-linux-musleabihf -armv7 "$lld";;
    phone) one aarch64-linux-android none "$pages";;
    x86phone) one x86_64-linux-android none "$pages";;
esac; done
