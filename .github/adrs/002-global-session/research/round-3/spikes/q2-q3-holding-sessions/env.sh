# Source this from the worktree's root. A ph of its own, throwaway repositories, and Sonnet without the owner's settings.
W=$PWD; B=$W/tmp/q2; S=$W/.github/adrs/002-global-session/research/round-3/spikes/q2-q3-holding-sessions
unset PH_PANE PH_PLUGIN CLAUDECODE; for v in $(env | sed -n 's/^\(CLAUDE_CODE_[A-Z_0-9]*\)=.*/\1/p'); do unset $v; done
export PH_BIN=$W/target/release/ph PH_DIR=$B/ph PH_SOCK=$HOME/.ph-r3-q2.sock PH_NOTIFY_DRY=$B/banners PH_CAFFEINATE=/usr/bin/true HEAVY_DIR=$B/heavy
LOCK=tmp/r3/model.lock
ph() { "$PH_BIN" "$@"; }
# take NAME: the lock, and one line in the count for each prompt that is sent. 20 at most.
take() { [ $(wc -l < $B/count.txt) -lt 20 ] || { echo "20 runs used"; return 3; }
  n=0; until mkdir $LOCK 2>/dev/null; do n=$((n+1)); [ $n -lt 50 ] || { echo "lock busy, not taken"; return 4; }; sleep 2; done
  echo "$(date -u +%H:%M:%S) $1" >> $B/count.txt; }
free() { rmdir $LOCK; }
now() { date -u +%H:%M:%S; }
mem() { /usr/bin/footprint -p $1 2>/dev/null | sed -n 's/.*Footprint: \([0-9.]* [KMG]B\).*/\1/p' | head -1; }  # one process
tree() { for k in $(/usr/bin/pgrep -P $1); do echo $k; tree $k; done; }                                           # what it started
