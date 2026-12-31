#!/bin/sh
# Replay every recording through every engine. Usage: run_all.sh <worktree>
W=$1; S=$W/.github/adrs/001-agentic-multiplexer/research/spikes/emulators
for rec in $S/rec/shell $S/rec/nvim $W/tmp/rec-local/claude $W/tmp/rec-local/codex $W/tmp/rec-local/htop; do
  n=$(basename $rec)
  for e in ghostty vterm alacritty wezterm vt100 avt; do
    mkdir -p $W/tmp/out/$e/$n; $W/tmp/bin/emu-$e dump $rec $W/tmp/out/$e/$n || echo "FAIL $e $n"
  done
  python3 $S/replay/tmux_replay.py dump $rec $W/tmp/out/tmux/$n
done
