#!/bin/sh
# Build the patched ph: a copy of this repository's source in ./tmp/ph with ph.patch on top.
set -e
here=$(cd "$(dirname "$0")" && pwd); W=$(git -C "$here" rev-parse --show-toplevel)
base=e9d884a
[ -d "$W/tmp/ph" ] || { mkdir -p "$W/tmp/ph"; git -C "$W" archive $base src skills Cargo.toml Cargo.lock build.rs rust-toolchain.toml Makefile tools | tar -x -C "$W/tmp/ph"; (cd "$W/tmp/ph" && patch -p1 -s < "$here/ph.patch"); }
cd "$W/tmp/ph"; make build
