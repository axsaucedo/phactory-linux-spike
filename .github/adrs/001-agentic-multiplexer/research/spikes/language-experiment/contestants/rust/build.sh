#!/bin/sh
# Build ph against the prebuilt libghostty-vt xcframework (no Zig).
# GHOSTTY_DIR is a folder with lib/libghostty-vt.a and include/ghostty/vt.h, made
# from https://release.files.ghostty.org/libghostty-vt/1.1.0/ghostty-vt-1.1.0.xcframework.zip
# (checksum in SHA256SUMS next to it). Default: <worktree>/tmp/ghostty/install-1.1.0.
set -e
: "${GHOSTTY_DIR:=$(git rev-parse --show-toplevel)/tmp/ghostty/install-1.1.0}"
export GHOSTTY_DIR
cd "$(dirname "$0")"
exec cargo "${@:-build}" 
