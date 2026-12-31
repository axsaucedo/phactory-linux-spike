#!/bin/sh
# Compile a shader the way Ghostty wraps it, to see errors (Ghostty only logs them).
here=$(cd "$(dirname "$0")" && pwd); W=$(git -C "$here" rev-parse --show-toplevel); mkdir -p "$W/tmp"
{ cat "$here/prefix.glsl"; cat "$1"; } > "$W/tmp/check.frag"
glslangValidator -V "$W/tmp/check.frag" -o "$W/tmp/check.spv"
