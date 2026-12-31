#!/bin/sh
# Open one showpiece in our own Ghostty window.
# usage: show.sh [scene] [px|cells|none]
#   scene: play (keys on the last row) tabs focus panes move agent side over scroll all
here=$(cd "$(dirname "$0")" && pwd)
[ -x "$here/fx/target/release/fx" ] || (cd "$here/fx" && cargo build --release) || exit 1
FRONT=1 "$here/open.sh" "$here/fx/target/release/fx" "${2:-px}" "${1:-play}" >/dev/null
