#!/bin/sh
# The patched ph, for real: your keys (C-a s, C-h/j/k/l, C-a c, M-1..9, C-a z) with the line and the tab as pictures.
# Its own daemon and folder; it never touches ~/.ph. Quit with C-a d. `show-ph.sh demo` types a script by itself.
here=$(cd "$(dirname "$0")" && pwd)
[ -x "$here/../../../../../../tmp/ph-fx/target/release/ph" ] || "$here/ph-build.sh" || exit 1
FRONT=1 "$here/open.sh" "$(command -v python3)" "$here/drive.py" "$@"
