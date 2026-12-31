#!/bin/sh
# Helpers to drive scenarios in our own tmux server and mark them in the log.
# Usage: drive.sh mark <label> | send <pane> <text> | key <pane> <key> | screen <pane>
SOCK=agentstate
case "$1" in
  mark) python3 -c 'import json,sys,time; print(json.dumps({"ts":round(time.time(),3),"src":"mark","value":sys.argv[1]}))' "$2" >> "$AGENTSTATE_LOG" ;;
  send) tmux -L $SOCK send-keys -t "$2" -l "$3"; sleep 0.3; tmux -L $SOCK send-keys -t "$2" Enter ;;
  key) tmux -L $SOCK send-keys -t "$2" "$3" ;;
  screen) tmux -L $SOCK capture-pane -p -t "$2" | grep -v '^\s*$' | tail -${3:-12} ;;
esac
