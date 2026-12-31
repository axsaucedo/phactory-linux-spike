#!/bin/sh
# Build the measuring programs into ./tmp of the worktree. Run from its root.
set -e
d=$(dirname "$0")
cc -O2 -Wall -Wno-unused-result -o tmp/eg-echo "$d/echo.c" -lutil
cc -O2 -Wall -Wno-deprecated-declarations -dynamiclib -o tmp/eg-trace.dylib "$d/trace.c"
[ ! -f "$d/hops.c" ] || cc -O2 -Wall -Wno-unused-result -Wno-deprecated-declarations -o tmp/eg-hops "$d/hops.c" -lutil
