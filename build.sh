#!/bin/sh
# Builds the executable for each processor into bin/. Needs Rust and, only once:
#   rustup target add aarch64-unknown-linux-musl armv7-unknown-linux-musleabihf x86_64-unknown-linux-musl
set -e
cd "$(dirname "$0")"; mkdir -p bin; base=${CARGO_TARGET_DIR:-target}
for t in ${*:-aarch64-unknown-linux-musl armv7-unknown-linux-musleabihf x86_64-unknown-linux-musl}; do
  cargo build --quiet --release --locked --target "$t" --target-dir "$base"
  cp "$base/$t/release/dock" "bin/dock-${t%%-*}"
done
