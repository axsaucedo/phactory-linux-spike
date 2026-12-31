#!/bin/sh
# The cost table again, about 5 minutes: 16 windows, one after another, in the background.
# Files of other shaders can be given as arguments, for two more rows: ./cost-all.sh A.glsl B.glsl
# Leave them uncovered: Ghostty draws nothing in a window that is fully covered.
here=$(cd "$(dirname "$0")" && pwd); c() { python3 "$here/cost.py" "$@"; }
for f in "$@"; do set -- "$@" -c "custom-shader = $f"; shift; done
c none idle 8 FX_CALM=1; c px idle 8 FX_CALM=1; c px idle 8; c px idle 8 FX_LOOP_MS=100; c px idle 8 FX_LOOP_MS=200
c px idle 8 FX_CALM=1 FX_PANES=22; c px idle 8 FX_PANES=22
c px live 10 FX_CALM=1; c px live 10 FX_CALM=1 FX_HZ=60; c px live 10 FX_CALM=1 FX_HZ=20; c px live 10 FX_PANES=22
c px storm 10; c px storm 10 FX_PANES=22; c cells live 10; c cells storm 10; c cells storm 10 FX_PANES=22
[ $# = 0 ] || { c none idle 8 FX_CALM=1 "$@"; c px live 10 FX_CALM=1 "$@"; }
