#!/bin/sh
# A copy of ph at eb214c9 in tmp/ph with ph.patch on top, and the Python packages in tmp/venv. Needs deps/ of the main checkout.
set -e
here=$(cd "$(dirname "$0")" && pwd); W=$(git -C "$here" rev-parse --show-toplevel); main=$(dirname "$(git -C "$W" rev-parse --path-format=absolute --git-common-dir)")
[ -d "$W/tmp/ph" ] || { mkdir -p "$W/tmp/ph"; git -C "$W" archive eb214c9 src skills shell shader helper Cargo.toml Cargo.lock build.rs rust-toolchain.toml Makefile tools | tar -x -C "$W/tmp/ph"; ln -s "$main/deps" "$W/tmp/ph/deps"; (cd "$W/tmp/ph" && patch -p1 -s < "$here/ph.patch"); }
[ -d "$W/tmp/venv" ] || { uv venv -q "$W/tmp/venv"; VIRTUAL_ENV="$W/tmp/venv" uv pip install -q pillow numpy moderngl pyte resvg-py; }
swiftc -O "$here/../looks-cells/winid.swift" -o "$W/tmp/winid"
cd "$W/tmp/ph"; export CARGO_TARGET_DIR="$PWD/target"; cargo build --release --locked; CARGO_TARGET_DIR="$PWD/target/tools" cargo build --release --locked --manifest-path tools/runner/Cargo.toml
"$W/tmp/venv/bin/python" "$here/marks.py" "$W/tmp/marks"
