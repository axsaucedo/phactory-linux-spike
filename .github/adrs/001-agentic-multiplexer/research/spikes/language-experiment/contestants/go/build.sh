#!/bin/sh
# Point pkg-config at the prebuilt libghostty-vt (VT=1.1.0 or 1.0.2, unpacked
# under the worktree's tmp/dl), then run the given go command.
# Usage: ./build.sh build -o bin/ph .
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
TMP=$(cd "$HERE/../../../../../../../.." && pwd)/tmp
VT=1.1.0
L=$TMP/dl/ghostty-vt.xcframework/macos-arm64_x86_64
PC=$TMP/pkgconfig-$VT
mkdir -p "$PC"
printf 'Name: libghostty-vt-static\nDescription: prebuilt vt-%s\nVersion: %s\nCflags: -I%s/Headers\nLibs: %s/libghostty-vt.a\n' "$VT" "$VT" "$L" "$L" > "$PC/libghostty-vt-static.pc"
cd "$HERE" && PKG_CONFIG_PATH="$PC" exec go "$@"
