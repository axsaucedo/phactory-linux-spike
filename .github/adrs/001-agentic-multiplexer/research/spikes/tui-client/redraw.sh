#!/bin/zsh -f
# Redraw check: amux ui runs inside a pane of a second daemon (whose libghostty terminal is
# the outer terminal); each composed pane region is compared cell by cell with the pane.
set -e; setopt no_err_exit 2>/dev/null || true
W=${0:A:h}/../../../../../..; B=$W/.github/adrs/001-agentic-multiplexer/research/spikes/tui-client/bin/amux
R=$W/.github/adrs/001-agentic-multiplexer/research/spikes/tui-client/region.py
D=~/.r3-tr.sock; O=~/.r3-tro.sock
python3 -c "
import random
random.seed(1)
with open('$W/tmp/big.txt','w') as f:
  for i in range(3000): f.write('%5d 漢字かな emoji 🚀 ✓ line text %s\n' % (i, 'x'*random.randint(0,60)))"
dp=$(AMUX_SOCK=$D AMUX_SHELL="/bin/zsh -f" $B daemon $W/tmp/tr.log); sleep 0.5
op=$(AMUX_SOCK=$O AMUX_SHELL="/bin/zsh -f" $B daemon $W/tmp/tro.log); sleep 0.5
trap "kill $dp $op" EXIT
AMUX_SOCK=$D $B new -cwd $W/tmp/proj-a -- nvim --clean $W/tmp/big.txt >/dev/null
AMUX_SOCK=$D $B split 1 h -- /bin/zsh -fc "exec command claude --setting-sources project,local --model claude-haiku-5-5" >/dev/null
AMUX_SOCK=$O $B new -size 160x45 -- /usr/bin/env AMUX_SOCK=$D $B ui >/dev/null
sleep 9
cmp() {
  AMUX_SOCK=$O $B cells 1 > $W/tmp/composed.txt
  for id in 1 2; do
    AMUX_SOCK=$D $B cells $id > $W/tmp/pane$id.txt
    xy=$(AMUX_SOCK=$D $B list -json | python3 -c "import json,sys; L=json.load(sys.stdin); p=[p for t in L['tabs'] for p in t['panes'] if p['id']==$id][0]; print(p['x'],p['y'])")
    echo "$1 pane $id at $xy: $(python3 $R $W/tmp/composed.txt $W/tmp/pane$id.txt ${=xy})"
  done
}
cmp "start"
AMUX_SOCK=$D $B send 1 ':vsplit\r:set nowrap\r'; AMUX_SOCK=$D $B send 1 '200Gzz'; sleep 1; cmp "nvim vsplit+jump"
AMUX_SOCK=$D $B send 2 'hello from the redraw test'; sleep 1; cmp "claude typed"
AMUX_SOCK=$D $B key 2 C-c >/dev/null; AMUX_SOCK=$D $B key 2 C-c >/dev/null; sleep 0.5
AMUX_SOCK=$D $B send 1 ':help\r'; sleep 1; cmp "nvim help"
AMUX_SOCK=$O $B text 1 | head -6
