#!/bin/sh
# Can a pane's scrollback, with colours, be opened in Neovim instead of a built-in copy mode?
# Uses our own tmux server (-L r6-editor) and Neovim with no config. Never touches the owner's.
set -eu
ROOT=$(cd "$(dirname "$0")/../../../../../.." && pwd); T="$ROOT/tmp/scrollback"; mkdir -p "$T"
TM="tmux -L r6-editor -f /dev/null"
$TM kill-server 2>/dev/null || true
$TM start-server \; set -g history-limit 60000 \; new-session -d -x 120 -y 40 -s s '/bin/sh'
# 50,000 lines like agent output: colours, bold, a wide character, a file:line reference
$TM send-keys -t s "python3 -c \"
import sys
for i in range(50000):
    sys.stdout.write(f'\\\\x1b[1;32m●\\\\x1b[0m step {i} \\\\x1b[38;5;208mwarning\\\\x1b[0m in src/app.py:{i%400+1} 漢字 \\\\x1b[2mdim\\\\x1b[0m\\\\n')
\"; clear" Enter
sleep 6
$TM capture-pane -p -e -J -S - -t s > "$T/pane.ansi"
echo "captured lines: $(wc -l < "$T/pane.ansi"), bytes: $(wc -c < "$T/pane.ansi"), SGR codes: $(grep -o $'\e\[' "$T/pane.ansi" | wc -l | tr -d ' ')"

echo "A. headless: load into a :terminal buffer (keeps colours), time until the job ends"
python3 - "$T/pane.ansi" <<'PY'
import subprocess, sys, time
f=sys.argv[1]
t=time.perf_counter()
out=subprocess.run(['nvim','--headless','-u','NONE','-i','NONE','--cmd','set scrollback=100000',
  '-c',f'let j=termopen(["cat","{f}"]) | call jobwait([j]) | sleep 200m | echo line("$") | qa!'],capture_output=True,text=True)
print(f"  terminal buffer lines {out.stderr.strip() or out.stdout.strip()}  in {(time.perf_counter()-t)*1000:.0f} ms")
subprocess.run(['sh','-c',f'sed -E "s/\\x1b\\[[0-9;]*m//g" {f} > {f}.txt'])
t=time.perf_counter()
out=subprocess.run(['nvim','--headless','-u','NONE','-i','NONE','-R','-c','echo line("$") | qa!',f+'.txt'],capture_output=True,text=True)
print(f"B. plain text (colours stripped) buffer lines {out.stderr.strip()}  in {(time.perf_counter()-t)*1000:.0f} ms")
PY

echo "C. on screen in a pane: do the colours and the wide character survive?"
$TM send-keys -t s "nvim -u NONE -i NONE --cmd 'set scrollback=100000' -c 'terminal cat $T/pane.ansi'" Enter
sleep 4
$TM send-keys -t s 'G' ; sleep 0.5
$TM send-keys -t s '?app.py:17 ' Enter ; sleep 0.5
$TM capture-pane -p -e -t s > "$T/nvim-screen.ansi"
echo "  SGR codes on nvim's screen: $(grep -o $'\e\[' "$T/nvim-screen.ansi" | wc -l | tr -d ' '); wide chars on screen: $(grep -o '漢字' "$T/nvim-screen.ansi" | wc -l | tr -d ' ')"
echo "  cursor line after ?app.py:17 search: $($TM display -p -t s '#{cursor_y}') of 40; bottom line:"
$TM capture-pane -p -t s | tail -1
$TM send-keys -t s 'V' 'k' 'y'; sleep 0.3
$TM send-keys -t s ':call writefile(getreg("\"",1,1), "'"$T"'/yank.txt")' Enter; sleep 0.3
echo "  yanked with V k y: $(wc -l < "$T/yank.txt") lines, first: $(head -1 "$T/yank.txt" | cut -c1-60)"
$TM kill-server
