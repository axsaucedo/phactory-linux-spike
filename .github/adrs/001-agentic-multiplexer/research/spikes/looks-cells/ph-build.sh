#!/bin/sh
# Build the patched ph (a copy of this repository's src plus ph-fx.patch and the picture layer from fx/) in tmp/ph-fx.
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../../../../.." && pwd); p="$root/tmp/ph-fx"
for d in "$root/deps/ghostty-vt" "$root/../../../deps/ghostty-vt"; do [ -z "$GHOSTTY_DIR" ] && [ -d "$d" ] && GHOSTTY_DIR=$d; done
[ -n "$GHOSTTY_DIR" ] || { echo "run make setup first, or set GHOSTTY_DIR"; exit 1; }
rm -rf "$p"; mkdir -p "$p/skills"
cp -R "$root/src" "$root/Cargo.toml" "$root/Cargo.lock" "$root/build.rs" "$p/"; cp -R "$root/skills/ph" "$p/skills/"
for f in gfx tex; do { echo '#![allow(dead_code)]'; cat "$here/fx/src/$f.rs"; } > "$p/src/$f.rs"; done
patch -s -p1 -d "$p" < "$here/ph-fx.patch"
cd "$p" && GHOSTTY_DIR=$GHOSTTY_DIR cargo build --release
