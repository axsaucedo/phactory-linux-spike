#!/bin/sh
# The native window's showpieces. Each opens its own window on its own test
# daemon, plays, and closes both. usage: ./show.sh <piece> [record]
#   live     yours to use: C-a s/i split, C-a x close, C-a z zoom, C-h/j/k/l
#            move, C-a c tab, Cmd-B sidebar, Cmd-K finder, trackpad, drag to copy
#   tabs focus panes zoom states sidebar scroll   scripted, no keyboard needed
here=$(cd "$(dirname "$0")" && pwd)
piece=${1:-live}; rec=$2
SOCK=$HOME/.ph-lk-native-$$.sock
. "$here/demo.sh"
[ -x "$PH" ] || (cd "$root" && make build)
[ -x "$WIN" ] || (cd "$here/phwin" && cargo build --release)
trap 'down; rm -f "$tmp/cmd.$$"' EXIT INT TERM
up
if [ "$piece" = live ]; then
  d "{\"op\":\"newtab\",\"cwd\":\"$HOME\",\"argv\":[\"/bin/zsh\",\"-f\"]}" >/dev/null
  "$WIN" "$SOCK"; exit
fi
new api; split agent-1 api h; split tests agent-1 v; new docs; split agent-2 docs h; new deploy; tab 1; focus api
mkfifo "$tmp/cmd.$$"
"$WIN" "$SOCK" --size 1100x660 --commands <"$tmp/cmd.$$" >"$tmp/win.log" 2>&1 & W=$!
exec 9>"$tmp/cmd.$$"
w() { echo "$*" >&9; }
sleep 1.4
id=$(sed -n 's/^window //p' "$tmp/win.log")
secs=9
if [ "$rec" = record ]; then
  [ -x "$root/tmp/rec" ] || swiftc -O -o "$root/tmp/rec" "$here/rec.swift"
  "$root/tmp/rec" "$id" "$secs" "$tmp/$piece.mp4" 120 >"$tmp/$piece.txt" & R=$!; sleep 1
fi
case $piece in
  tabs) tab 2; sleep 0.9; tab 3; sleep 0.9; tab 1; sleep 0.9; say agent-2 'working\n'; sleep 1.4; say agent-2 'blocked\n'; sleep 1.8; tab 2; sleep 1.4 ;;
  focus) for p in agent-1 tests api tests agent-1 api agent-1 tests; do focus $p; sleep 0.75; done ;;
  panes) split build tests h; sleep 1.3; split logs api v; sleep 1.3; say logs 'flood 60\n'; sleep 0.9; shut logs; sleep 1.1; shut build; sleep 1.3; split build api h; sleep 0.18; split logs tests h; sleep 1.2 ;;
  zoom) focus agent-1; sleep 0.6; for i in 1 2 3; do keys '\033[97;5uz'; sleep 1.1; done; keys '\033[97;5uz'; sleep 1; keys '\033[97;5u!'; sleep 1.5 ;;
  states) focus api; say agent-1 'working\n'; sleep 2.2; say agent-1 'blocked\n'; sleep 2; say agent-1 'working\n'; sleep 1; say agent-1 'done\n'; sleep 1.8 ;;
  sidebar) w sidebar; sleep 1.1; say agent-2 'blocked\n'; sleep 1.2; w finder; sleep 0.8; w pick 1; sleep 0.4; w pick 2; sleep 0.4; w pick 3 go; sleep 1.4; w sidebar; sleep 1 ;;
  scroll) focus tests; say tests 'flood 400\n'; sleep 0.9
    # A flick: a push, then the coast macOS would add.
    python3 -c '
import time
for a in (1, -1.06):
    v = 34.0 * a
    while abs(v) > 0.3: print("scroll", round(v, 2), flush=True); v *= 0.965; time.sleep(1/120)
    print("lift", flush=True); time.sleep(0.5)
' >&9 ;;
esac
[ "$rec" = record ] && { wait $R; cat "$tmp/$piece.txt"; ffmpeg -v error -y -i "$tmp/$piece.mp4" -vf "fps=60,scale=1100:-2" -c:v libx264 -crf 24 -preset slow -pix_fmt yuv420p -an "$here/media/$piece.mp4"; }
w stats; w quit; exec 9>&-; wait $W; grep -v '^window' "$tmp/win.log"
