. "$(dirname "$0")/env.sh"
t() { echo "\$ $*"; "$@" 2>&1 | head -${N:-10} | cut -c1-260; }
lim() { perl -e 'alarm shift; exec @ARGV' "$@"; }   # every wait has a limit
echo "=== wait --any"; t g wait --any --timeout 5; S=$(g wait --any --timeout 5 | sed -n 's/^since //p')
(sleep 1; ph send shop-main finish --enter) & t g wait --any --since $S --timeout 10
S2=$(ph wait --any --timeout 5 | sed -n 's/^since //p')
echo "=== what the owner does himself: does a wait tell of it?"
(sleep 1; ph focus infra-main; ph move-pane infra-main 1; ph about infra-main x) & t g wait --any --since $S2 --timeout 4
echo "=== an old number after a restart"; stop; start; sleep 2; t g wait --any --since $S --timeout 5
echo "=== tell"; t g tell search-bench "how far are you?"; t g tell docs-main "go on with 1"; t g tell shop-main nobody search-bench "one line please"
ph send search-main ask --enter; sleep 1; t g tell search-main "yes"
echo "=== about: set for another, read back"; t g about search-bench "bench, ends at a table"; ph ls --json | jq -r '.[]|select(.pane=="search-bench")|.about'
echo "=== needs, by the global session for itself, and for another"; t g needs "2 sessions wait for you"; t g waiting; t g needs --done
echo "=== auto"; t g auto add sweep --when "daily 07:00" -c $B/docs --cmd "echo swept; echo 'ok $B/r.md {\"new\": 3}' > \$PH_RUN_DIR/outcome"
t g auto run sweep; sleep 3; g auto --json | jq -c '.[]|[.name,.last.outcome,.last.report,.last.counters,.pane]'
t g auto add ask --when "daily 07:00" -c $B/docs --cmd "echo 'blocked-on-owner which one?' > \$PH_RUN_DIR/outcome"
SA=$(g wait --any --timeout 3 | sed -n 's/^since //p'); (sleep 1; ph auto run ask > /dev/null) & t g wait --any --since $SA --timeout 6
ph ls --json | jq -c '.[]|select(.tab_name=="auto" or (.pane|test("sweep|ask")))|[.pane,.tab,.tab_name,.state]'
t ph auto log ask --json
echo "=== feed: a listener hears"; (lim 3 "$PHBIN" feed < /dev/null 2>&1 | jq -c '[.event,.pane,.state,.tab]' | tail -3) & sleep 1; ph send infra-main ask --enter; wait
echo "=== rows without a pane"; mkdir -p $PH_DIR/plugins $PH_DIR/plugins-data/detached; cp -r plugins/detached $PH_DIR/plugins/
echo '{"key":"bg-cart","name":"fix the cart","project":"'$B/shop'","state":"working","words":"","children":2,"lead":"","config":"/tmp","open":["/bin/sh","-c","echo attached; exec cat"]}' > $PH_DIR/plugins-data/detached/sessions.jsonl
ph plugins restart detached; sleep 3; r() { ph ls --json | jq -c '.[]|select(.pane=="bg-cart")|[.pane,.tab,.tab_name,.state,.project]'; }; r
t g find cart; t g move-pane bg-cart; r
echo "- opened"; t ph focus bg-cart; r; echo "- closed: is the row back?"; t g close bg-cart; sleep 3; r
echo "=== heavy, awake"; t g heavy echo built; t g awake; t g awake working; t g awake off
