#!/bin/sh
# Point pkg-config at the prebuilt libghostty-vt 1.1.0 (see ../tui-client/build.sh
# for fetching it), then run the given go command. Usage: ./build.sh test ./...
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
TMP=$(cd "$HERE/../../../../../.." && pwd)/tmp
L=$TMP/dl/ghostty-vt.xcframework/macos-arm64_x86_64
mkdir -p "$TMP/pkgconfig"
printf 'Name: libghostty-vt-static\nDescription: prebuilt vt-1.1.0\nVersion: 1.1.0\nCflags: -I%s/Headers\nLibs: %s/libghostty-vt.a\n' "$L" "$L" > "$TMP/pkgconfig/libghostty-vt-static.pc"
cd "$HERE" && PKG_CONFIG_PATH="$TMP/pkgconfig" exec go "$@"
