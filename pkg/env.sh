# Source from the project root: the Rust toolchain is shared with ../roanoke, and libasound is linked without its -dev package.
T="$(cd ../roanoke/.toolchain && pwd)"
export RUSTUP_HOME="$T/rustup" CARGO_HOME="$T/cargo" PATH="$T/cargo/bin:$PATH"
mkdir -p pkg/lib; ln -sf /usr/lib/x86_64-linux-gnu/libasound.so.2 pkg/lib/libasound.so
export LIBRARY_PATH="$PWD/pkg/lib"
