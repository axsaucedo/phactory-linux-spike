# Source this from the worktree's root (sh or bash). A ph of its own: own home, socket, stores. Never the owner's.
W=$PWD; B=$W/tmp/sbx
export PHBIN=$W/target/release/ph FAKE=$W/target/tools/release/phfake
unset PH_PANE PH_PLUGIN PH_BIN
export HOME=$B/home PH_DIR=$B/ph PH_STORES=$B PH_SOCK=/Users/$(id -un)/.ph-r3-q10.sock
export CLAUDE_CONFIG_DIR=$B/claude PH_BIN=$PHBIN PH_NOTIFY_DRY=$B/banners PH_CAFFEINATE=/usr/bin/true HEAVY_DIR=$B/heavy PATH=$B/bin:$PATH
ph() { "$PHBIN" "$@"; }                     # as the owner, from outside
g() { PH_PANE=lead "$PHBIN" "$@"; }        # as the global session, from its pane
start() { "$PHBIN" daemon "$PH_SOCK" "$PH_DIR/layout.json" "$PH_DIR/log.jsonl" restore > "$B/daemon.out" 2>&1 & echo $! > "$B/daemon.pid"; sleep 1; }
stop() { kill -TERM "$(cat "$B/daemon.pid")"; sleep 1; }   # only the pid that start wrote
