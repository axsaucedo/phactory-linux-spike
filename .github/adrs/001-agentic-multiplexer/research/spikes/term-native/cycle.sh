#!/bin/sh
# Open the daemon's layout in a new terminal window, check every pane got a
# view, detach (the window closes), check the panes survived. N times.
# Usage: AMUX_SOCK=... cycle.sh iterm|ghostty N
B=$(dirname "$0")/bin/amux
T=$1; N=${2:-20}; ok=0
for i in $(seq 1 $N); do
  out=$($B open -t $T 2>&1); ms=$(echo "$out" | sed -n 's/.*opened in \([0-9]*\) ms.*/\1/p')
  sleep ${HOLD:-5} # iTerm2 warns with a modal dialog when a session ends within a few seconds
  views=$($B list -json | grep -c '"views"')
  alive=$($B list | grep -vc exited)
  n=$($B detach | cut -d' ' -f1)
  sleep 3
  echo "cycle $i: open ${ms}ms, panes with a view $views/9, detached $n, panes alive $alive"
  [ "$views" = 9 ] && [ "$alive" = 9 ] && ok=$((ok+1))
done
echo "ok $ok/$N"
