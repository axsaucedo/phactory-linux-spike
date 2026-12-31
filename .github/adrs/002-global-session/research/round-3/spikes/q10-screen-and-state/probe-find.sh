. .github/adrs/002-global-session/research/round-3/spikes/q10-screen-and-state/env.sh
t() { echo "\$ $*"; "$@" 2>&1 | head -${N:-12} | cut -c1-230; }
one() { ph ls --json | jq -c --arg p "$1" '.[]|select(.pane==$p)|[.pane,.tab,.tab_name,.state,.session,.about,.project[-7:],.folder[-7:]]'; }
sleep 2
echo "--- find with transcripts"; ph find --json infra | jq -c '.[]|[.id,.title,.pane,.state,.last_prompt]'
t g about infra-dns "zebra line"; t g find zebra
echo "--- close and open"; one infra-dns; t g close infra-dns; sleep 1; t g find infra --sessions; t g find dns --sessions
P=$(g open s-infra-dns); echo "opened as $P"; sleep 2; one $P
echo "--- open a session that runs: who moves?"; ph focus lead; t g open s-shop-main; ph ls --json | jq -c '[.[]|select(.focused)|.pane]|last'
ph do "$PH_SOCK" '{"op":"state"}' | jq -r .text | jq -c '.focus'
echo "--- a second conversation at once: resume in a shell what already runs elsewhere: open --right"; t g open s-shop-main --right
echo "--- shelf tab: all that is done or in the background in one tab"
T=$(g move-pane search-idea); echo "tab $T"; g rename-tab $T hidden
for p in docs-pics infra-cost shop-old docs-links search-bench shop-tests; do T=$(ph ls --json | jq '.[]|select(.pane=="search-idea")|.tab'); echo "$p to $T: $(g move-pane $p $T --below 2>&1)"; done
T=$(ph ls --json | jq '.[]|select(.pane=="search-idea")|.tab'); g move-tab $T 99; N=$(ph ls --json | jq '[.[].tab]|max'); g move-tab $T $N; g layout $N tiled
ph ls --json | jq -c 'group_by(.tab)[]|[.[0].tab,.[0].tab_name,[.[].pane]]'
echo "--- bring one back"; t g move-pane docs-links; one docs-links
echo "--- needs from an agent"; t g waiting
