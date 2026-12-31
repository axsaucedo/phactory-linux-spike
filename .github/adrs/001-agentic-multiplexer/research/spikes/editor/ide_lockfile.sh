#!/bin/sh
# What does an editor that speaks Claude Code's IDE protocol advertise? Runs claudecode.nvim in a throwaway
# Neovim with CLAUDE_CONFIG_DIR pointed at ./tmp, so nothing is written to ~/.claude. Prints the lock's shape
# with the token redacted, and checks the websocket refuses a connection without the token.
set -eu
ROOT=$(cd "$(dirname "$0")/../../../../../.." && pwd); CFG="$ROOT/tmp/claude-cfg"; rm -rf "$CFG"; mkdir -p "$CFG"
CC="$ROOT/tmp/clones/claudecode.nvim"
PROJ="$ROOT/tmp/fake-project"; mkdir -p "$PROJ"
cd "$PROJ"
CLAUDE_CONFIG_DIR="$CFG" nvim --headless -u NONE -i NONE --cmd "set rtp^=$CC" \
  -c "lua require('claudecode').setup({auto_start=true, terminal={provider='none'}})" &
NV=$!
trap 'kill $NV 2>/dev/null' EXIT
i=0; while [ -z "$(ls "$CFG/ide" 2>/dev/null)" ] && [ $i -lt 60 ]; do sleep 0.1; i=$((i+1)); done
L=$(ls "$CFG"/ide/*.lock); PORT=$(basename "$L" .lock)
echo "lock file: <CLAUDE_CONFIG_DIR>/ide/$PORT.lock, mode $(stat -f %Lp "$L")"
python3 -c "
import json,sys; d=json.load(open(sys.argv[1]))
d['authToken']='<%d hex chars>'%len(d['authToken']); d['workspaceFolders']=['<cwd of nvim>' for _ in d['workspaceFolders']]; d['pid']='<nvim pid>'
print(json.dumps(d,indent=1))" "$L"
echo "websocket upgrade without the token:"
curl -s -o /dev/null -w '  HTTP %{http_code}\n' -m 2 -H 'Connection: Upgrade' -H 'Upgrade: websocket' -H 'Sec-WebSocket-Version: 13' -H 'Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==' "http://127.0.0.1:$PORT/" || true
