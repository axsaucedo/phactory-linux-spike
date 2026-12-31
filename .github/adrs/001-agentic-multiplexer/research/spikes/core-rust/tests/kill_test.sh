#!/bin/sh
# SIGKILL the attached client, then the daemon: what survives. Own socket, own daemon.
W=$(git rev-parse --show-toplevel); B=${CORE_BIN:-$W/tmp/run/core-rust}; export CORE_SOCK=$HOME/.r2-core-rust-kill.sock
$B daemon > $W/tmp/run/kill-daemon.log 2>&1 & D=$!; sleep 0.5
P=$($B new --cwd $W/tmp -- sh -c 'while :; do date +%s >> '$W'/tmp/run/kill-hb.txt; sleep 1; done' | grep '"pane"' | tr -dc 0-9)
NOHUP=$($B new --cwd $W/tmp -- sh -c 'trap "" HUP; while :; do sleep 1; done' | grep '"pane"' | tr -dc 0-9)
sleep 1; PIDS=$($B list | grep '"pid"' | tr -dc '0-9\n' | tr '\n' ' '); echo "pane pids: $PIDS"
python3 -c "import pty,os,sys,time
pid,fd=pty.fork()
if pid==0: os.execv('$B',['$B','attach','$P'])
time.sleep(1); os.kill(pid,9); os.waitpid(pid,0); print('client killed with SIGKILL')"
sleep 0.5; echo "after client SIGKILL: daemon alive=$(kill -0 $D 2>/dev/null && echo yes || echo no); panes=$($B list | grep -c '"pane"'); attached=$($B list | grep '"attached"' | tr -dc '0-9 ')"
kill -9 $D; sleep 1.5
for p in $PIDS; do echo "after daemon SIGKILL: pane pid $p alive=$(kill -0 $p 2>/dev/null && echo yes || echo no)"; done
echo "socket file left behind: $(test -S $CORE_SOCK && echo yes || echo no)"
$B daemon > $W/tmp/run/kill-daemon2.log 2>&1 & D2=$!; sleep 0.5
echo "restarted daemon panes: $($B list | grep -c '"pane"')"
kill $D2; for p in $PIDS; do kill $p 2>/dev/null; done; rm -f $CORE_SOCK
