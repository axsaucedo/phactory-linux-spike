#!/bin/sh
# Memory per pane with 50,000 lines of scrollback, and daemon CPU with 10 idle panes.
# Uses a second daemon on its own socket so the long-running one is untouched.
W=$(git rev-parse --show-toplevel); B=${CORE_BIN:-$W/tmp/run/core-rust}; export CORE_SOCK=$HOME/.r2-core-rust-mem.sock
$B daemon --scrollback 50000 > $W/tmp/run/mem-daemon.log 2>&1 & D=$!; sleep 0.5
rss() { ps -o rss= -p $D | tr -d ' '; }
echo "empty daemon rss_kb $(rss)"
# 60,000 coloured 100-character lines, like the emulators spike's stream.
P=$($B new --size 120x40 --cwd $W/tmp -- sh -c "head -60000 $W/tmp/run/big.txt; sleep 100000" | grep '"pane"' | tr -dc 0-9)
sleep 6; echo "one pane after 60k lines rss_kb $(rss) scrollback_rows $($B list | grep scrollback_rows | tr -dc 0-9)"
for i in 1 2 3 4 5 6 7 8 9 10; do $B new --cwd $W/tmp -- /bin/zsh -f >/dev/null; done
sleep 3; echo "plus 10 idle zsh -f panes rss_kb $(rss)"
T0=$(ps -o time= -p $D); sleep 60; T1=$(ps -o time= -p $D)
echo "cpu time over 60s idle with 11 panes: $T0 -> $T1"
top -l 2 -pid $D -stats pid,cpu,idlew 2>/dev/null | tail -1
kill $D; rm -f $CORE_SOCK
