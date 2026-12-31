# 12 sessions in 4 projects, each in a tab of its own, as a busy day leaves them.
. "$(dirname "$0")/env.sh"
mkdir -p $B/home $B/ph $B/bin; cp $FAKE $B/bin/claude
for p in shop search docs infra; do mkdir -p $B/$p; git init -q $B/$p; done
start
ph lead cmd="$PHBIN new -n lead -c $B claude --session-id s-lead" > /dev/null; ph lead; sleep 1
s() { STORE=$B/claude $FAKE transcript claude "s-$1" $B/$2 cli 1h "please do: $3"; ph new --no-focus -n "$1" -c $B/$2 --about "$3" claude --session-id "s-$1"; }
s shop-main shop "the basket, ends at a pull request"; s shop-tests shop "tests of the basket"; s shop-old shop "an old try at prices"
s search-main search "the ranking, ends at the ADRs"; s search-bench search "bench of the index"; s search-idea search "a question of last week"
s docs-main docs "the guide, ends at a review"; s docs-links docs "dead links"; s docs-pics docs "pictures"
s infra-main infra "the move to the new cluster"; s infra-dns infra "dns names"; s infra-cost infra "cost of last month"
sleep 1
for w in shop-main shop-tests search-bench docs-links infra-main; do ph send $w work --enter; done
ph send search-main ask --enter; ph send docs-main 'needs 3 decisions wait: see plan.md' --enter
for d in shop-old search-idea docs-pics infra-dns infra-cost; do ph send $d finish --enter; done
sleep 1
