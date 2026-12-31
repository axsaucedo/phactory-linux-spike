SP=.github/adrs/002-global-session/research/round-3/spikes/q10-screen-and-state
bash $SP/clutter.sh > tmp/clutter.out 2>&1
. $SP/env.sh
one() { ph ls --json | jq -c --arg p "$1" '.[]|select(.pane==$p)|[.pane,.tab,.tab_name,.state,.session,.about]'; }
ph do "$PH_SOCK" '{"op":"ui-size","cols":170,"rows":46}' > /dev/null; ph look sidebar=on > /dev/null; ph focus lead
L0=$(wc -l < $PH_DIR/log.jsonl); time bash $SP/tidy.sh; echo "requests: $(($(wc -l < $PH_DIR/log.jsonl)-L0))"
ph ls --json | jq -c 'group_by(.tab)[]|[.[0].tab,.[0].tab_name,[.[]|.pane+":"+.state]]'
echo "--- run again: is it still, or does it move things"; bash $SP/tidy.sh; ph ls --json | jq -c 'group_by(.tab)[]|[.[0].tab,.[0].tab_name,[.[].pane]]'
echo "in front: $(ph do $PH_SOCK '{"op":"state"}' | jq -r .text | jq -r .focus)"
echo "--- headings closed"; g press "C-a e"; ph focus shop-main; python3 $SP/screen.py 170 46
echo "--- he says: show me the cost thing"
g find cost; P=$(g find cost --json | jq -r '[.[]|select(.pane)][0].pane'); g move-pane $P; one $P; g focus $P; echo "in front: $(ph do $PH_SOCK '{"op":"state"}' | jq -r .text | jq -r .focus)"
echo "--- stop one and bring it back with its name"
ls1=$(one shop-old); echo "$ls1"; g close shop-old; sleep 1; g find prices
g new -n shop-old -c $B/shop --about "an old try at prices" claude --resume s-shop-old; sleep 1; one shop-old
echo "--- close one that works: any word?"; g close shop-tests; echo "exit $?"
echo "--- restart"; stop; start; sleep 3; ph ls --json | jq -c 'group_by(.tab)[]|[.[0].tab,.[0].tab_name,[.[]|.pane+":"+.state+":"+.session]]'
