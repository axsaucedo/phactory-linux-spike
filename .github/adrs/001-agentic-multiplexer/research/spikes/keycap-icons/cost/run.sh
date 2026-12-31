#!/bin/bash
# What a picture costs the GPU, as Ghostty draws it, with main's shader and with this one in turns. From the root of
# the repository, after a build: run.sh. It needs glslangValidator, spirv-cross and swiftc. prefix.glsl stands for
# Ghostty's own, with the uniforms in the same places.
set -e
H=$(dirname "$0"); T=tmp/cost; mkdir -p $T/scenes; tmp/venv/bin/python -B $H/scenes.py
msl() { cat $H/prefix.glsl $1 > $T/a.frag; glslangValidator -V --target-env vulkan1.2 -o $T/a.spv $T/a.frag > $T/log || { cat $T/log; exit 1; }; spirv-cross --msl --msl-version 20000 --msl-decoration-binding $T/a.spv > $2; }
V=$(sed -n 's/^#define VERSION //p' shader/phactory.glsl)
git show origin/main:shader/phactory.glsl | sed "s/#define VERSION .*/#define VERSION $V/" > $T/main1.glsl; cp shader/phactory.glsl $T/new1.glsl
for n in main new; do sed 's/#define PART 1/#define PART 2/' $T/${n}1.glsl > $T/${n}2.glsl; for p in 1 2; do msl $T/$n$p.glsl $T/$n$p.metal; done; done
swiftc -O -o $T/bench $H/../../perf-100x-a/bench.swift
all=$(ls $T/scenes/*.json | xargs -n1 basename | sed 's/.json//' | paste -sd, -)
for i in 1 2 3 4 5; do $T/bench $T/scenes $all 40 0 copy= main=$T/main1.metal+$T/main2.metal icons=$T/new1.metal+$T/new2.metal; done | sort
