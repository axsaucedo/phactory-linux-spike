#!/bin/bash
# A shader as Ghostty makes it: its prefix, glslang, SPIRV-Cross. usage: msl.sh in.glsl out.metal
set -e
P=${GHOSTTY_SRC:?the source of Ghostty 1.4}/src/renderer/shaders/shadertoy_prefix.glsl; T=$(mktemp -d "${TMPDIR:-/tmp}/msl.XXXX"); trap 'rm -rf $T' EXIT
{ cat "$P"; echo; cat "$1"; } > $T/a.frag
glslangValidator -V --target-env vulkan1.2 -o $T/a.spv $T/a.frag > $T/log || { cat $T/log; exit 1; }
spirv-cross --msl --msl-version 20000 --msl-decoration-binding $T/a.spv > "$2"
