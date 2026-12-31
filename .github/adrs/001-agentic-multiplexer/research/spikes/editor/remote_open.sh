#!/bin/sh
# Does `nvim --server <sock>` open a file at a line in an already running Neovim, and how fast?
# Uses a throwaway headless Neovim with no config (-u NONE). Never touches the owner's Neovim.
set -eu
SOCK="$HOME/.r6-ed.sock"
HERE=$(cd "$(dirname "$0")" && pwd)
F="$HERE/../../../../../../tmp/remote-target.txt"
mkdir -p "$(dirname "$F")"; F=$(cd "$(dirname "$F")" && pwd)/remote-target.txt
seq 1 500 | sed 's/^/line /' > "$F"
rm -f "$SOCK"
nvim --headless -u NONE -i NONE --listen "$SOCK" &
NV=$!
trap 'kill $NV 2>/dev/null; rm -f "$SOCK"' EXIT
i=0; while [ ! -S "$SOCK" ] && [ $i -lt 50 ]; do sleep 0.05; i=$((i+1)); done

echo "1. --remote with +42 (is the line honoured?)"
nvim --server "$SOCK" --remote +42 "$F" 2>&1 || true
sleep 0.2
nvim --server "$SOCK" --remote-expr 'fnamemodify(bufname(),":t").":".line(".")'; echo

echo "2. --remote-send ':drop +123 file' (the usual workaround)"
nvim --server "$SOCK" --remote-send "<C-\\><C-N>:drop +123 $F<CR>"
sleep 0.2
nvim --server "$SOCK" --remote-expr 'fnamemodify(bufname(),":t").":".line(".")'; echo

echo "3. --remote-expr with execute() (no keystrokes, safe in insert mode)"
nvim --server "$SOCK" --remote-send "i"   # leave the editor in insert mode on purpose
nvim --server "$SOCK" --remote-expr "execute('drop +250 $F')" >/dev/null
nvim --server "$SOCK" --remote-expr 'fnamemodify(bufname(),":t").":".line(".")." mode=".mode()'; echo

echo "4. round trip time of one open, 20 runs"
python3 - "$SOCK" "$F" <<'PY'
import subprocess, sys, time
sock, f = sys.argv[1], sys.argv[2]
ts=[]
for n in range(20):
    t=time.perf_counter()
    subprocess.run(['nvim','--server',sock,'--remote-expr',f"execute('drop +{10+n} {f}')"],capture_output=True)
    ts.append((time.perf_counter()-t)*1000)
ts.sort(); print(f"median {ts[10]:.1f} ms, max {ts[-1]:.1f} ms")
PY
