#!/bin/sh
# Builds the executable for each processor into bin/. Needs Rust and, only once:
# With "x86_64-pc-windows-gnu" it builds the one for Windows, which also needs mingw-w64.
#   rustup target add aarch64-unknown-linux-musl armv7-unknown-linux-musleabihf x86_64-unknown-linux-musl
set -e
cd "$(dirname "$0")"; mkdir -p bin; base=${CARGO_TARGET_DIR:-target}
for t in ${*:-aarch64-unknown-linux-musl armv7-unknown-linux-musleabihf x86_64-unknown-linux-musl}; do
  cargo build --quiet --release --locked --target "$t" --target-dir "$base"
  case $t in *windows*) cp "$base/$t/release/jogakbo.exe" bin/jogakbo.exe;;
    *apple*) cp "$base/$t/release/jogakbo" "bin/jogakbo-macos-${t%%-*}";;
    *) cp "$base/$t/release/jogakbo" "bin/jogakbo-${t%%-*}";; esac
done
