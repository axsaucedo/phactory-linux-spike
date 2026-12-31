#!/bin/sh
# Run this in a terminal. It builds what it needs in this checkout's tmp/ the first time, and opens one window.
# `play.sh build` only builds. Your ph, your config and your windows are not touched.
[ "$1" = build ] || { [ -t 0 ] && [ -t 1 ]; } || { echo "run this yourself, in a terminal: it opens a window in front of you" >&2; exit 1; }
here=$(cd "$(dirname "$0")" && pwd -P); W=$(git -C "$here" rev-parse --show-toplevel); P=$W/tmp/bg4/ph-src
BASE=eb214c9       # the main that patch.py fits
# The packages and the pinned libghostty-vt come from the main checkout, or are fetched here if it has none.
MAIN=$(dirname "$(git -C "$here" rev-parse --path-format=absolute --git-common-dir)")
if [ ! -x "$P/target/release/ph" ] || [ "$here/ground.glsl" -nt "$P/target/release/ph" ] || [ "$here/patch.py" -nt "$P/target/release/ph" ]; then
    mkdir -p "$P"; git -C "$W" archive "$BASE" | tar -x -C "$P"; [ -d "$MAIN/deps/ghostty-vt" ] && ln -sfn "$MAIN/deps" "$P/deps" || make -s -C "$P" setup
    python3 "$here/patch.py" && (cd "$P" && cargo build --release --locked --quiet && cargo build --release --locked --quiet --manifest-path tools/runner/Cargo.toml --target-dir target/tools) || { rm -f "$P/target/release/ph"; echo "could not build it" >&2; exit 1; }
fi
V=$MAIN/tmp/venv; [ -x "$V/bin/python" ] || { V=$W/tmp/venv; [ -x "$V/bin/python" ] || python3 -m venv "$V"; }
"$V/bin/python" -c "import moderngl, numpy, PIL, pyte" 2>/dev/null || "$V/bin/python" -m pip install --quiet moderngl numpy pillow pyte || exit 1
[ "$1" = build ] || exec "$V/bin/python" -B "$here/play.py"
