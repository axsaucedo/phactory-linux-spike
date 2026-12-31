#!/bin/sh
# The sandbox, the stand-ins and the five scenes: run.sh [--no-model] [--play] and what else day.py takes.
set -e
cd "$(dirname "$0")"
root=$(git rev-parse --show-toplevel)
[ -x "$root/target/release/ph" ] || make -C "$root" build
[ -x "$root/target/tools/release/phfake" ] || cargo build --release --manifest-path "$root/tools/runner/Cargo.toml" --target-dir "$root/target/tools"
case "$*" in *pyd.py*) with="--with pydantic-ai-harness==1.0.0 --with pydantic-ai-slim[openai]==2.84.0" ;; esac
exec uv run --no-project --python 3.13 $with python -B day.py "$@"
