. "$(dirname "$0")/env.sh"
t() { echo "\$ $*"; "$@" 2>&1 | head -${N:-10} | cut -c1-260; }
lim() { perl -e 'alarm shift; exec @ARGV' "$@"; }   # every wait has a limit
start; sleep 2
echo "=== a run that waits for him: who hears"
SA=$(g wait --any --timeout 3 | sed -n 's/^since //p')
(lim 5 "$PHBIN" feed < /dev/null 2>/dev/null | grep '"run"') & F=$!
(sleep 1; ph auto run ask > /dev/null) & t g wait --any --since $SA --timeout 4; wait $F
t g waiting; ph auto | head -5
echo "=== the same with an agent as the automation"
t g auto add agentjob --when "daily 08:00" -c $B/docs "look round"
SA=$(g wait --any --timeout 3 | sed -n 's/^since //p'); g auto run agentjob; sleep 3; ph ls --json | jq -c '.[]|select(.pane=="agentjob")|[.pane,.tab,.tab_name,.state]'
(sleep 1; ph send agentjob ask --enter) & t g wait --any --since $SA --timeout 6
echo "=== feed: a listener hears"; (lim 3 "$PHBIN" feed < /dev/null 2>/dev/null | jq -c '[.event,.pane,.state,.tab]' | tail -3) & F=$!; sleep 1; ph send infra-main ask --enter; wait $F
echo "=== rows without a pane"; mkdir -p $PH_DIR/plugins $PH_DIR/plugins-data/detached; cp -r plugins/detached $PH_DIR/plugins/
echo '{"key":"bg-cart","name":"fix the cart","project":"'$B/shop'","state":"working","words":"","children":2,"lead":"","config":"/tmp","open":["/bin/sh","-c","echo attached; exec cat"]}' > $PH_DIR/plugins-data/detached/sessions.jsonl
ph plugins restart detached; sleep 3; r() { ph ls --json | jq -c '.[]|select(.pane=="bg-cart")|[.pane,.tab,.tab_name,.state,.project]'; }; r
t g find cart; t g move-pane bg-cart; r
echo "- opened"; t ph focus bg-cart; r; echo "- closed: is the row back?"; t g close bg-cart; sleep 3; r
echo "=== heavy, awake"; t g heavy echo built; t g awake; t g awake working; t g awake off

stop
