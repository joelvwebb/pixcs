#!/bin/sh
# Builds dist/pixcs-server-<version>.tar.gz: the static server with its Docker and CasaOS files.
set -eu
cd "$(dirname "$0")/.."
. pkg/env.sh
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); X=x86_64-unknown-linux-gnu
# The downloads must not carry the paths of the computer they were built on. The odd separator allows spaces in them.
CARGO_ENCODED_RUSTFLAGS=$(printf -- '--remap-path-prefix=%s=/rust\037--remap-path-prefix=%s=/pixcs\037-Ctarget-feature=+crt-static' "$T" "$PWD")
export CARGO_ENCODED_RUSTFLAGS
cargo build --release --offline --no-default-features --bin pixcs-server --target $X --target-dir target/server
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT; ! grep -qE '^[^#]*PIXCS_ADMIN' server/*.yml || { echo 'server/*.yml holds an admin password'; exit 1; }; mkdir -p "$T/pixcs-server" dist; cp server/* "$T/pixcs-server/"; install -m755 target/server/$X/release/pixcs-server "$T/pixcs-server/"; strip "$T/pixcs-server/pixcs-server"
tar -C "$T" --owner=0 --group=0 -czf "dist/pixcs-server-$V.tar.gz" pixcs-server; ls -l "dist/pixcs-server-$V.tar.gz"
