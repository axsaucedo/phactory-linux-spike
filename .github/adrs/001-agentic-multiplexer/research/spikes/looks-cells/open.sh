#!/bin/bash
# Open our own Ghostty window on one command, with base.config only. Prints its pid.
# usage: open.sh [-c "key = value"]... <command...>
# It opens behind what you are doing and does not take the focus. FRONT=1 brings it to the front.
# Why a folder: started on its binary, Ghostty 1.4 forces itself to the front; with `open -g` alone it
# makes no window until it is activated; asked to open a folder it makes one at once, in the background.
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$here/../../../../../../tmp/room"; tmp=$(cd "$here/../../../../../../tmp" && pwd)
cfg=$(mktemp "$tmp/ghostty-XXXXXX"); cat "$here/base.config" > "$cfg"
while [ "$1" = -c ]; do echo "$2" >> "$cfg"; shift 2; done
printf '%q ' "$@" > "$cfg.sh"; echo "command = direct:/bin/bash $cfg.sh" >> "$cfg"
[ -n "$FRONT" ] && g= || g=-g
open $g -n -a Ghostty "$tmp/room" --args --config-default-files=false --config-file="$cfg"
for _ in $(seq 1 100); do p=$(pgrep -f "MacOS/ghostty.*$cfg" | head -1); [ -n "$p" ] && { echo "$p"; exit 0; }; sleep 0.1; done
echo "no window" >&2; exit 1
