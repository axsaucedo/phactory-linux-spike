#!/bin/sh
# Build against the prebuilt libghostty-vt vt-1.1.0 xcframework (no Zig).
# Download: https://release.files.ghostty.org/libghostty-vt/1.1.0/ghostty-vt-1.1.0.xcframework.zip
# (checksum in SHA256SUMS next to it), unzip to $GHOSTTY_XC.
set -e
: "${GHOSTTY_XC:=$(git rev-parse --show-toplevel)/tmp/ghostty/ghostty-vt.xcframework/macos-arm64_x86_64}"
export GHOSTTY_LIB_DIR=$GHOSTTY_XC GHOSTTY_INCLUDE_DIR=$GHOSTTY_XC/Headers
cd "$(dirname "$0")"
cargo build --release --ignore-rust-version "$@"
