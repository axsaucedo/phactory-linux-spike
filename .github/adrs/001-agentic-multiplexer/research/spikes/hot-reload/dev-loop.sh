#!/bin/sh
# The dev loop of the hot reload spike: a daemon on ~/.ph-hr-dev.sock that
# follows the source. On a change under src/, build; if the build fails the
# running daemon is left alone. Then either restart it (level 1: the layout
# and agent sessions come back, shells and their programs start fresh) or
# ask it to re-exec into the new build (level 2: everything keeps running).
#
#   dev-loop.sh [restart|reload] [release|debug]
#   PH_SOCK=~/.ph-hr-dev.sock target/release/ph     # attach from another terminal
set -u
MODE=${1:-reload} PROFILE=${2:-release}
WT=$(cd "$(dirname "$0")/../../../../../.." && pwd)
SOCK=$HOME/.ph-hr-dev.sock DIR=$WT/tmp/hr/dev
BIN=$WT/target/$PROFILE/ph
FLAG=$([ "$PROFILE" = release ] && echo --release)
mkdir -p "$DIR"; cd "$WT" || exit 1
start() { (cd "$DIR" && nohup perl -MPOSIX -e "setsid; exec @ARGV" "$BIN" daemon "$SOCK" "$DIR/state.json" "$DIR/log.jsonl" restore >>"$DIR/daemon.log" 2>&1 &) }
stop() { pkill -TERM -f "ph daemon $SOCK"; while pgrep -f "ph daemon $SOCK" >/dev/null; do sleep 0.01; done; }
trap 'stop; rm -f "$SOCK" "$DIR/stamp"; exit 0' INT TERM
cargo build $FLAG --quiet && start
touch "$DIR/stamp"
while :; do
    sleep 0.5
    [ -n "$(find src -newer "$DIR/stamp" -type f | head -1)" ] || continue
    touch "$DIR/stamp"
    if ! cargo build $FLAG --quiet; then echo "build failed; the running daemon stays"; continue; fi
    case $MODE in
    restart) stop; start ;;
    reload) "$BIN" do "$SOCK" '{"op":"reload"}' >/dev/null ;;
    esac
    echo "$(date +%T) $MODE done"
done
