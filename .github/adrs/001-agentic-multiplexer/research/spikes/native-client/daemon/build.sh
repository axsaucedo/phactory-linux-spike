#!/bin/sh
# Fetch the prebuilt libghostty-vt 1.1.0 and go-libghostty, then build bin/amux.
# Usage: ./build.sh   (run from this folder; puts downloads in <worktree>/tmp)
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
TMP=$(cd "$HERE/../../../../../../.." && pwd)/tmp
GL_COMMIT=cb560b30038f9965470cd7726b39745d3175c80f
mkdir -p "$TMP/dl" "$TMP/clones" "$TMP/pkgconfig"
if [ ! -d "$TMP/dl/ghostty-vt.xcframework" ]; then
  B=https://release.files.ghostty.org/libghostty-vt/1.1.0
  (cd "$TMP/dl" && curl -sSfLO $B/ghostty-vt-1.1.0.xcframework.zip && curl -sSfLO $B/SHA256SUMS &&
   grep xcframework.zip SHA256SUMS | shasum -a 256 -c - && unzip -q ghostty-vt-1.1.0.xcframework.zip)
fi
if [ ! -d "$TMP/clones/go-libghostty" ]; then
  git clone -q https://github.com/mitchellh/go-libghostty "$TMP/clones/go-libghostty"
  git -C "$TMP/clones/go-libghostty" checkout -q $GL_COMMIT
fi
L=$TMP/dl/ghostty-vt.xcframework/macos-arm64_x86_64
printf 'Name: libghostty-vt-static\nDescription: prebuilt vt-1.1.0\nVersion: 1.1.0\nCflags: -I%s/Headers\nLibs: %s/libghostty-vt.a\n' "$L" "$L" > "$TMP/pkgconfig/libghostty-vt-static.pc"
cd "$HERE" && PKG_CONFIG_PATH="$TMP/pkgconfig" go build -o bin/amux .
