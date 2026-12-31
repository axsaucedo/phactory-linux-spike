. .github/adrs/002-global-session/research/round-3/spikes/q10-screen-and-state/env.sh
tabof() { ph ls --json | jq --arg p "$1" '.[]|select(.pane==$p)|.tab'; }
ph do "$PH_SOCK" '{"op":"ui-size","cols":200,"rows":50}' > /dev/null
echo "--- shelf, tidied into a grid after each move"
T=$(tabof search-idea); g rename-tab $T hidden
for p in docs-pics infra-cost infra-dns shop-old docs-links search-bench shop-tests infra-main docs-main; do T=$(tabof search-idea); O=$(g move-pane $p $T 2>&1); T=$(tabof search-idea); g layout $T tiled > /dev/null 2>&1; echo "$p: $O"; done
ph do "$PH_SOCK" '{"op":"state"}' | jq -r .text | jq -c '.tabs[]|select(.name=="hidden")|.panes[]|[.name,.w,.h]'
ph ls --json | jq -c 'group_by(.tab)[]|[.[0].tab,.[0].tab_name,[.[].pane]]'
echo "--- the owner's screen now"; ph look sidebar=on > /dev/null; ph focus shop-main; python3 .github/adrs/002-global-session/research/round-3/spikes/q10-screen-and-state/screen.py 170 46
echo "--- take one out: tab name"; g move-pane docs-links; ph ls --json | jq -c '.[]|select(.pane=="docs-links")|[.tab,.tab_name]'
echo "--- floats over his tab without leaving it: popup attach"; (g popup --title docs-links "$PHBIN" attach docs-links; sleep 1; ph do "$PH_SOCK" '{"op":"state"}' | jq -r .text | jq -c '[.focus,.popup.name,.popup.text]') 2>&1 | cut -c1-300
