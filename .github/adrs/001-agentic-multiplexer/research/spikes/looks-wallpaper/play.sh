#!/bin/sh
# Run this in a terminal. It builds what it needs in this checkout's tmp/ the first time, and opens one window.
[ -t 0 ] && [ -t 1 ] || { echo "run this yourself, in a terminal: it opens a window in front of you" >&2; exit 1; }
here=$(cd "$(dirname "$0")" && pwd -P); W=$(git -C "$here" rev-parse --show-toplevel); P=$W/tmp/wallpaper/ph-src
make -s -C "$W" build tools || exit 1
# A ph with fx.patch, which eases the levels of the light, made from the main that the patch fits. It lives in tmp/ only:
# the real ph is not changed or installed.
BASE=45cb464
if [ ! -x "$P/target/release/ph" ] || [ "$here/fx.patch" -nt "$P/target/release/ph" ]; then
    rm -rf "$P/src" "$P/shader" "$P/tests" "$P/docs"; mkdir -p "$P"; git -C "$W" archive "$BASE" | tar -x -C "$P"; ln -sfn "$W/deps" "$P/deps"
    patch -s -p1 -d "$P" < "$here/fx.patch" && (cd "$P" && cargo build --release --locked --quiet) || { rm -f "$P/target/release/ph"; echo "could not build it" >&2; exit 1; }
fi
[ -x "$W/tmp/venv/bin/python" ] || python3 -m venv "$W/tmp/venv"
"$W/tmp/venv/bin/python" -c "import moderngl, numpy, PIL, pyte" 2>/dev/null || "$W/tmp/venv/bin/python" -m pip install --quiet moderngl numpy pillow pyte || exit 1
exec "$W/tmp/venv/bin/python" -B "$here/play.py"
