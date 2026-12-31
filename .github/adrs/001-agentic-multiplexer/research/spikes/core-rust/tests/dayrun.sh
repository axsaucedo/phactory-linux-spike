#!/bin/sh
# Day-long run: the daemon with one idle interactive Claude Code pane, and a heartbeat every 60 s.
# Start: tests/dayrun.sh start   Stop: tests/dayrun.sh stop
W=$(git -C "$(dirname "$0")" rev-parse --show-toplevel); D=$W/tmp/day; B=$D/core-rust
export CORE_SOCK=$HOME/.r2-core-rust.sock
case "$1" in
start)
  nohup $B daemon > $D/daemon.log 2>&1 &
  echo $! > $D/daemon.pid; sleep 0.5
  $B new --cwd $W/tmp/claude-proj --size 120x40 -- $(command -v claude || echo $HOME/.local/bin/claude) \
    --setting-sources project,local --model claude-haiku-5-5 --permission-mode default --resume "$2" > $D/pane.json
  nohup sh -c "while kill -0 \$(cat $D/daemon.pid) 2>/dev/null; do
      P=\$(cat $D/daemon.pid)
      echo \"\$(date -u +%FT%TZ) daemon_pid=\$P rss_kb=\$(ps -o rss= -p \$P | tr -d ' ') cpu=\$(ps -o time= -p \$P | tr -d ' ') \$($B list | tr -d ' \n' | grep -o '\"pane\":[0-9]*\|\"pid\":[0-9]*\|\"state\":\"[a-z]*\"\|\"exited\":[a-z0-9]*' | tr '\n' ' ')\" >> $D/heartbeat.log
      sleep 60; done; echo \"\$(date -u +%FT%TZ) daemon gone\" >> $D/heartbeat.log" > /dev/null 2>&1 &
  echo $! > $D/heartbeat.pid ;;
stop)
  kill $(cat $D/heartbeat.pid) 2>/dev/null; P=$(cat $D/daemon.pid)
  for id in $($B list | grep '"pane"' | tr -dc '0-9\n'); do $B kill $id > /dev/null; done
  kill $P; rm -f $CORE_SOCK ;;
esac
